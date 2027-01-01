//! Everything that talks to Windows: Recycle Bin, folder picker, thumbnails, PDF pages.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use super::Layout;
use tao::{dpi::PhysicalSize, event_loop::{EventLoop, EventLoopBuilder}, platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows}, window::{Icon, Window, WindowBuilder}};
use wry::{WebView, WebViewBuilder};
use windows::Win32::Foundation::{CloseHandle, FreeLibrary, E_ABORT, ERROR_CANCELLED, HWND, SIZE};
use windows::Win32::Graphics::Gdi::{DeleteObject, HPALETTE};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_AS_DATAFILE, LOAD_LIBRARY_AS_IMAGE_RESOURCE, LoadLibraryExW};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, WaitForSingleObject};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, FindWindowW, GetWindowThreadProcessId, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, SW_SHOWNORMAL};
use windows::core::{GUID, HRESULT, HSTRING, PCWSTR, PWSTR, Ref, Result as WinResult, implement, w};

type Job = Box<dyn FnOnce() + Send>;

/// Threads with COM ready, fed from one queue.
#[derive(Clone)]
pub struct Pool(mpsc::Sender<Job>);
impl Pool {
    pub fn new(threads: usize) -> Pool {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..threads {
            let rx = rx.clone();
            std::thread::spawn(move || {
                unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE); }
                loop {
                    let job = rx.lock().unwrap().recv();
                    match job { Ok(job) => job(), Err(_) => break }
                }
            });
        }
        Pool(tx)
    }
    pub fn run(&self, job: impl FnOnce() + Send + 'static) {
        let _ = self.0.send(Box::new(job));
    }
}

pub fn is_fixed_drive(letter: char) -> bool {
    const DRIVE_FIXED: u32 = 3;
    unsafe { GetDriveTypeW(&HSTRING::from(format!("{letter}:\\"))) == DRIVE_FIXED }
}

pub fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}

/// What is where on this PC.
pub fn layout(data_dir: &Path, real: fn(PathBuf) -> PathBuf) -> Layout {
    let places = [
        ("Downloads", &FOLDERID_Downloads), ("Pictures", &FOLDERID_Pictures), ("Videos", &FOLDERID_Videos),
        ("Music", &FOLDERID_Music), ("Desktop", &FOLDERID_Desktop), ("Documents", &FOLDERID_Documents),
    ].into_iter().filter_map(|(n, id)| Some((n, real(known_folder(id)?)))).collect();
    let home = real(known_folder(&FOLDERID_Profile).expect("no user folder"));
    let mut protected: Vec<PathBuf> = [
        &FOLDERID_Windows, &FOLDERID_ProgramFiles, &FOLDERID_ProgramFilesX86, &FOLDERID_ProgramData,
    ].into_iter().filter_map(known_folder).map(real).collect();
    let mut careful: Vec<PathBuf> = [&FOLDERID_LocalAppData, &FOLDERID_RoamingAppData].into_iter().filter_map(known_folder).map(real).collect();
    // Windows keeps its own data in here, such as saved passwords and keys.
    protected.extend(careful.iter().map(|d| real(d.join("Microsoft"))));
    protected.push(real(data_dir.to_path_buf()));
    careful.push(home.join("AppData"));
    Layout { home, places, protected, careful }
}
/// The folder where apps keep their data.
pub fn data_base() -> Option<PathBuf> { known_folder(&FOLDERID_LocalAppData) }
/// The program file an update replaces.
pub fn program() -> Option<PathBuf> { std::env::current_exe().ok() }
pub fn make_program(_: &Path) -> std::io::Result<()> { Ok(()) }
/// Private files and online-only cloud files are left out of every list.
pub fn is_private(m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    // Hidden, system, offline, recall on open, recall on data access.
    m.file_attributes() & (0x2 | 0x4 | 0x1000 | 0x40000 | 0x400000) != 0
}
pub fn alert(text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Tinderust"), MB_ICONERROR); }
}

fn shell_item<T: windows::core::Interface>(path: &Path) -> WinResult<T> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }
}

#[derive(Default)]
struct Outcome { would_erase: bool, code: Option<HRESULT>, bin_path: Option<PathBuf> }

/// Watches one delete. Windows asks here first, and says whether the file can go to the Recycle Bin.
#[implement(IFileOperationProgressSink)]
struct Watcher(Arc<Mutex<Outcome>>);

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Watcher_Impl {
    fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> WinResult<()> {
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 == 0 {
            self.0.lock().unwrap().would_erase = true;
            return Err(E_ABORT.into()); // Never erase for good.
        }
        Ok(())
    }
    fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, code: HRESULT, created: Ref<IShellItem>) -> WinResult<()> {
        let mut o = self.0.lock().unwrap();
        o.code = Some(code);
        if let Some(item) = created.as_ref() {
            unsafe {
                if let Ok(p) = item.GetDisplayName(SIGDN_FILESYSPATH) {
                    o.bin_path = p.to_string().ok().map(PathBuf::from);
                    CoTaskMemFree(Some(p.0 as _));
                }
            }
        }
        Ok(())
    }
    fn StartOperations(&self) -> WinResult<()> { Ok(()) }
    fn FinishOperations(&self, _: HRESULT) -> WinResult<()> { Ok(()) }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> WinResult<()> { Ok(()) }
    fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> WinResult<()> { Ok(()) }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> WinResult<()> { Ok(()) }
    fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> WinResult<()> { Ok(()) }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> WinResult<()> { Ok(()) }
    fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> WinResult<()> { Ok(()) }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> WinResult<()> { Ok(()) }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> WinResult<()> { Ok(()) }
    fn UpdateProgress(&self, _: u32, _: u32) -> WinResult<()> { Ok(()) }
    fn ResetTimer(&self) -> WinResult<()> { Ok(()) }
    fn PauseTimer(&self) -> WinResult<()> { Ok(()) }
    fn ResumeTimer(&self) -> WinResult<()> { Ok(()) }
}

/// Moves a file to the Recycle Bin. Returns where its contents now live, for undo.
pub fn recycle(path: &Path) -> Result<Option<PathBuf>, String> {
    let outcome = Arc::new(Mutex::new(Outcome::default()));
    let run = || -> WinResult<()> {
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE)?;
            let item: IShellItem = shell_item(path)?;
            let watcher: IFileOperationProgressSink = Watcher(outcome.clone()).into();
            op.DeleteItem(&item, &watcher)?;
            op.PerformOperations()
        }
    };
    let result = run();
    let o = std::mem::take(&mut *outcome.lock().unwrap());
    if o.would_erase {
        return Err("It does not fit in the Recycle Bin, or the bin is turned off.".into());
    }
    let failure = result.err().or_else(|| o.code.filter(|c| c.is_err()).map(Into::into));
    if let Some(e) = failure {
        // 0x80270027 and 0x80070020: another program has the file open.
        return Err(match e.code().0 as u32 {
            0x8027_0027 | 0x8007_0020 => "Another program is using it.".into(),
            0x8007_0005 | 0x8027_0021 | 0x8027_0022 => "Windows denied access to it.".into(),
            _ => e.message(),
        });
    }
    if path.exists() {
        return Err("Windows did not delete it.".into());
    }
    Ok(o.bin_path)
}

/// Number of items and bytes in the Recycle Bin, on all drives together.
#[cfg(not(feature = "testing"))]
pub fn bin_size(_: &[PathBuf]) -> Result<Option<(u64, u64)>, String> {
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(None, &mut info) }.map_err(|e| e.message())?;
    Ok(Some((info.i64NumItems.max(0) as u64, info.i64Size.max(0) as u64)))
}
/// Deletes everything in the Recycle Bin for good, on all drives. The page asks first.
#[cfg(not(feature = "testing"))]
pub fn empty_bin(_: &[PathBuf]) -> Result<(), String> {
    unsafe { SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }.map_err(|e| e.message())
}

// Test builds never touch the real bin. They make one up from TINDERUST_BIN ("items,bytes") and
// the files this run deleted itself, and remove only those. "stuck" makes emptying fail.
#[cfg(feature = "testing")]
static MADE_UP: Mutex<Option<(u64, u64)>> = Mutex::new(None);
#[cfg(feature = "testing")]
pub fn bin_size(own: &[PathBuf]) -> Result<Option<(u64, u64)>, String> {
    let (items, bytes) = *MADE_UP.lock().unwrap().get_or_insert_with(|| {
        let text = crate::update::test_setting("BIN").unwrap_or_default();
        text.split_once(',').and_then(|(n, b)| Some((n.parse().ok()?, b.parse().ok()?))).unwrap_or_default()
    });
    let sizes: Vec<u64> = own.iter().filter_map(|p| Some(std::fs::metadata(p).ok()?.len())).collect();
    Ok(Some((items + sizes.len() as u64, bytes + sizes.iter().sum::<u64>())))
}
#[cfg(feature = "testing")]
pub fn empty_bin(own: &[PathBuf]) -> Result<(), String> {
    std::thread::sleep(std::time::Duration::from_millis(700));
    if crate::update::test_setting("STUCK").is_some() { return Err("Made-up failure".into()); }
    *MADE_UP.lock().unwrap() = Some((0, 0));
    for file in own {
        let _ = std::fs::remove_file(file);
        if let Some(note) = note_for(file) { let _ = std::fs::remove_file(note); }
    }
    Ok(())
}

/// The bin stores contents as $Rxxxx and a matching $Ixxxx note with the original path.
fn note_for(bin_path: &Path) -> Option<PathBuf> {
    let name = bin_path.file_name()?.to_str()?;
    Some(bin_path.with_file_name(format!("$I{}", name.strip_prefix("$R")?)))
}

pub fn restore(bin_path: &Path, original: &Path) -> Result<(), String> {
    if !bin_path.is_file() {
        return Err("It is no longer in the Recycle Bin.".into());
    }
    if original.exists() {
        return Err("Another file now has that name. Restore it from the Recycle Bin.".into());
    }
    std::fs::rename(bin_path, original).map_err(|e| e.to_string())?;
    if let Some(note) = note_for(bin_path) {
        let _ = std::fs::remove_file(note);
    }
    Ok(())
}

/// The normal Windows folder window. File managers that replace that window, such as RustyFiles,
/// register themselves for FileOpenDialog, so their own picker opens here without extra work.
/// Returns None when the user cancels.
pub fn pick_folder(owner: isize) -> WinResult<Option<PathBuf>> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR)?;
        dialog.SetTitle(w!("Choose a folder to clean out"))?;
        dialog.SetOkButtonLabel(w!("Choose folder"))?;
        // Arke has no picker of its own. Start in the folder it shows instead.
        if let Some(start) = arke_folder().and_then(|p| shell_item::<IShellItem>(&p).ok()) { let _ = dialog.SetFolder(&start); }
        if let Err(e) = dialog.Show(Some(HWND(owner as _))) {
            return if e.code() == ERROR_CANCELLED.to_hresult() { Ok(None) } else { Err(e) };
        }
        let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(String::from_utf16_lossy(name.as_wide()));
        CoTaskMemFree(Some(name.0 as _));
        Ok(Some(path))
    }
}

/// The folder in the Arke window used last. Interface: docs/integration.md in the Arke repository.
fn arke_folder() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    let exe = unsafe {
        let window = FindWindowW(w!("ArkeWindow"), None).ok()?;
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let (mut name, mut len) = ([0u16; 1024], 1024);
        let found = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        found.ok()?;
        PathBuf::from(String::from_utf16_lossy(&name[..len as usize]))
    };
    if !exe.file_name()?.eq_ignore_ascii_case("arke.exe") { return None; }
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        const NO_CONSOLE: u32 = 0x0800_0000;
        let _ = tx.send(std::process::Command::new(exe).args(["--api", r#"{"v":1,"cmd":"state","selection":false}"#]).creation_flags(NO_CONSOLE).output());
    });
    // A busy Arke must not hold up the folder window.
    arke_active_folder(&rx.recv_timeout(std::time::Duration::from_millis(1500)).ok()?.ok()?.stdout)
}
fn arke_active_folder(reply: &[u8]) -> Option<PathBuf> {
    let state: serde_json::Value = serde_json::from_slice(reply).ok()?;
    let mut at = &state;
    for level in ["windows", "tabs", "panes"] { at = at[level].as_array()?.iter().find(|x| x["active"] == true)?; }
    let place = &at["location"];
    (place["kind"] == "folder").then(|| place["path"].as_str().map(PathBuf::from))?
}

/// Shows a file in the file manager that opens folders on this PC: RustyFiles, Arke or Explorer.
pub fn reveal(path: &Path) {
    if let Some(app) = folder_app() {
        if let Some(args) = select_args(&app, path) {
            if std::process::Command::new(&app).args(args).spawn().is_ok() { return; }
        }
    }
    // File names cannot contain quotes, so this cannot be broken out of.
    let args = HSTRING::from(format!("/select,\"{}\"", path.display()));
    unsafe { ShellExecuteW(None, w!("open"), w!("explorer.exe"), &args, None, SW_SHOWNORMAL); }
}
/// The program Windows starts to open a folder.
fn folder_app() -> Option<PathBuf> {
    let (mut name, mut len) = ([0u16; 1024], 1024);
    unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, w!("Directory"), w!("open"), Some(PWSTR(name.as_mut_ptr())), &mut len) }.ok().ok()?;
    let end = name.iter().position(|c| *c == 0)?;
    Some(PathBuf::from(String::from_utf16_lossy(&name[..end])))
}
/// How each known file manager is told to select a file. None means: use Explorer.
fn select_args(app: &Path, file: &Path) -> Option<Vec<std::ffi::OsString>> {
    match app.file_name()?.to_str()?.to_ascii_lowercase().as_str() {
        "rustyfiles.exe" => Some(vec!["--select".into(), file.into()]),
        "arke.exe" => Some(vec![file.into()]),
        _ => None,
    }
}

/// The yellow folder icon that Tinderust's own program files carry next to their normal one. None for all other files.
fn yellow_icon(path: &Path, px: i32) -> Option<HICON> {
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) { return None; }
    // The number is set in build.rs. It is an unusual one, so other programs do not have it.
    unsafe {
        // Opened as data only, so nothing in the file runs.
        let file = LoadLibraryExW(&HSTRING::from(path), None, LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE).ok()?;
        let icon = LoadImageW(Some(file.into()), PCWSTR(29173 as _), IMAGE_ICON, px, px, LR_DEFAULTCOLOR).ok();
        let _ = FreeLibrary(file);
        icon.map(|i| HICON(i.0))
    }
}

/// PNG from Windows' own thumbnailer. Covers videos, HEIC, RAW, Office files and more when a
/// thumbnailer is installed. The bool is true when it is only the file type icon, because nothing
/// else was available or `icon_only` asked for it.
pub fn thumbnail(path: &Path, px: i32, icon_only: bool) -> WinResult<(Vec<u8>, bool)> {
    unsafe {
        if let Some(icon) = yellow_icon(path, px.min(256)) {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let png = wic.CreateBitmapFromHICON(icon).and_then(|b| encode_png(&wic, &b.into()));
            let _ = DestroyIcon(icon);
            return Ok((png?, true));
        }
        let factory: IShellItemImageFactory = shell_item(path)?;
        let size = SIZE { cx: px, cy: px };
        let content = if icon_only { None } else { factory.GetImage(size, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK).ok() };
        let (bitmap, icon) = match content {
            Some(b) => (b, false),
            None => {
                // Windows can refuse an icon for a moment when the file is new, so ask again.
                let icon = || factory.GetImage(SIZE { cx: px.min(256), cy: px.min(256) }, SIIGBF_ICONONLY);
                let mut found = icon();
                for _ in 0..6 {
                    if found.is_ok() { break; }
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    found = icon();
                }
                (found?, true)
            }
        };
        let encode = || -> WinResult<Vec<u8>> {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            encode_png(&wic, &wic.CreateBitmapFromHBITMAP(bitmap, HPALETTE::default(), WICBitmapUsePremultipliedAlpha)?.into())
        };
        let png = encode();
        let _ = DeleteObject(bitmap.into());
        Ok((png?, icon))
    }
}
fn encode_png(wic: &IWICImagingFactory, source: &IWICBitmapSource) -> WinResult<Vec<u8>> {
    unsafe {
        let stream = CreateStreamOnHGlobal(Default::default(), true)?;
        let encoder = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.unwrap();
        frame.Initialize(None)?;
        frame.WriteSource(source, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut end = 0;
        stream.Seek(0, STREAM_SEEK_CUR, Some(&mut end))?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut png = vec![0u8; end as usize];
        stream.Read(png.as_mut_ptr() as _, png.len() as u32, None).ok()?;
        Ok(png)
    }
}

/// Opens a PDF with Windows' own reader. Runs on its own thread because it blocks.
fn with_pdf<T: Send + 'static>(path: PathBuf, f: impl FnOnce(windows::Data::Pdf::PdfDocument) -> WinResult<T> + Send + 'static) -> WinResult<T> {
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let file = windows::Storage::StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_path()))?.join()?;
        f(windows::Data::Pdf::PdfDocument::LoadFromFileAsync(&file)?.join()?)
    })
    .join()
    .unwrap_or_else(|_| Err(E_ABORT.into()))
}
pub fn pdf_count(path: PathBuf) -> WinResult<u32> { with_pdf(path, |pdf| pdf.PageCount()) }
/// One page as PNG. The first page is number 0.
pub fn pdf_page(path: PathBuf, number: u32) -> WinResult<Vec<u8>> {
    use windows::Data::Pdf::PdfPageRenderOptions;
    use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
    with_pdf(path, move |pdf| {
        let page = pdf.GetPage(number)?;
        let options = PdfPageRenderOptions::new()?;
        options.SetDestinationHeight(1400)?;
        let stream = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&stream, &options)?.join()?;
        let size = stream.Size()? as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(size)?.join()?;
        let mut png = vec![0; size as usize];
        reader.ReadBytes(&mut png)?;
        Ok(png)
    })
}

/// What a helper program prints, up to 256 KB. A damaged file can crash or hang the helper, never this app.
fn output_of(command: &mut std::process::Command) -> Option<Vec<u8>> {
    use std::{io::Read, os::windows::process::CommandExt, process::Stdio};
    const NO_CONSOLE: u32 = 0x0800_0000;
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(NO_CONSOLE).spawn().ok()?;
    let out = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = out.take(256 << 10).read_to_end(&mut text);
        let _ = tx.send(text);
    });
    let text = rx.recv_timeout(std::time::Duration::from_secs(8)).ok();
    let _ = child.kill();
    let _ = child.wait();
    text.filter(|t| !t.is_empty())
}
/// Lists an archive with the tar program that comes with Windows. It gets an open file instead of a path,
/// because the file can then still be deleted while it is being read.
pub fn archive_list(path: &Path) -> Option<Vec<u8>> {
    let tar = known_folder(&FOLDERID_System)?.join("tar.exe");
    output_of(std::process::Command::new(tar).args(["-tvf", "-"]).stdin(std::fs::File::open(path).ok()?))
}
pub const READ_TEXT: &str = "--read-text";
/// Text of an old Office file, read by the filters Windows Search uses. This app starts itself again
/// as the helper, on a copy, so the file itself is never held open.
pub fn office_text(path: &Path) -> Option<Vec<u8>> {
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if std::fs::metadata(path).ok()?.len() > 60 << 20 { return None; }
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let copy = std::env::temp_dir().join(format!("tinderust-{}-{n}.{}", std::process::id(), path.extension()?.to_str()?));
    let text = std::fs::copy(path, &copy).ok().and_then(|_| output_of(std::process::Command::new(std::env::current_exe().ok()?).arg(READ_TEXT).arg(&copy)));
    let _ = std::fs::remove_file(&copy);
    text
}
/// The helper's side of office_text.
pub fn filter_text(path: &Path) -> WinResult<String> {
    use windows::Win32::Storage::IndexServer::*;
    use windows::core::Interface;
    const LAST_TEXT: i32 = 0x41709;
    let mut text = String::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut raw = std::ptr::null_mut();
        LoadIFilter(&HSTRING::from(path), None, &mut raw)?;
        let filter = IFilter::from_raw(raw);
        let mut flags = 0;
        let wanted = IFILTER_INIT_CANON_PARAGRAPHS.0 | IFILTER_INIT_HARD_LINE_BREAKS.0 | IFILTER_INIT_CANON_SPACES.0 | IFILTER_INIT_APPLY_INDEX_ATTRIBUTES.0;
        HRESULT(filter.Init(wanted as u32, &[], &mut flags)).ok()?;
        let mut chunk = STAT_CHUNK::default();
        while text.len() < 256 << 10 && filter.GetChunk(&mut chunk) >= 0 {
            if chunk.flags != CHUNK_TEXT { continue; }
            if chunk.breakType != CHUNK_NO_BREAK && !text.is_empty() { text.push(if chunk.breakType == CHUNK_EOW { ' ' } else { '\n' }); }
            loop {
                let (mut part, mut len) = ([0u16; 4096], 4095);
                let code = filter.GetText(&mut len, PWSTR(part.as_mut_ptr()));
                if code < 0 { break; }
                text.push_str(&String::from_utf16_lossy(&part[..(len as usize).min(4096)]));
                if code == LAST_TEXT || len == 0 { break; }
            }
        }
    }
    Ok(text.replace("\r\n", "\n").replace('\r', "\n").replace('\0', ""))
}
/// Opens the author's page in the user's browser. The address is fixed, so the page cannot open anything else.
pub fn open_author() {
    unsafe { ShellExecuteW(None, w!("open"), w!("https://guns.lol/leachou0"), None, None, SW_SHOWNORMAL); }
}

/// Opens the author's other app, Services Reimagined, on GitHub.
pub fn open_services() {
    unsafe { ShellExecuteW(None, w!("open"), w!("https://github.com/leachou0/Services-Reimagined"), None, None, SW_SHOWNORMAL); }
}
/// Opens the page with the latest release in the user's browser.
pub fn open_release() {
    unsafe { ShellExecuteW(None, w!("open"), w!("https://github.com/leachou0/Tinderust/releases/latest"), None, None, SW_SHOWNORMAL); }
}
/// Waits for another copy of this program to close, but not forever.
pub fn wait_for(process: u32) {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, process) else { return };
        WaitForSingleObject(handle, 8000);
        let _ = CloseHandle(handle);
    }
}

// ---- The window ----
pub const NO_WEBVIEW: &str = "Microsoft Edge WebView2 could not start. It comes with Windows 11 and can be reinstalled from Microsoft.";
pub fn event_loop() -> EventLoop<String> { EventLoopBuilder::<String>::with_user_event().build() }
pub fn dress(builder: WindowBuilder) -> WindowBuilder {
    builder
        .with_window_icon(Icon::from_resource(1, Some(PhysicalSize::new(16, 16))).ok())
        .with_taskbar_icon(Icon::from_resource(1, Some(PhysicalSize::new(256, 256))).ok())
        .with_decorations(false).with_undecorated_shadow(true).with_visible(false)
}
pub fn owner(window: &Window) -> isize { window.hwnd() as isize }
pub fn put_page(page: WebViewBuilder, window: &Window) -> wry::Result<WebView> { page.build(window) }
pub fn round_corners(window: &Window) {
    use windows::Win32::{Foundation::HWND, Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute}};
    let round = DWMWCP_ROUND;
    unsafe { let _ = DwmSetWindowAttribute(HWND(window.hwnd() as _), DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, size_of_val(&round) as u32); }
}
/// Windows 11 draws a thin grey line around the window. Giving it the page's own color makes it disappear.
pub fn color_edge(window: &Window, (r, g, b): (u8, u8, u8)) {
    use windows::Win32::{Foundation::{COLORREF, HWND}, Graphics::Dwm::{DWMWA_BORDER_COLOR, DwmSetWindowAttribute}};
    let edge = COLORREF(u32::from_le_bytes([r, g, b, 0]));
    unsafe { let _ = DwmSetWindowAttribute(HWND(window.hwnd() as _), DWMWA_BORDER_COLOR, &edge as *const _ as _, size_of_val(&edge) as u32); }
}
/// Shows the new window only once its color is painted. Windows fills it with white before that, and
/// its opening fade would show that white, so the window stays cloaked for that moment.
pub fn appear(window: &Window) {
    use windows::Win32::{Foundation::HWND, Graphics::{Dwm::{DWMWA_CLOAK, DwmFlush, DwmSetWindowAttribute}, Gdi::{RDW_ERASE, RDW_ERASENOW, RDW_INVALIDATE, RedrawWindow}}};
    let handle = HWND(window.hwnd() as _);
    let cloak = |on: i32| unsafe { let _ = DwmSetWindowAttribute(handle, DWMWA_CLOAK, &on as *const _ as _, size_of_val(&on) as u32); };
    cloak(1);
    window.set_visible(true);
    unsafe {
        let _ = RedrawWindow(Some(handle), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ERASENOW);
        let _ = DwmFlush();
    }
    cloak(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn on_com<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        Pool::new(1).run(move || tx.send(f()).unwrap());
        rx.recv().unwrap()
    }
    fn folder(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("swipe-shell-{}-{tag}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        crate::guard::real_path(&d).unwrap()
    }

    #[test]
    fn each_file_manager_gets_its_own_select_arguments() {
        let args = |app: &str| select_args(Path::new(app), Path::new(r"C:\a b\ş.txt"));
        assert_eq!(args(r"C:\x\RustyFiles.exe"), Some(vec!["--select".into(), r"C:\a b\ş.txt".into()]));
        assert_eq!(args(r"C:\x\arke.exe"), Some(vec![r"C:\a b\ş.txt".into()]));
        assert_eq!(args(r"C:\Windows\explorer.exe"), None);
    }
    #[test]
    fn arke_reply_gives_the_active_folder_only() {
        let reply = |kind: &str| format!(r#"{{"v":1,"windows":[{{"active":true,"tabs":[{{"active":false,"panes":[{{"active":true,"location":{{"kind":"folder","path":"C:\\No"}}}}]}},
            {{"active":true,"panes":[{{"active":false,"location":{{"kind":"folder","path":"E:\\No"}}}},{{"active":true,"location":{{"kind":"{kind}","path":"D:\\Work"}}}}]}}]}}]}}"#);
        assert_eq!(arke_active_folder(reply("folder").as_bytes()), Some(PathBuf::from(r"D:\Work")));
        assert_eq!(arke_active_folder(reply("search").as_bytes()), None);
        assert_eq!(arke_active_folder(br#"{"v":1,"windows":[]}"#), None);
        assert_eq!(arke_active_folder(b"nonsense"), None);
    }
    #[test]
    fn odd_names_go_to_the_bin_and_come_back() {
        let d = folder("round");
        for name in ["plain.txt", "mom's [final] $5 & more.txt", "göl kenarı şubat ✞.txt", "no extension"] {
            let p = d.join(name);
            fs::write(&p, name).unwrap();
            let q = p.clone();
            let bin = on_com(move || recycle(&q)).unwrap().expect("no bin path");
            assert!(!p.exists() && bin.is_file() && note_for(&bin).unwrap().is_file(), "{name}: {bin:?}");
            restore(&bin, &p).unwrap();
            assert_eq!(fs::read_to_string(&p).unwrap(), name);
            assert!(!bin.exists() && !note_for(&bin).unwrap().exists());
        }
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn restore_never_overwrites() {
        let d = folder("over");
        let p = d.join("a.txt");
        fs::write(&p, "old").unwrap();
        let q = p.clone();
        let bin = on_com(move || recycle(&q)).unwrap().unwrap();
        fs::write(&p, "new").unwrap();
        assert!(restore(&bin, &p).unwrap_err().contains("now has that name"));
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
        fs::remove_file(&p).unwrap();
        restore(&bin, &p).unwrap();
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_locked_file_stays() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = folder("lock");
        let p = d.join("busy.txt");
        fs::write(&p, "x").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap();
        let q = p.clone();
        let e = on_com(move || recycle(&q)).unwrap_err();
        assert!(p.exists(), "{e}");
        assert_eq!(e, "Another program is using it.");
        drop(held);
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn old_office_text_is_read_and_a_listing_does_not_hold_the_file() {
        let d = folder("text");
        let p = d.join("a.rtf");
        fs::write(&p, r"{\rtf1\ansi{\fonttbl{\f0 Arial;}}\f0 Dear {\b reader}\par second line}").unwrap();
        let q = p.clone();
        let text = on_com(move || filter_text(&q)).unwrap();
        assert!(text.contains("Dear reader") && text.contains("second line") && !text.contains("fonttbl"), "{text}");
        let tar = d.join("a.tar");
        assert!(std::process::Command::new("tar").current_dir(&d).args(["-cf", "a.tar", "a.rtf"]).status().unwrap().success());
        assert!(String::from_utf8(archive_list(&tar).unwrap()).unwrap().contains("a.rtf"));
        assert!(archive_list(&p).is_none());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn pictures_pdfs_and_unknown_files_get_a_png() {
        let d = folder("thumb");
        crate::demo::fill(&d);
        for (name, icon) in [("beach at noon.jpg", Some(false)), ("printer-driver-setup.zip", Some(true)), ("lake ride.mp4", None)] {
            let p = d.join(name);
            let (png, was_icon) = on_com(move || thumbnail(&p, 256, false)).unwrap();
            assert!(png.starts_with(b"\x89PNG"), "{name}");
            if let Some(icon) = icon { assert_eq!(was_icon, icon, "{name}"); }
            let p = d.join(name);
            assert!(on_com(move || thumbnail(&p, 256, true)).unwrap().1, "{name}");
        }
        assert_eq!(pdf_count(d.join("invoice 0042.pdf")).unwrap(), 1);
        assert!(pdf_page(d.join("invoice 0042.pdf"), 1).is_err());
        assert!(pdf_page(d.join("invoice 0042.pdf"), 0).unwrap().starts_with(b"\x89PNG"));
        fs::remove_dir_all(d).unwrap();
    }
}

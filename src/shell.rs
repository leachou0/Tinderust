//! Everything that talks to Windows: Recycle Bin, folder picker, thumbnails, PDF pages.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use windows::Win32::Foundation::{CloseHandle, E_ABORT, ERROR_CANCELLED, HWND, SIZE};
use windows::Win32::Graphics::Gdi::{DeleteObject, HPALETTE};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId, SW_SHOWNORMAL};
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

/// PNG from Windows' own thumbnailer. Covers videos, HEIC, RAW, Office files and more when a
/// thumbnailer is installed. The bool is true when only the file type icon was available.
pub fn thumbnail(path: &Path, px: i32) -> WinResult<(Vec<u8>, bool)> {
    unsafe {
        let factory: IShellItemImageFactory = shell_item(path)?;
        let size = SIZE { cx: px, cy: px };
        let (bitmap, icon) = match factory.GetImage(size, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK) {
            Ok(b) => (b, false),
            Err(_) => {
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
            let source = wic.CreateBitmapFromHBITMAP(bitmap, HPALETTE::default(), WICBitmapUsePremultipliedAlpha)?;
            let stream = CreateStreamOnHGlobal(Default::default(), true)?;
            let encoder = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let mut frame = None;
            encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
            let frame = frame.unwrap();
            frame.Initialize(None)?;
            frame.WriteSource(&source, std::ptr::null())?;
            frame.Commit()?;
            encoder.Commit()?;
            let mut end = 0;
            stream.Seek(0, STREAM_SEEK_CUR, Some(&mut end))?;
            stream.Seek(0, STREAM_SEEK_SET, None)?;
            let mut png = vec![0u8; end as usize];
            stream.Read(png.as_mut_ptr() as _, png.len() as u32, None).ok()?;
            Ok(png)
        };
        let png = encode();
        let _ = DeleteObject(bitmap.into());
        Ok((png?, icon))
    }
}

/// First page of a PDF as PNG, drawn by Windows. Runs on its own thread because it blocks.
pub fn pdf_page(path: PathBuf) -> WinResult<Vec<u8>> {
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Storage::{StorageFile, Streams::{DataReader, InMemoryRandomAccessStream}};
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_path()))?.join()?;
        let page = PdfDocument::LoadFromFileAsync(&file)?.join()?.GetPage(0)?;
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
    .join()
    .unwrap_or_else(|_| Err(E_ABORT.into()))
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
    fn pictures_pdfs_and_unknown_files_get_a_png() {
        let d = folder("thumb");
        crate::demo::fill(&d);
        for (name, icon) in [("beach at noon.jpg", Some(false)), ("printer-driver-setup.zip", Some(true)), ("lake ride.mp4", None)] {
            let p = d.join(name);
            let (png, was_icon) = on_com(move || thumbnail(&p, 256)).unwrap();
            assert!(png.starts_with(b"\x89PNG"), "{name}");
            if let Some(icon) = icon { assert_eq!(was_icon, icon, "{name}"); }
        }
        assert!(pdf_page(d.join("invoice 0042.pdf")).unwrap().starts_with(b"\x89PNG"));
        fs::remove_dir_all(d).unwrap();
    }
}

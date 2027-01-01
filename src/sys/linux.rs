//! Everything that talks to a Linux desktop: Trash, folder picker, thumbnails, PDF pages, the window.
use super::{Layout, unix::*};
use gtk::{gdk_pixbuf::Pixbuf, gio, glib, prelude::*};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;
use tao::{event_loop::{EventLoop, EventLoopBuilder}, platform::unix::{EventLoopBuilderExtUnix, WindowExtUnix}, window::{Icon, Window, WindowBuilder}};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtUnix};

pub fn with_memory(job: impl FnOnce()) { job() }

pub fn data_base() -> Option<PathBuf> { Some(glib::user_data_dir()).filter(|d| d.is_absolute()) }
pub fn layout(data_dir: &Path, real: fn(PathBuf) -> PathBuf) -> Layout {
    use glib::UserDirectory::*;
    let home = real(home().expect("no user folder"));
    let places = [("Downloads", Downloads), ("Pictures", Pictures), ("Videos", Videos), ("Music", Music), ("Desktop", Desktop), ("Documents", Documents)]
        .into_iter().filter_map(|(name, id)| Some((name, real(glib::user_special_dir(id)?))))
        // Without its own folder, a desktop names the whole user folder here.
        .filter(|(_, path)| path.is_dir() && *path != home && path.starts_with(&home)).collect();
    let share = real(data_base().unwrap_or_else(|| home.join(".local/share")));
    let mut protected: Vec<PathBuf> = ["/etc", "/usr", "/bin", "/sbin", "/lib", "/lib64", "/boot", "/dev", "/proc", "/sys", "/run", "/var", "/opt", "/snap", "/root"]
        .into_iter().map(PathBuf::from).filter(|p| !home.starts_with(p)).collect();
    protected.extend([share.join("Trash"), share.join("keyrings"), home.join(".local/share/Trash"), home.join(".local/share/keyrings"), home.join(".gnupg"), real(data_dir.to_path_buf())]);
    let careful = ["snap", "bin", "go", "Applications"].into_iter().map(|d| home.join(d)).collect();
    Layout { home, places, protected, careful }
}
/// The AppImage file. None for a copy that came another way, which then cannot update itself.
pub fn program() -> Option<PathBuf> { std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()) }
pub fn is_private(_: &std::fs::Metadata) -> bool { false }

pub fn alert(text: &str) {
    eprintln!("{text}");
    if gtk::init().is_err() { return; }
    let dialog = gtk::MessageDialog::new(None::<&gtk::Window>, gtk::DialogFlags::MODAL, gtk::MessageType::Error, gtk::ButtonsType::Close, text);
    dialog.set_title("Tinderust");
    dialog.run();
}

// ---- Trash, as described at specifications.freedesktop.org/trash-spec ----
fn trash() -> Option<PathBuf> { Some(data_base()?.join("Trash")) }
/// The note with the original path that belongs to a file in the Trash.
pub fn note_for(bin_path: &Path) -> Option<PathBuf> {
    let mut name = bin_path.file_name()?.to_owned();
    name.push(".trashinfo");
    Some(bin_path.parent()?.parent()?.join("info").join(name))
}
/// A path as the note stores it: everything but plain letters, digits and a few signs as %XX.
fn encoded(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().iter().map(|b| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => (*b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}
/// Moves a file to the Trash. Returns where its contents now live, for undo. The file is only ever
/// renamed, so when that does not work it stays where it is.
pub fn recycle(path: &Path) -> std::result::Result<Option<PathBuf>, String> {
    use std::io::{ErrorKind, Write};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let trash = trash().ok_or("It does not fit in the Recycle Bin, or the bin is turned off.")?;
    for part in ["files", "info"] {
        let folder = trash.join(part);
        let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder);
        if !std::fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir()) { return Err("It does not fit in the Recycle Bin, or the bin is turned off.".into()); }
    }
    let drive = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.dev()).ok();
    if drive(path).is_none() || drive(path) != drive(&trash.join("files")) { return Err("It does not fit in the Recycle Bin, or the bin is turned off.".into()); }
    let when = glib::DateTime::now_local().and_then(|t| t.format("%Y-%m-%dT%H:%M:%S")).map_err(|e| e.to_string())?;
    let note_text = format!("[Trash Info]\nPath={}\nDeletionDate={when}\n", encoded(path));
    let name = path.file_name().ok_or("It is no longer in the folder.")?;
    let end = path.extension().filter(|e| e.len() < 20).map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 1..10_000 {
        // The note's name is longer than the file's, and both must fit in 255 bytes.
        let free = if n == 1 && name.len() < 240 { name.to_owned() } else if name.len() < 220 {
            format!("{}.{n}{end}", path.file_stem().unwrap_or(name).to_string_lossy()).into()
        } else { format!("tinderust-{}-{n}{end}", std::process::id()).into() };
        let bin = trash.join("files").join(free);
        let note = note_for(&bin).unwrap();
        // The note comes first and only if its name is free. That reserves the name for this file.
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&note).and_then(|mut f| f.write_all(note_text.as_bytes())) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
        match move_to_free(path, &bin) {
            Ok(()) => return Ok(Some(bin)),
            Err(e) => {
                let _ = std::fs::remove_file(&note);
                match e.kind() {
                    ErrorKind::AlreadyExists => continue,
                    ErrorKind::PermissionDenied => return Err("Windows denied access to it.".into()),
                    _ => return Err(e.to_string()),
                }
            }
        }
    }
    Err("Windows did not delete it.".into())
}
/// Number of items and bytes in the Trash of the user folder, the only one this app uses.
#[cfg(not(feature = "testing"))]
pub fn bin_size(_: &[PathBuf]) -> std::result::Result<Option<(u64, u64)>, String> {
    let files = trash().ok_or("There is no folder for app data.")?.join("files");
    if !files.exists() { return Ok(Some((0, 0))); }
    weigh(&files).map(Some).map_err(|e| e.to_string())
}
/// Deletes everything in that Trash for good. The page asks first.
#[cfg(not(feature = "testing"))]
pub fn empty_bin(_: &[PathBuf]) -> std::result::Result<(), String> {
    let trash = trash().ok_or("There is no folder for app data.")?;
    let mut failed = None;
    for part in ["files", "info"] {
        let folder = trash.join(part);
        // Never through a link, which could lead anywhere.
        if !std::fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir()) { continue; }
        for entry in std::fs::read_dir(&folder).map_err(|e| e.to_string())?.flatten() {
            let path = entry.path();
            if part == "info" && path.extension().is_some_and(|e| e == "trashinfo") && trash.join("files").join(path.file_stem().unwrap_or_default()).symlink_metadata().is_ok() { continue; }
            let result = if entry.file_type().is_ok_and(|t| t.is_dir()) { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
            if let Err(e) = result { failed = Some(e.to_string()); }
        }
    }
    let _ = std::fs::remove_file(trash.join("directorysizes")); // only remembers sizes of what was in there
    failed.map_or(Ok(()), Err)
}

/// Runs something on the thread that owns the windows and waits for what it sends back.
fn on_main<T: Send + 'static>(wait: Option<Duration>, job: impl FnOnce(mpsc::Sender<T>) + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    glib::MainContext::default().invoke(move || job(tx));
    match wait { Some(wait) => rx.recv_timeout(wait).ok(), None => rx.recv().ok() }
}
/// The desktop's own folder window. Returns None when the user cancels.
pub fn pick_folder(_: isize) -> Result<Option<PathBuf>> {
    Ok(on_main(None, |tx| {
        let parent = gtk::Window::list_toplevels().into_iter().find_map(|w| w.downcast::<gtk::ApplicationWindow>().ok());
        let dialog = gtk::FileChooserNative::new(Some("Choose a folder to clean out"), parent.as_ref(), gtk::FileChooserAction::SelectFolder, Some("Choose folder"), None);
        let keep = dialog.clone(); // lives until the answer
        dialog.connect_response(move |_, answer| {
            let _ = tx.send(if answer == gtk::ResponseType::Accept { keep.filename() } else { None });
            keep.destroy();
        });
        dialog.show();
    }).flatten())
}
/// Shows a file in the file manager. Those that cannot select a file show its folder.
pub fn reveal(path: &Path) {
    let file = gio::File::for_path(path);
    let shown = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).and_then(|bus| {
        let names: Vec<String> = vec![file.uri().into()];
        bus.call_sync(Some("org.freedesktop.FileManager1"), "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1", "ShowItems",
            Some(&(names, "").to_variant()), None, gio::DBusCallFlags::NONE, 5000, gio::Cancellable::NONE)
    });
    if shown.is_err() { if let Some(folder) = file.parent() { open_address(&folder.uri()); } }
}
pub fn open_address(address: &str) {
    let address = address.to_string();
    glib::MainContext::default().invoke(move || { let _ = gio::AppInfo::launch_default_for_uri(&address, gio::AppLaunchContext::NONE); });
}

fn png(picture: &Pixbuf) -> Result<Vec<u8>> { Ok(picture.save_to_bufferv("png", &[])?) }
fn is_png(data: &Vec<u8>) -> bool { data.starts_with(b"\x89PNG") }
/// PNG of what is in a picture, PDF or video, or else the icon for its type. The bool is true for an icon.
pub fn thumbnail(path: &Path, px: i32, icon_only: bool) -> Result<(Vec<u8>, bool)> {
    if !icon_only {
        let kind = gio::content_type_guess(Some(path), None::<&[u8]>).0;
        let content = if kind.starts_with("image/") {
            Pixbuf::from_file_at_scale(path, px, px, true).ok().and_then(|p| p.apply_embedded_orientation()).and_then(|p| png(&p).ok())
        } else if kind == "application/pdf" {
            render_pdf(path, 0, px)
        } else if kind.starts_with("video/") {
            // Installed on many desktops. Without it, a video shows its icon here and still plays in the app.
            output_of(Command::new("ffmpegthumbnailer").arg("-i").arg(path).args(["-s", &px.to_string(), "-c", "png", "-o", "-"]), 20 << 20).filter(is_png)
        } else { None };
        if let Some(data) = content { return Ok((data, false)); }
    }
    let path = path.to_path_buf();
    let size = px.clamp(32, 256);
    on_main(Some(Duration::from_secs(5)), move |tx| {
        let find = || {
            let icon = gio::content_type_get_icon(&gio::content_type_guess(Some(&path), None::<&[u8]>).0);
            let theme = gtk::IconTheme::default()?;
            let found = theme.lookup_by_gicon(&icon, size, gtk::IconLookupFlags::FORCE_SIZE).and_then(|i| i.load_icon().ok())
                .or_else(|| theme.load_icon("text-x-generic", size, gtk::IconLookupFlags::FORCE_SIZE).ok().flatten())?;
            png(&found).ok()
        };
        let _ = tx.send(find());
    }).flatten().map(|data| (data, true)).ok_or_else(|| "No preview for this file.".into())
}

/// The PDF tools of the Poppler project, which the AppImage brings along.
pub fn pdf_count(path: PathBuf) -> Result<u32> {
    let text = output_of(Command::new("pdfinfo").arg(&path), TEXT_LIMIT).ok_or("No preview for this file.")?;
    let text = String::from_utf8_lossy(&text);
    Ok(text.lines().find_map(|l| l.strip_prefix("Pages:")?.trim().parse().ok()).ok_or("No preview for this file.")?)
}
fn render_pdf(path: &Path, number: u32, px: i32) -> Option<Vec<u8>> {
    let page = (number + 1).to_string();
    output_of(Command::new("pdftocairo").args(["-png", "-singlefile", "-f", &page, "-l", &page, "-scale-to", &px.to_string()]).arg(path).arg("-"), 60 << 20).filter(is_png)
}
/// One page as PNG. The first page is number 0.
pub fn pdf_page(path: PathBuf, number: u32) -> Result<Vec<u8>> { Ok(render_pdf(&path, number, 1400).ok_or("No preview for this file.")?) }

pub fn archive_list(path: &Path) -> Option<Vec<u8>> {
    // bsdtar reads zip, 7z, rar and iso as well. The plain one only knows tar files.
    ["bsdtar", "tar"].into_iter().find_map(|tar| output_of(Command::new(tar).args(["-tvf", "-"]).stdin(std::fs::File::open(path).ok()?), TEXT_LIMIT))
}
/// Old Office files, if a program that reads them is installed.
pub fn office_text(path: &Path) -> Option<Vec<u8>> {
    let tool = match path.extension()?.to_str()?.to_lowercase().as_str() { "doc" | "dot" => "catdoc", "xls" | "xlt" => "xls2csv", "ppt" | "pps" => "catppt", _ => return None };
    output_of(Command::new(tool).args(["-d", "utf-8"]).arg(path), TEXT_LIMIT)
}

// ---- The window ----
pub const NO_WEBVIEW: &str = "The web view could not start. Tinderust needs WebKitGTK 4.1.";
pub fn event_loop() -> EventLoop<String> {
    glib::set_prgname(Some("tinderust")); // so the desktop finds the icon that belongs to the window
    EventLoopBuilder::<String>::with_user_event().with_app_id("io.github.leachou0.Tinderust").build()
}
pub fn dress(builder: WindowBuilder) -> WindowBuilder {
    let icon = Pixbuf::from_read(&include_bytes!("../../assets/icon.png")[..]).ok().and_then(|p| {
        let p = p.add_alpha(false, 0, 0, 0).ok()?;
        let (w, h, row) = (p.width() as usize, p.height() as usize, p.rowstride() as usize);
        let bytes = p.read_pixel_bytes();
        Icon::from_rgba((0..h).flat_map(|y| bytes[y * row..y * row + w * 4].to_vec()).collect(), w as u32, h as u32).ok()
    });
    builder.with_window_icon(icon).with_decorations(false)
}
pub fn owner(_: &Window) -> isize { 0 }
pub fn put_page(page: WebViewBuilder, window: &Window) -> wry::Result<WebView> { page.build_gtk(window.default_vbox().expect("tao adds this box")) }
pub fn round_corners(_: &Window) {}
pub fn color_edge(_: &Window, _: (u8, u8, u8)) {}
pub fn appear(_: &Window) {}

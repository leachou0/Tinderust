//! Everything that talks to macOS: Trash, folder picker, Quick Look thumbnails, PDF pages, the window.
use super::{Layout, unix::*};
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::{Retained, autoreleasepool}, sel};
use objc2_app_kit::*;
use objc2_core_foundation::{CFDictionary, CFString, CFURL, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSError, NSFileManager, NSNumber, NSPoint, NSRect, NSSize, NSString, NSURL, ns_string};
use objc2_image_io::*;
use objc2_pdf_kit::{PDFDisplayBox, PDFDocument};
use objc2_quick_look_thumbnailing::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use tao::{dpi::LogicalPosition, event_loop::{EventLoop, EventLoopBuilder}, platform::macos::WindowBuilderExtMacOS, window::{Window, WindowBuilder}};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtDarwin};

/// macOS hands out objects that are only freed at the end of such a pool.
pub fn with_memory(job: impl FnOnce()) { autoreleasepool(|_| job()) }
fn text(path: &Path) -> Retained<NSString> { NSString::from_str(&path.to_string_lossy()) }
fn url(path: &Path) -> Retained<NSURL> { NSURL::fileURLWithPath(&text(path)) }

pub fn data_base() -> Option<PathBuf> { Some(home()?.join("Library/Application Support")) }
pub fn layout(data_dir: &Path, real: fn(PathBuf) -> PathBuf) -> Layout {
    let home = real(home().expect("no user folder"));
    let places = [("Downloads", "Downloads"), ("Pictures", "Pictures"), ("Videos", "Movies"), ("Music", "Music"), ("Desktop", "Desktop"), ("Documents", "Documents")]
        .into_iter().map(|(name, folder)| (name, real(home.join(folder)))).filter(|(_, path)| path.is_dir() && path.starts_with(&home)).collect();
    let library = home.join("Library");
    let mut protected: Vec<PathBuf> = ["/System", "/Library", "/Applications", "/usr", "/bin", "/sbin", "/etc", "/private", "/var", "/opt", "/cores", "/dev", "/Volumes", "/Network"]
        .into_iter().map(PathBuf::from).filter(|p| !home.starts_with(p)).collect();
    protected.extend([".Trash", ".gnupg"].map(|d| home.join(d)));
    // Passwords, mail, messages and other data that macOS and its own apps keep.
    protected.extend(["Accounts", "Application Support/AddressBook", "Application Support/com.apple.TCC", "Application Support/Knowledge", "Calendars", "Containers", "Cookies", "Group Containers",
        "HomeKit", "IdentityServices", "Keychains", "Mail", "Messages", "Metadata", "Passes", "Photos", "Preferences", "Safari"].map(|d| library.join(d)));
    protected.push(real(data_dir.to_path_buf()));
    Layout { careful: vec![library, home.join("Applications")], home, places, protected }
}
/// A Mac app is a signed folder. Replacing one file in it would break it, so updates are downloaded by the user.
pub fn program() -> Option<PathBuf> { None }
/// Hidden files, and files that are only in iCloud. Reading one of those would download it.
pub fn is_private(m: &std::fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    const HIDDEN: u32 = 0x8000;
    const ONLY_ONLINE: u32 = 0x4000_0000;
    m.st_flags() & (HIDDEN | ONLY_ONLINE) != 0
}
pub fn alert(message: &str) {
    eprintln!("{message}");
    let Some(mtm) = MainThreadMarker::new() else { return };
    let alert = NSAlert::new(mtm);
    alert.setMessageText(ns_string!("Tinderust"));
    alert.setInformativeText(&NSString::from_str(message));
    alert.runModal();
}

// ---- Trash ----
/// Finder keeps no separate notes.
pub fn note_for(_: &Path) -> Option<PathBuf> { None }
/// Moves a file to the Trash. Returns where its contents now live, for undo.
pub fn recycle(path: &Path) -> std::result::Result<Option<PathBuf>, String> {
    let mut place = None;
    NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url(path), Some(&mut place)).map_err(|e| why(&e))?;
    if path.symlink_metadata().is_ok() { return Err("Windows did not delete it.".into()); }
    Ok(place.and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string())))
}
fn why(e: &NSError) -> String {
    const NO_PERMISSION: isize = 513;
    if e.code() == NO_PERMISSION { "Windows denied access to it.".into() } else { e.localizedDescription().to_string() }
}
/// Number of items and bytes in the user's Trash. None when macOS does not let this app look inside,
/// which it only does after the user allowed it under Full Disk Access.
#[cfg(not(feature = "testing"))]
pub fn bin_size(_: &[PathBuf]) -> std::result::Result<Option<(u64, u64)>, String> {
    Ok(home().and_then(|h| weigh(&h.join(".Trash")).ok()))
}
/// Asks Finder to empty the Trash for good. The page asks the user first, and macOS once whether this app may ask Finder.
#[cfg(not(feature = "testing"))]
pub fn empty_bin(_: &[PathBuf]) -> std::result::Result<(), String> {
    let out = Command::new("/usr/bin/osascript").args(["-e", "tell application \"Finder\"", "-e", "set warns to warns before emptying of trash", "-e", "set warns before emptying of trash to false",
        "-e", "try", "-e", "empty trash", "-e", "on error problem number code", "-e", "set warns before emptying of trash to warns", "-e", "error problem number code", "-e", "end try",
        "-e", "set warns before emptying of trash to warns", "-e", "end tell"]).output().map_err(|e| e.to_string())?;
    if out.status.success() { return Ok(()); }
    Err("macOS did not let Tinderust empty the Trash. Allow it in System Settings, Privacy & Security, Automation, or empty it in Finder.".into())
}

/// The normal Mac folder window. Returns None when the user cancels.
pub fn pick_folder(_: isize) -> Result<Option<PathBuf>> {
    Ok(dispatch2::run_on_main(|mtm| {
        let panel = NSOpenPanel::openPanel(mtm);
        panel.setCanChooseDirectories(true);
        panel.setCanChooseFiles(false);
        panel.setMessage(Some(ns_string!("Choose a folder to clean out")));
        panel.setPrompt(Some(ns_string!("Choose folder")));
        (panel.runModal() == NSModalResponseOK).then(|| panel.URL()?.path().map(|p| PathBuf::from(p.to_string())))?
    }))
}
/// Shows a file in Finder.
pub fn reveal(path: &Path) { let _ = Command::new("/usr/bin/open").arg("-R").arg(path).status(); }
pub fn open_address(address: &str) { let _ = Command::new("/usr/bin/open").arg(address).status(); }

fn png(image: &CGImage) -> Result<Vec<u8>> {
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), image);
    let data = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) };
    Ok(data.ok_or("No preview for this file.")?.to_vec())
}
fn picture_png(image: &NSImage, width: f64, height: f64) -> Result<Vec<u8>> {
    let mut area = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));
    let image = unsafe { image.CGImageForProposedRect_context_hints(&mut area, None, None) };
    png(&*image.ok_or("No preview for this file.")?)
}
/// A small version of a picture, turned the way the camera was held. None when the file is no picture.
fn small_picture(path: &Path, px: i32) -> Option<Vec<u8>> {
    let (url, yes, size) = (url(path), NSNumber::new_bool(true), NSNumber::new_i32(px));
    // These types are the same object under two names.
    let key = |k: &'static CFString| unsafe { &*(k as *const CFString).cast::<NSString>() };
    let keys = unsafe { [key(kCGImageSourceCreateThumbnailFromImageAlways), key(kCGImageSourceCreateThumbnailWithTransform), key(kCGImageSourceThumbnailMaxPixelSize)] };
    let options = NSDictionary::from_slices(&keys, &[&*yes, &*yes, &*size]);
    let source = unsafe { CGImageSource::with_url(&*Retained::as_ptr(&url).cast::<CFURL>(), None) }?;
    let image = unsafe { source.thumbnail_at_index(0, Some(&*Retained::as_ptr(&options).cast::<CFDictionary>())) }?;
    png(&image).ok()
}
/// PNG from Quick Look, which covers pictures, videos, PDF, Office files and more. The bool is true
/// when it is only the file type icon, because nothing else was available or `icon_only` asked for it.
pub fn thumbnail(path: &Path, px: i32, icon_only: bool) -> Result<(Vec<u8>, bool)> {
    if !icon_only {
        let pdf = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        if !pdf && let Some(data) = small_picture(path, px) { return Ok((data, false)); }
        let (tx, rx) = mpsc::channel();
        let done = block2::RcBlock::new(move |found: *mut QLThumbnailRepresentation, error: *mut NSError| {
            if cfg!(any(test, feature = "testing")) && let Some(e) = unsafe { error.as_ref() } { eprintln!("Quick Look: {e:?} {:?}", e.userInfo()); }
            let image = unsafe { found.as_ref() }.map(|f| unsafe { f.CGImage() });
            let _ = tx.send(image.and_then(|i| png(&i).ok()));
        });
        let size = CGSize::new(px as f64, px as f64);
        let generator = unsafe { QLThumbnailGenerator::sharedGenerator() };
        let request = unsafe {
            QLThumbnailGenerationRequest::initWithFileAtURL_size_scale_representationTypes(QLThumbnailGenerationRequest::alloc(), &url(path), size, 1.0, QLThumbnailGenerationRequestRepresentationTypes::Thumbnail)
        };
        unsafe { generator.generateBestRepresentationForRequest_completionHandler(&request, &done) };
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(Some(data)) => return Ok((data, false)),
            Ok(None) => {}
            Err(_) => unsafe { generator.cancelRequest(&request) },
        }
    }
    let px = px.clamp(32, 256) as f64;
    Ok((picture_png(&NSWorkspace::sharedWorkspace().iconForFile(&text(path)), px, px)?, true))
}

fn pdf(path: &Path) -> Result<Retained<PDFDocument>> {
    let pdf = unsafe { PDFDocument::initWithURL(PDFDocument::alloc(), &url(path)) }.ok_or("No preview for this file.")?;
    if unsafe { pdf.isLocked() } { return Err("No preview for this file.".into()); }
    Ok(pdf)
}
pub fn pdf_count(path: PathBuf) -> Result<u32> { autoreleasepool(|_| Ok(unsafe { pdf(&path)?.pageCount() } as u32)) }
/// One page as PNG. The first page is number 0.
pub fn pdf_page(path: PathBuf, number: u32) -> Result<Vec<u8>> {
    autoreleasepool(|_| {
        let pdf = pdf(&path)?;
        if number as usize >= unsafe { pdf.pageCount() } { return Err("No preview for this file.".into()); }
        let page = unsafe { pdf.pageAtIndex(number as usize) }.ok_or("No preview for this file.")?;
        let image = unsafe { page.thumbnailOfSize_forBox(NSSize::new(1400.0, 1400.0), PDFDisplayBox::CropBox) };
        let size = image.size();
        picture_png(&image, size.width, size.height)
    })
}
/// The tar that comes with macOS also reads zip, 7z, rar and iso.
pub fn archive_list(path: &Path) -> Option<Vec<u8>> {
    output_of(Command::new("/usr/bin/tar").args(["-tvf", "-"]).stdin(std::fs::File::open(path).ok()?), TEXT_LIMIT)
}
/// Old Word and RTF files, read by the converter that comes with macOS.
pub fn office_text(path: &Path) -> Option<Vec<u8>> {
    if !matches!(path.extension()?.to_str()?.to_lowercase().as_str(), "doc" | "dot" | "rtf") { return None; }
    output_of(Command::new("/usr/bin/textutil").args(["-convert", "txt", "-encoding", "UTF-8", "-stdout"]).arg(path), TEXT_LIMIT)
}

// ---- The window ----
pub const NO_WEBVIEW: &str = "The web view could not start.";
pub fn event_loop() -> EventLoop<String> { EventLoopBuilder::<String>::with_user_event().build() }
/// Mac buttons at the top left, over the page's own title bar.
pub fn dress(builder: WindowBuilder) -> WindowBuilder {
    builder.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true)
}
pub fn owner(_: &Window) -> isize { 0 }
pub fn put_page(page: WebViewBuilder, window: &Window) -> wry::Result<WebView> {
    if let Some(mtm) = MainThreadMarker::new() { menu(mtm); }
    // In the middle of the page's own title bar.
    page.with_traffic_light_inset(LogicalPosition::new(20.0, 24.0)).build(window)
}
/// Without a menu, Cmd+Q, Cmd+C and the like do nothing. Undo is left out, because the page handles Cmd+Z itself.
fn menu(mtm: MainThreadMarker) {
    let bar = NSMenu::new(mtm);
    let add = |title: &NSString, items: &[(&NSString, objc2::runtime::Sel, &NSString)]| {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), title);
        for (name, action, key) in items { unsafe { menu.addItemWithTitle_action_keyEquivalent(name, Some(*action), key); } }
        let holder = NSMenuItem::new(mtm);
        holder.setSubmenu(Some(&menu));
        bar.addItem(&holder);
    };
    add(ns_string!("Tinderust"), &[(ns_string!("Hide Tinderust"), sel!(hide:), ns_string!("h")), (ns_string!("Quit Tinderust"), sel!(terminate:), ns_string!("q"))]);
    add(ns_string!("Edit"), &[(ns_string!("Cut"), sel!(cut:), ns_string!("x")), (ns_string!("Copy"), sel!(copy:), ns_string!("c")), (ns_string!("Paste"), sel!(paste:), ns_string!("v")), (ns_string!("Select All"), sel!(selectAll:), ns_string!("a"))]);
    add(ns_string!("Window"), &[(ns_string!("Minimize"), sel!(performMiniaturize:), ns_string!("m")), (ns_string!("Close"), sel!(performClose:), ns_string!("w"))]);
    NSApplication::sharedApplication(mtm).setMainMenu(Some(&bar));
}
pub fn round_corners(_: &Window) {}
pub fn color_edge(_: &Window, _: (u8, u8, u8)) {}
pub fn appear(_: &Window) {}

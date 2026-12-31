//! Sessions and requests. The page only ever refers to files by id, never by path.
use crate::{demo, guard, install, shell, update};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;
use windows::Win32::UI::Shell::*;

#[derive(Clone, PartialEq)]
enum State { Here, Busy, Gone(Option<PathBuf>) }
#[derive(Clone)]
struct Item { path: PathBuf, size: u64, mtime: u64, state: State }
/// sure: the user read the warning about this folder and opened it anyway.
struct Session { folder: PathBuf, sure: bool, files: HashMap<u64, Item> }

pub struct App {
    ctx: guard::Context,
    places: Vec<(&'static str, PathBuf)>,
    sessions: Mutex<HashMap<u64, Session>>,
    next_id: AtomicU64,
    pub owner: isize,
    data_dir: PathBuf,
    pub updater: update::Updater,
}

const STALE: &str = "This list is out of date. Open the folder again.";
// Hidden, system, offline, recall on open, recall on data access: private files and online-only cloud files.
const SKIP: u32 = 0x2 | 0x4 | 0x1000 | 0x40000 | 0x400000;

fn mtime(m: &std::fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)
}
fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
/// Kind of preview, plus the type to serve when the page can show the file directly.
fn kind(p: &Path) -> (&'static str, Option<&'static str>) {
    match ext(p).as_str() {
        "png" => ("image", Some("image/png")),
        "jpg" | "jpeg" | "jfif" => ("image", Some("image/jpeg")),
        "gif" => ("image", Some("image/gif")),
        "webp" => ("image", Some("image/webp")),
        "avif" => ("image", Some("image/avif")),
        "bmp" => ("image", Some("image/bmp")),
        "ico" => ("image", Some("image/x-icon")),
        "svg" => ("image", Some("image/svg+xml")),
        "heic" | "heif" | "tif" | "tiff" | "jxl" | "psd" | "dng" | "cr2" | "cr3" | "nef" | "arw" | "orf" | "rw2" | "raf" => ("image", None),
        "mp4" | "m4v" | "mov" => ("video", Some("video/mp4")),
        "webm" | "mkv" => ("video", Some("video/webm")),
        "ogv" => ("video", Some("video/ogg")),
        "avi" | "wmv" | "flv" | "mpg" | "mpeg" | "3gp" | "mts" | "m2ts" => ("video", None),
        "mp3" => ("audio", Some("audio/mpeg")),
        "wav" => ("audio", Some("audio/wav")),
        "ogg" | "oga" | "opus" => ("audio", Some("audio/ogg")),
        "m4a" => ("audio", Some("audio/mp4")),
        "aac" => ("audio", Some("audio/aac")),
        "flac" => ("audio", Some("audio/flac")),
        "weba" => ("audio", Some("audio/webm")),
        "pdf" => ("pdf", None),
        // These are zip files inside. The page unpacks the parts it needs and draws them itself.
        "docx" | "docm" | "dotx" => ("word", Some("application/octet-stream")),
        "pptx" | "pptm" | "ppsx" | "potx" => ("slides", Some("application/octet-stream")),
        "xlsx" | "xlsm" | "xltx" => ("sheet", Some("application/octet-stream")),
        "odt" | "ods" | "odp" => ("odf", Some("application/octet-stream")),
        "epub" => ("book", Some("application/octet-stream")),
        "zip" | "jar" | "cbz" | "apk" | "xpi" | "vsix" | "msix" | "appx" | "whl" => ("zip", Some("application/octet-stream")),
        "ttf" | "otf" | "woff" | "woff2" => ("font", Some("application/octet-stream")),
        "doc" | "dot" | "xls" | "xlt" | "ppt" | "pps" | "rtf" => ("old office", None),
        "rar" | "7z" | "tar" | "iso" | "cab" => ("archive", None),
        "txt" | "md" | "csv" | "tsv" | "log" | "json" | "xml" | "yml" | "yaml" | "ini" | "html" | "htm" | "css" | "js" | "ts" | "py"
        | "java" | "c" | "cpp" | "h" | "cs" | "rs" | "go" | "sh" | "ps1" | "bat" | "cmd" | "sql" | "srt" | "vtt" | "toml" => ("text", Some("text/plain")),
        _ => ("other", None),
    }
}

/// True for the start of a UTF-8 or UTF-16 text file. Its last character may be cut in half.
fn looks_like_text(start: &[u8]) -> bool {
    if start.starts_with(&[0xff, 0xfe]) { return true; }
    let valid = match std::str::from_utf8(start) { Ok(t) => t, Err(e) if e.error_len().is_none() => std::str::from_utf8(&start[..e.valid_up_to()]).unwrap(), Err(_) => return false };
    !valid.is_empty() && !valid.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t' | '\x0c' | '\x1b'))
}

/// Regular, visible, local files directly in the folder, and how many entries were left out.
fn list(folder: &Path) -> std::io::Result<(Vec<Item>, usize)> {
    let (mut files, mut skipped) = (Vec::new(), 0);
    for e in std::fs::read_dir(folder)?.flatten() {
        let Ok(m) = e.metadata() else { skipped += 1; continue };
        if m.is_dir() { continue; }
        if !m.is_file() || m.file_attributes() & SKIP != 0 || e.file_name().to_string_lossy().starts_with('.') {
            skipped += 1;
            continue;
        }
        files.push(Item { path: e.path(), size: m.len(), mtime: mtime(&m), state: State::Here });
    }
    Ok((files, skipped))
}

pub enum Body { Json(Value), Raw { status: u16, mime: &'static str, data: Vec<u8>, range: Option<String> } }
type Reply = Result<Body, String>;

impl App {
    pub fn new(data_dir: &Path) -> App {
        let demo_dir = data_dir.join("demo files");
        demo::fill(&demo_dir);
        let real = |p: PathBuf| guard::real_path(&p).unwrap_or(p);
        let places: Vec<_> = [
            ("Downloads", &FOLDERID_Downloads), ("Pictures", &FOLDERID_Pictures), ("Videos", &FOLDERID_Videos),
            ("Music", &FOLDERID_Music), ("Desktop", &FOLDERID_Desktop), ("Documents", &FOLDERID_Documents),
        ].into_iter().filter_map(|(n, id)| Some((n, real(shell::known_folder(id)?)))).collect();
        let home = real(shell::known_folder(&FOLDERID_Profile).expect("no user folder"));
        let mut trees: Vec<PathBuf> = [
            &FOLDERID_Windows, &FOLDERID_ProgramFiles, &FOLDERID_ProgramFilesX86, &FOLDERID_ProgramData,
        ].into_iter().filter_map(shell::known_folder).map(real).collect();
        let mut careful: Vec<PathBuf> = [&FOLDERID_LocalAppData, &FOLDERID_RoamingAppData].into_iter().filter_map(shell::known_folder).map(real).collect();
        // Windows keeps its own data in here, such as saved passwords and keys.
        trees.extend(careful.iter().map(|d| real(d.join("Microsoft"))));
        trees.push(real(data_dir.to_path_buf()));
        careful.push(home.join("AppData"));
        App {
            ctx: guard::Context {
                users_root: home.parent().map(Path::to_path_buf).unwrap_or_else(|| home.clone()),
                home,
                protected_trees: trees,
                careful_trees: careful,
                known: places.iter().map(|p| p.1.clone()).collect(),
                app_dir: std::env::current_exe().ok().and_then(|e| Some(real(e.parent()?.into()))),
                demo_dir: real(demo_dir),
                is_fixed_drive: shell::is_fixed_drive,
            },
            places,
            sessions: Mutex::default(),
            next_id: AtomicU64::new(1),
            owner: 0,
            data_dir: data_dir.to_path_buf(),
            updater: Default::default(),
        }
    }
    fn id(&self) -> u64 { self.next_id.fetch_add(1, Ordering::Relaxed) }

    /// Opens a folder. When it needs a warning and the user has not agreed yet, only the warning comes back.
    fn open(&self, input: &str, sure: bool) -> Reply {
        let (folder, warning) = guard::check(input, &self.ctx)?;
        let name = folder.file_name().map(|n| n.to_string_lossy().into_owned());
        if let Some(warning) = warning.filter(|_| !sure) {
            return Ok(Body::Json(json!({ "warning": warning, "name": name, "path": folder })));
        }
        let (found, skipped) = list(&folder).map_err(|_| "That folder cannot be opened.")?;
        let files: HashMap<u64, Item> = found.into_iter().map(|f| (self.id(), f)).collect();
        let shown: Vec<Value> = files.iter().map(|(id, f)| {
            let (kind, mime) = kind(&f.path);
            json!({ "id": id, "name": f.path.file_name().unwrap().to_string_lossy(), "size": f.size,
                "mtime": f.mtime / 1_000_000, "kind": kind, "direct": mime.is_some() })
        }).collect();
        let sid = self.id();
        let reply = json!({ "sid": sid, "name": name, "path": folder, "files": shown, "skipped": skipped });
        self.sessions.lock().unwrap().insert(sid, Session { folder, sure, files });
        Ok(Body::Json(reply))
    }
    fn find(&self, sid: u64, id: u64) -> Result<(PathBuf, Item), String> {
        let s = self.sessions.lock().unwrap();
        let session = s.get(&sid).ok_or(STALE)?;
        Ok((session.folder.clone(), session.files.get(&id).ok_or(STALE)?.clone()))
    }
    fn set(&self, sid: u64, id: u64, state: State) {
        if let Some(f) = self.sessions.lock().unwrap().get_mut(&sid).and_then(|s| s.files.get_mut(&id)) { f.state = state; }
    }
    /// Checks and marks in one step, so the same file is never handled twice at once.
    fn claim(&self, sid: u64, id: u64, ready: fn(&State) -> bool, otherwise: &str) -> Result<(PathBuf, bool, Item), String> {
        let mut s = self.sessions.lock().unwrap();
        let session = s.get_mut(&sid).ok_or(STALE)?;
        let (folder, sure) = (session.folder.clone(), session.sure);
        let file = session.files.get_mut(&id).ok_or(STALE)?;
        if !ready(&file.state) { return Err(otherwise.into()); }
        let before = file.clone();
        file.state = State::Busy;
        Ok((folder, sure, before))
    }
    fn recheck(&self, folder: &Path, sure: bool) -> Result<(), String> {
        let (now, warning) = guard::check(&folder.to_string_lossy(), &self.ctx)?;
        if let Some(warning) = warning.filter(|_| !sure) { return Err(warning); }
        if guard::same(&now, folder) { Ok(()) } else { Err("The folder has moved. Open it again.".into()) }
    }
    fn delete(&self, sid: u64, id: u64) -> Reply {
        let (folder, sure, file) = self.claim(sid, id, |s| *s == State::Here, "That file is already being handled.")?;
        let run = || {
            self.recheck(&folder, sure)?;
            let m = std::fs::symlink_metadata(&file.path).map_err(|_| "It is no longer in the folder.")?;
            if !m.is_file() || !guard::real_path(&file.path).is_some_and(|p| guard::same(&p, &file.path)) {
                return Err("It is no longer a regular file.".to_string());
            }
            if m.len() != file.size || mtime(&m) != file.mtime { return Err("It changed since you opened the folder.".into()); }
            shell::recycle(&file.path)
        };
        match run() {
            Ok(bin) => {
                let can_undo = bin.is_some();
                self.set(sid, id, State::Gone(bin));
                Ok(Body::Json(json!({ "canUndo": can_undo })))
            }
            Err(e) => { self.set(sid, id, State::Here); Err(e) }
        }
    }
    fn undo(&self, sid: u64, id: u64) -> Reply {
        let (folder, sure, file) = self.claim(sid, id, |s| matches!(s, State::Gone(Some(_))), "It cannot be put back from here. Check the Recycle Bin.")?;
        let State::Gone(Some(bin)) = &file.state else { unreachable!() };
        match self.recheck(&folder, sure).and_then(|_| shell::restore(bin, &file.path)) {
            Ok(()) => { self.set(sid, id, State::Here); Ok(Body::Json(json!({}))) }
            Err(e) => { self.set(sid, id, file.state.clone()); Err(e) }
        }
    }

    pub fn call(&self, name: &str, body: &Value) -> Reply {
        let num = |k: &str| body[k].as_u64().unwrap_or(0);
        match name {
            "places" => Ok(Body::Json(self.places.iter().map(|(label, path)| {
                let files = list(path).map(|l| l.0).unwrap_or_default();
                json!({ "label": label, "path": path, "count": files.len(), "size": files.iter().map(|f| f.size).sum::<u64>() })
            }).collect())),
            "pick" => Ok(Body::Json(json!({ "path": shell::pick_folder(self.owner).map_err(|e| format!("The folder window did not open. {}", e.message()))? }))),
            "about" => Ok(Body::Json(json!({ "version": update::version(), "installed": install::is_installed() }))),
            "update_check" => self.updater.check().map(Body::Json),
            "update_download" => self.updater.download().map(|_| Body::Json(json!({}))),
            "update_progress" => Ok(Body::Json(json!({ "done": self.updater.progress() }))),
            // Where the user was before an update restarted the app. Read once.
            "resume_save" => { std::fs::write(self.resume(), body.to_string()).map_err(|e| e.to_string())?; Ok(Body::Json(json!({}))) }
            "resume" => {
                let saved: Option<Value> = std::fs::read(self.resume()).ok().and_then(|t| serde_json::from_slice(&t).ok());
                let _ = std::fs::remove_file(self.resume());
                Ok(Body::Json(json!({ "saved": saved })))
            }
            "install" => install::install(body["desktop"] == true).map(|_| Body::Json(json!({}))),
            "remove" => install::remove((body["settings"] == true).then_some(self.data_dir.as_path())).map(|_| Body::Json(json!({}))),
            "pages" => Ok(Body::Json(json!({ "count": shell::pdf_count(self.regular(num("sid"), num("id"))?).map_err(|e| e.message())? }))),
            "open" => self.open(body["path"].as_str().unwrap_or(""), body["sure"] == true),
            "demo" => { demo::fill(&self.ctx.demo_dir); self.open(&self.ctx.demo_dir.to_string_lossy(), false) }
            "delete" => self.delete(num("sid"), num("id")),
            "undo" => self.undo(num("sid"), num("id")),
            "reveal" => { shell::reveal(&self.find(num("sid"), num("id"))?.1.path); Ok(Body::Json(json!({}))) }
            _ => Err("Not found".into()),
        }
    }
    fn resume(&self) -> PathBuf { self.data_dir.join("resume.json") }
    fn regular(&self, sid: u64, id: u64) -> Result<PathBuf, String> {
        let path = self.find(sid, id)?.1.path;
        let ok = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file());
        if ok { Ok(path) } else { Err("It is no longer in the folder.".into()) }
    }
    pub fn thumb(&self, sid: u64, id: u64, px: i32, icon_only: bool) -> Reply {
        let (data, icon) = shell::thumbnail(&self.regular(sid, id)?, px.clamp(32, 1600), icon_only).map_err(|e| e.message())?;
        Ok(Body::Raw { status: if icon { 203 } else { 200 }, mime: "image/png", data, range: None })
    }
    pub fn page(&self, sid: u64, id: u64, number: u32) -> Reply {
        let data = shell::pdf_page(self.regular(sid, id)?, number).map_err(|e| e.message())?;
        Ok(Body::Raw { status: 200, mime: "image/png", data, range: None })
    }
    /// Text for files the page cannot read by itself: old Office files, archive listings, and
    /// anything else that turns out to be plain text.
    pub fn peek(&self, sid: u64, id: u64) -> Reply {
        let path = self.regular(sid, id)?;
        let plain = || std::fs::File::open(&path).ok().and_then(|f| {
            let mut start = Vec::new();
            f.take(64 << 10).read_to_end(&mut start).ok()?;
            looks_like_text(&start).then_some(start)
        });
        let data = match kind(&path).0 {
            // Many programs save web pages or plain tables with an old Office ending.
            "old office" => shell::office_text(&path).or_else(plain),
            "archive" => shell::archive_list(&path),
            _ => plain(),
        };
        Ok(Body::Raw { status: 200, mime: "text/plain", data: data.ok_or("No preview for this file.")?, range: None })
    }
    /// File contents. Media is served in slices, so a large video never sits in memory.
    pub fn raw(&self, sid: u64, id: u64, range: Option<&str>) -> Reply {
        const SLICE: u64 = 2 << 20;
        const WHOLE: u64 = 80 << 20;
        let path = self.regular(sid, id)?;
        let (kind, mime) = kind(&path);
        let mime = mime.ok_or("No direct preview.")?;
        let read = |start: u64, len: u64| -> std::io::Result<Vec<u8>> {
            let mut f = std::fs::File::open(&path)?;
            f.seek(SeekFrom::Start(start))?;
            let mut v = Vec::with_capacity(len as usize);
            f.take(len).read_to_end(&mut v)?;
            Ok(v)
        };
        let fail = |_| "It cannot be read.".to_string();
        let size = std::fs::metadata(&path).map_err(fail)?.len();
        if kind == "text" {
            return Ok(Body::Raw { status: 200, mime, data: read(0, 256 << 10).map_err(fail)?, range: None });
        }
        if let Some((from, to)) = range.and_then(|r| r.strip_prefix("bytes=")?.split_once('-')) {
            let start: u64 = from.parse().map_err(|_| "Bad range.")?;
            if start >= size { return Ok(Body::Raw { status: 416, mime, data: vec![], range: Some(format!("bytes */{size}")) }); }
            let end = to.parse().unwrap_or(u64::MAX).min(size - 1).min(start + SLICE - 1);
            let data = read(start, end - start + 1).map_err(fail)?;
            return Ok(Body::Raw { status: 206, mime, data, range: Some(format!("bytes {start}-{end}/{size}")) });
        }
        if size > WHOLE { return Err("Too large to load at once.".into()); }
        Ok(Body::Raw { status: 200, mime, data: read(0, size).map_err(fail)?, range: None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Pool;
    use std::sync::{Arc, mpsc};

    fn value(r: Reply) -> Value { match r { Ok(Body::Json(v)) => v, Ok(_) => panic!("not json"), Err(e) => panic!("{e}") } }
    fn with_app(tag: &str, f: impl FnOnce(Arc<App>) + Send + 'static) {
        let dir = std::env::temp_dir().join(format!("swipe-app-{}-{tag}", std::process::id()));
        let (tx, rx) = mpsc::channel();
        let d = dir.clone();
        Pool::new(1).run(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(Arc::new(App::new(&d)))));
            tx.send(r).unwrap();
        });
        let r = rx.recv().unwrap();
        let _ = std::fs::remove_dir_all(dir);
        if let Err(e) = r { std::panic::resume_unwind(e) }
    }
    fn pick(s: &Value, name: &str) -> Value {
        let f = s["files"].as_array().unwrap().iter().find(|f| f["name"] == name).unwrap();
        json!({ "sid": s["sid"], "id": f["id"] })
    }

    #[test]
    fn this_pcs_important_folders_are_blocked() {
        with_app("real", |app| {
            let env = |k: &str| std::env::var(k).unwrap();
            for p in ["C:\\".into(), "C:\\Users".into(), env("SystemRoot"), env("SystemRoot") + "\\System32", env("ProgramFiles"), env("ProgramData"),
                env("APPDATA") + "\\Microsoft", env("LOCALAPPDATA") + "\\Microsoft\\Windows"] {
                assert!(app.call("open", &json!({ "path": p, "sure": true })).is_err(), "{p} was allowed");
            }
            for p in [env("USERPROFILE"), env("APPDATA"), env("LOCALAPPDATA"), env("TEMP")] {
                let reply = value(app.call("open", &json!({ "path": p })));
                assert!(reply["warning"].is_string() && reply["files"].is_null() && reply["sid"].is_null(), "{p} opened without a warning");
            }
            for (label, path) in &app.places { assert!(matches!(guard::check(&path.to_string_lossy(), &app.ctx), Ok((_, None))), "{label} was not open"); }
        });
    }
    #[test]
    fn every_demo_file_can_be_deleted_once_and_put_back() {
        with_app("all", |app| {
            let s = value(app.call("demo", &json!({})));
            let files = s["files"].as_array().unwrap();
            assert_eq!(files.len(), 10);
            for f in files {
                let r = json!({ "sid": s["sid"], "id": f["id"] });
                let path = app.ctx.demo_dir.join(f["name"].as_str().unwrap());
                let before = std::fs::read(&path).unwrap();
                assert_eq!(value(app.call("delete", &r))["canUndo"], true);
                assert!(!path.exists());
                assert!(app.call("delete", &r).is_err());
                value(app.call("undo", &r));
                assert!(app.call("undo", &r).is_err());
                assert_eq!(std::fs::read(&path).unwrap(), before);
            }
        });
    }
    #[test]
    fn a_warned_folder_opens_and_deletes_only_after_a_yes() {
        with_app("warned", |app| {
            // The temporary folder is inside AppData, so it needs a warning.
            let dir = std::env::temp_dir().join(format!("swipe-warned-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("a.txt");
            std::fs::write(&path, "a").unwrap();
            assert!(value(app.call("open", &json!({ "path": dir })))["warning"].is_string());
            assert!(value(app.call("open", &json!({ "path": dir, "sure": "yes" })))["warning"].is_string());
            let s = value(app.call("open", &json!({ "path": dir, "sure": true })));
            let r = pick(&s, "a.txt");
            // Without the yes on record, the delete itself is refused too.
            app.sessions.lock().unwrap().get_mut(&s["sid"].as_u64().unwrap()).unwrap().sure = false;
            assert!(app.call("delete", &r).err().unwrap().contains("AppData"));
            assert!(path.exists());
            app.sessions.lock().unwrap().get_mut(&s["sid"].as_u64().unwrap()).unwrap().sure = true;
            value(app.call("delete", &r));
            assert!(!path.exists());
            value(app.call("undo", &r));
            assert!(path.exists());
            std::fs::remove_dir_all(dir).unwrap();
        });
    }
    #[test]
    fn a_changed_file_is_not_deleted_and_unknown_ids_are_refused() {
        with_app("changed", |app| {
            let s = value(app.call("demo", &json!({})));
            let path = app.ctx.demo_dir.join("export (4).csv");
            std::fs::write(&path, "different").unwrap();
            assert!(app.call("delete", &pick(&s, "export (4).csv")).err().unwrap().contains("changed"));
            assert!(path.exists());
            assert!(app.call("delete", &json!({ "sid": s["sid"], "id": 999999 })).is_err());
            assert!(app.call("delete", &json!({ "sid": "x", "id": "../x" })).is_err());
        });
    }
    #[test]
    fn text_is_told_apart_from_other_data() {
        for yes in ["plain".as_bytes(), "şu \u{1F600}\r\n".as_bytes(), &"aş".as_bytes()[..2], &[0xff, 0xfe, b'a', 0]] { assert!(looks_like_text(yes), "{yes:?}"); }
        for no in [&b""[..], b"MZ\x90\x00", b"a\x00b", b"\xff\xd8\xff", b"abc\x01"] { assert!(!looks_like_text(no), "{no:?}"); }
    }
    #[test]
    fn slices_join_up_to_the_whole_file() {
        with_app("range", |app| {
            let s = value(app.call("demo", &json!({})));
            let r = pick(&s, "lake ride.mp4");
            let (sid, id) = (r["sid"].as_u64().unwrap(), r["id"].as_u64().unwrap());
            let get = |range: Option<&str>| match app.raw(sid, id, range) { Ok(Body::Raw { status, data, .. }) => (status, data), _ => panic!() };
            let (status, whole) = get(None);
            assert_eq!(status, 200);
            let (status, a) = get(Some("bytes=0-99"));
            assert_eq!((status, a.len()), (206, 100));
            assert_eq!([a, get(Some("bytes=100-")).1].concat(), whole);
            assert_eq!(get(Some("bytes=999999999-")).0, 416);
        });
    }
}

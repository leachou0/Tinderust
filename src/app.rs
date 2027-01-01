//! Sessions and requests. The page only ever refers to files by id, never by path.
use crate::{memory::Memory, twins::Finder};
#[cfg(windows)]
use crate::install;
use crate::{demo, guard, sys, update};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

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
    memory: Memory,
    twins: Finder,
}

const STALE: &str = "This list is out of date. Open the folder again.";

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

fn name_of(p: &Path) -> String { p.file_name().unwrap_or_default().to_string_lossy().into_owned() }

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
        if !m.is_file() || sys::is_private(&m) || e.file_name().to_string_lossy().starts_with('.') {
            skipped += 1;
            continue;
        }
        files.push(Item { path: e.path(), size: m.len(), mtime: mtime(&m), state: State::Here });
    }
    Ok((files, skipped))
}

#[cfg(windows)]
use install::is_installed as installed;
#[cfg(not(windows))]
fn installed() -> bool { true }

pub enum Body { Json(Value), Raw { status: u16, mime: &'static str, data: Vec<u8>, range: Option<String> } }
type Reply = Result<Body, String>;

impl App {
    pub fn new(data_dir: &Path) -> App {
        let demo_dir = data_dir.join("demo files");
        demo::fill(&demo_dir);
        let real = |p: PathBuf| guard::real_path(&p).unwrap_or(p);
        let sys::Layout { home, places, protected, careful } = sys::layout(data_dir, real);
        App {
            ctx: guard::Context {
                users_root: home.parent().map(Path::to_path_buf).unwrap_or_else(|| home.clone()),
                home,
                protected_trees: protected,
                careful_trees: careful,
                known: places.iter().map(|p| p.1.clone()).collect(),
                app_dir: sys::program().or_else(|| std::env::current_exe().ok()).and_then(|e| Some(real(e.parent()?.into()))),
                demo_dir: real(demo_dir),
                #[cfg(windows)]
                is_fixed_drive: sys::is_fixed_drive,
            },
            places,
            sessions: Mutex::default(),
            next_id: AtomicU64::new(1),
            owner: 0,
            data_dir: data_dir.to_path_buf(),
            updater: Default::default(),
            memory: Memory::new(data_dir),
            twins: Finder::default(),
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
        let kept = self.memory.kept(&folder);
        let files: HashMap<u64, Item> = found.into_iter().map(|f| (self.id(), f)).collect();
        let shown: Vec<Value> = files.iter().map(|(id, f)| {
            let (kind, mime) = kind(&f.path);
            let name = name_of(&f.path);
            json!({ "id": id, "name": name, "size": f.size, "mtime": f.mtime / 1_000_000, "kind": kind, "direct": mime.is_some(),
                "kept": kept(&name, f.size, f.mtime) })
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
    /// Demo files are for practice, so nothing about them is remembered.
    fn remembers(&self, folder: &Path) -> bool { !guard::same(folder, &self.ctx.demo_dir) }
    /// True while the file is in its folder, exactly as it was when the list was made.
    fn intact(&self, sid: u64, id: u64) -> bool {
        self.find(sid, id).is_ok_and(|(_, f)| f.state == State::Here
            && std::fs::symlink_metadata(&f.path).is_ok_and(|m| m.is_file() && m.len() == f.size && mtime(&m) == f.mtime))
    }
    fn keep(&self, sid: u64, ids: &[u64]) -> Reply {
        let (folder, files) = {
            let s = self.sessions.lock().unwrap();
            let session = s.get(&sid).ok_or(STALE)?;
            (session.folder.clone(), ids.iter().filter_map(|id| session.files.get(id)).map(|f| (name_of(&f.path), f.size, f.mtime)).collect::<Vec<_>>())
        };
        if self.remembers(&folder) { self.memory.keep(&folder, &files)?; }
        Ok(Body::Json(json!({})))
    }
    fn find_twins(&self, sid: u64) -> Reply {
        let files = {
            let s = self.sessions.lock().unwrap();
            s.get(&sid).ok_or(STALE)?.files.iter().filter(|(_, f)| f.state == State::Here).map(|(id, f)| (*id, f.path.clone(), f.size)).collect()
        };
        Ok(Body::Json(json!({ "groups": self.twins.find(files) })))
    }
    /// `twin` is the identical copy that stays. Without it in place, this one is not deleted.
    /// `count` adds the file to the all-time total, unless that is turned off in Settings.
    fn delete(&self, sid: u64, id: u64, twin: Option<u64>, count: bool) -> Reply {
        if twin.is_some_and(|t| t == id || !self.intact(sid, t)) { return Err("The copy you chose to keep has changed or is gone.".into()); }
        let (folder, sure, file) = self.claim(sid, id, |s| *s == State::Here, "That file is already being handled.")?;
        let run = || {
            self.recheck(&folder, sure)?;
            let m = std::fs::symlink_metadata(&file.path).map_err(|_| "It is no longer in the folder.")?;
            if !m.is_file() || !guard::real_path(&file.path).is_some_and(|p| guard::same(&p, &file.path)) {
                return Err("It is no longer a regular file.".to_string());
            }
            if m.len() != file.size || mtime(&m) != file.mtime { return Err("It changed since you opened the folder.".into()); }
            sys::recycle(&file.path)
        };
        match run() {
            Ok(bin) => {
                let can_undo = bin.is_some();
                self.set(sid, id, State::Gone(bin));
                if self.remembers(&folder) {
                    let _ = self.memory.forget(&folder, &[name_of(&file.path)]);
                    if count { self.memory.count(file.size, false); }
                }
                Ok(Body::Json(json!({ "canUndo": can_undo, "total": self.memory.total() })))
            }
            Err(e) => { self.set(sid, id, State::Here); Err(e) }
        }
    }
    fn undo(&self, sid: u64, id: u64, counted: bool) -> Reply {
        let (folder, sure, file) = self.claim(sid, id, |s| matches!(s, State::Gone(Some(_))), "It cannot be put back from here. Check the Recycle Bin.")?;
        let State::Gone(Some(bin)) = &file.state else { unreachable!() };
        match self.recheck(&folder, sure).and_then(|_| sys::restore(bin, &file.path)) {
            Ok(()) => {
                self.set(sid, id, State::Here);
                if counted && self.remembers(&folder) { self.memory.count(file.size, true); }
                Ok(Body::Json(json!({ "total": self.memory.total() })))
            }
            Err(e) => { self.set(sid, id, file.state.clone()); Err(e) }
        }
    }

    /// Where the files deleted here now live in the Recycle Bin.
    fn in_bin(&self) -> Vec<PathBuf> {
        let s = self.sessions.lock().unwrap();
        s.values().flat_map(|s| s.files.values()).filter_map(|f| match &f.state { State::Gone(bin) => bin.clone(), _ => None }).collect()
    }
    /// Both numbers are null when the system does not let this app look into the bin.
    fn bin(&self) -> Reply {
        let size = sys::bin_size(&self.in_bin())?;
        Ok(Body::Json(json!({ "items": size.map(|s| s.0), "bytes": size.map(|s| s.1) })))
    }
    /// Empties the Recycle Bin and says which files deleted here can no longer be put back.
    fn empty_bin(&self) -> Reply {
        let own = self.in_bin();
        let before = sys::bin_size(&own)?;
        // Windows reports an error for a bin that is already empty.
        let result = if before.is_none_or(|b| b.0 > 0) { sys::empty_bin(&own) } else { Ok(()) };
        let left = sys::bin_size(&own)?;
        if left == before && left.is_none_or(|l| l.0 > 0) { result?; if left.is_some() { return Err("Windows did not empty the Recycle Bin.".into()); } }
        let empty = left.is_none_or(|l| l.0 == 0);
        let mut gone = Vec::new();
        for (sid, session) in self.sessions.lock().unwrap().iter_mut() {
            for (id, file) in session.files.iter_mut() {
                let State::Gone(bin) = &file.state else { continue };
                if bin.as_ref().map_or(empty, |b| !b.exists()) { file.state = State::Gone(None); gone.push([*sid, *id]); }
            }
        }
        let freed = before.zip(left).map(|(b, l)| b.1.saturating_sub(l.1));
        Ok(Body::Json(json!({ "items": left.map(|l| l.0), "bytes": left.map(|l| l.1), "freed": freed, "gone": gone })))
    }

    pub fn call(&self, name: &str, body: &Value) -> Reply {
        let num = |k: &str| body[k].as_u64().unwrap_or(0);
        match name {
            "places" => Ok(Body::Json(self.places.iter().map(|(label, path)| {
                // Counting is left out where it would make the system ask the user for permission.
                let look = body["seen"].as_array().is_none_or(|seen| seen.iter().any(|s| s.as_str().is_some_and(|s| guard::same(Path::new(s), path))));
                let Some((mut files, _)) = look.then(|| list(path).ok()).flatten() else { return json!({ "label": label, "path": path }) };
                if body["remember"] == true {
                    let kept = self.memory.kept(path);
                    files.retain(|f| !kept(&name_of(&f.path), f.size, f.mtime));
                }
                json!({ "label": label, "path": path, "count": files.len(), "size": files.iter().map(|f| f.size).sum::<u64>() })
            }).collect())),
            "pick" => Ok(Body::Json(json!({ "path": sys::pick_folder(self.owner).map_err(|e| format!("The folder window did not open. {}", e.message()))? }))),
            "about" => Ok(Body::Json(json!({ "version": update::version(), "installed": installed(), "total": self.memory.total() }))),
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
            #[cfg(windows)]
            "install" => install::install(body["desktop"] == true).map(|_| Body::Json(json!({}))),
            #[cfg(windows)]
            "remove" => install::remove((body["settings"] == true).then_some(self.data_dir.as_path())).map(|_| Body::Json(json!({}))),
            "pages" => Ok(Body::Json(json!({ "count": sys::pdf_count(self.regular(num("sid"), num("id"))?).map_err(|e| e.message())? }))),
            "open" => self.open(body["path"].as_str().unwrap_or(""), body["sure"] == true),
            "demo" => { demo::fill(&self.ctx.demo_dir); self.open(&self.ctx.demo_dir.to_string_lossy(), false) }
            "delete" => self.delete(num("sid"), num("id"), body["twin"].as_u64(), body["count"] != false),
            "keep" => self.keep(num("sid"), &body["ids"].as_array().map(|a| a.iter().filter_map(Value::as_u64).collect::<Vec<_>>()).unwrap_or_default()),
            "forget" => {
                let names: Vec<String> = body["names"].as_array().map(|a| a.iter().filter_map(|n| Some(n.as_str()?.to_string())).collect()).unwrap_or_default();
                self.memory.forget(Path::new(body["path"].as_str().unwrap_or("")), &names).map(|_| Body::Json(json!({})))
            }
            "twins" => self.find_twins(num("sid")),
            "twins_progress" => Ok(Body::Json(json!({ "done": self.twins.progress() }))),
            "twins_stop" => { self.twins.stop(); Ok(Body::Json(json!({}))) }
            "bin" => self.bin(),
            "bin_empty" => self.empty_bin(),
            "undo" => self.undo(num("sid"), num("id"), body["count"] != false),
            "reveal" => { sys::reveal(&self.find(num("sid"), num("id"))?.1.path); Ok(Body::Json(json!({}))) }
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
        let (data, icon) = sys::thumbnail(&self.regular(sid, id)?, px.clamp(32, 1600), icon_only).map_err(|e| e.message())?;
        Ok(Body::Raw { status: if icon { 203 } else { 200 }, mime: "image/png", data, range: None })
    }
    pub fn page(&self, sid: u64, id: u64, number: u32) -> Reply {
        let data = sys::pdf_page(self.regular(sid, id)?, number).map_err(|e| e.message())?;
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
            "old office" => sys::office_text(&path).or_else(plain),
            "archive" => sys::archive_list(&path),
            _ => plain(),
        };
        Ok(Body::Raw { status: 200, mime: "text/plain", data: data.ok_or("No preview for this file.")?, range: None })
    }
    /// A video or sound the web view plays, for the server in stream.rs.
    #[cfg(target_os = "linux")]
    pub fn media(&self, sid: u64, id: u64) -> Result<(PathBuf, &'static str), String> {
        let path = self.regular(sid, id)?;
        match kind(&path) { ("video" | "audio", Some(mime)) => Ok((path, mime)), _ => Err("No direct preview.".into()) }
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
    use crate::sys::Pool;
    use std::sync::{Arc, mpsc};

    fn value(r: Reply) -> Value { match r { Ok(Body::Json(v)) => v, Ok(_) => panic!("not json"), Err(e) => panic!("{e}") } }
    fn with_app(tag: &str, f: impl FnOnce(Arc<App>) + Send + 'static) {
        let dir = scratch(&format!("app-{tag}"));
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

    /// A folder that opens after a warning: inside AppData on Windows, one starting with a dot elsewhere.
    fn scratch(tag: &str) -> PathBuf {
        #[cfg(windows)]
        let base = std::env::temp_dir();
        #[cfg(unix)]
        let base = sys::home().unwrap();
        let dir = base.join(format!(".swipe-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(unix)]
    #[test]
    fn this_computers_important_folders_are_blocked() {
        with_app("real", |app| {
            let home = app.ctx.home.clone();
            let mut never: Vec<PathBuf> = ["/", "/etc", "/usr", "/usr/bin", "/bin", "/dev", "/var", "/tmp", "/opt"].map(PathBuf::from).into();
            never.extend(app.ctx.protected_trees.iter().filter(|t| t.is_dir()).cloned());
            never.push(app.ctx.users_root.clone());
            if cfg!(target_os = "macos") { never.extend(["/System", "/Library", "/Applications", "/Volumes", "/Users"].map(PathBuf::from)); }
            for p in never { assert!(app.call("open", &json!({ "path": p, "sure": true })).is_err(), "{p:?} was allowed"); }
            let mut ask = vec![home.clone()];
            if cfg!(target_os = "macos") { ask.extend([home.join("Library"), home.join("Library/Caches")]); }
            for p in ask {
                let reply = value(app.call("open", &json!({ "path": p })));
                assert!(reply["warning"].is_string() && reply["files"].is_null() && reply["sid"].is_null(), "{p:?} opened without a warning");
            }
            for (label, path) in &app.places { assert!(matches!(guard::check(&path.to_string_lossy(), &app.ctx), Ok((_, None))), "{label} was not open"); }
        });
    }
    #[cfg(windows)]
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
            let dir = scratch("warned");
            let path = dir.join("a.txt");
            std::fs::write(&path, "a").unwrap();
            assert!(value(app.call("open", &json!({ "path": dir })))["warning"].is_string());
            assert!(value(app.call("open", &json!({ "path": dir, "sure": "yes" })))["warning"].is_string());
            let s = value(app.call("open", &json!({ "path": dir, "sure": true })));
            let r = pick(&s, "a.txt");
            // Without the yes on record, the delete itself is refused too.
            app.sessions.lock().unwrap().get_mut(&s["sid"].as_u64().unwrap()).unwrap().sure = false;
            assert!(app.call("delete", &r).err().unwrap().contains(if cfg!(windows) { "AppData" } else { "dot" }));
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
    fn kept_files_are_marked_and_a_twin_needs_its_other_copy() {
        with_app("twin", |app| {
            let dir = scratch("twin");
            for (name, text) in [("a.txt", "same"), ("a (1).txt", "same"), ("b.txt", "other")] { std::fs::write(dir.join(name), text).unwrap(); }
            let open = || value(app.call("open", &json!({ "path": dir, "sure": true })));
            let kept = |s: &Value, name: &str| s["files"].as_array().unwrap().iter().find(|f| f["name"] == name).unwrap()["kept"] == true;
            let s = open();
            let (a, copy, b) = (pick(&s, "a.txt")["id"].clone(), pick(&s, "a (1).txt")["id"].clone(), pick(&s, "b.txt")["id"].clone());
            value(app.call("keep", &json!({ "sid": s["sid"], "ids": [a, b] })));
            let again = open();
            assert!(kept(&again, "a.txt") && kept(&again, "b.txt") && !kept(&again, "a (1).txt"));
            value(app.call("forget", &json!({ "path": s["path"], "names": ["b.txt"] })));
            assert!(!kept(&open(), "b.txt"));
            let groups = value(app.call("twins", &json!({ "sid": s["sid"] })))["groups"].clone();
            assert_eq!(groups.as_array().unwrap().len(), 1);
            // The copy to keep must be another file, and still there.
            assert!(app.call("delete", &json!({ "sid": s["sid"], "id": copy, "twin": copy })).is_err());
            std::fs::rename(dir.join("a.txt"), dir.join("moved.txt")).unwrap();
            assert!(app.call("delete", &json!({ "sid": s["sid"], "id": copy, "twin": a })).is_err());
            assert!(dir.join("a (1).txt").exists());
            std::fs::rename(dir.join("moved.txt"), dir.join("a.txt")).unwrap();
            let done = value(app.call("delete", &json!({ "sid": s["sid"], "id": copy, "twin": a })));
            assert_eq!(done["total"], json!({ "files": 1, "bytes": 4 }));
            assert!(app.call("delete", &json!({ "sid": s["sid"], "id": a, "twin": copy })).is_err(), "both copies must never go");
            assert_eq!(value(app.call("undo", &json!({ "sid": s["sid"], "id": copy })))["total"], json!({ "files": 0, "bytes": 0 }));
            std::fs::remove_dir_all(dir).unwrap();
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

//! Decides whether a folder may be cleaned: yes, only after a warning, or never. Takes a context so tests can use a made-up PC.
use std::path::{Path, PathBuf};

const PROJECT_MARKERS: [&str; 8] =
    [".git", ".hg", ".svn", "node_modules", "package.json", "pyproject.toml", "cargo.toml", "go.mod"];
#[cfg(windows)]
const ROOT_SYSTEM_NAMES: [&str; 7] =
    ["$recycle.bin", "system volume information", "recovery", "boot", "perflogs", "msocache", "$winreagent"];

/// Folders that a Mac shows as one file. Their insides belong to the app that made them.
#[cfg(unix)]
const PACKAGES: [&str; 22] = ["app", "appex", "aplibrary", "band", "bundle", "fcpbundle", "framework", "imovielibrary", "kext", "key", "logicx", "lrdata", "lrlibrary",
    "musiclibrary", "numbers", "pages", "photolibrary", "photoslibrary", "plugin", "rtfd", "sparsebundle", "tvlibrary"];

pub struct Context {
    pub home: PathBuf,
    pub users_root: PathBuf,
    /// Never opened, and nothing inside them either.
    pub protected_trees: Vec<PathBuf>,
    /// App data. Opens after a warning.
    pub careful_trees: Vec<PathBuf>,
    /// Standard folders such as Downloads. A stray package.json does not lock these.
    pub known: Vec<PathBuf>,
    pub app_dir: Option<PathBuf>,
    pub demo_dir: PathBuf,
    #[cfg(windows)]
    pub is_fixed_drive: fn(char) -> bool,
}

const SLASH: char = std::path::MAIN_SEPARATOR;
/// Two paths with the same text here are the same folder. Only Linux tells capital letters apart.
fn norm(p: &Path) -> String {
    let text = p.to_string_lossy();
    let text = if cfg!(windows) { text.replace('/', "\\") } else { text.into_owned() };
    let text = if cfg!(target_os = "linux") { text } else { text.to_lowercase() };
    text.trim_end_matches(SLASH).to_string()
}
pub fn same(a: &Path, b: &Path) -> bool {
    norm(a) == norm(b)
}
/// Compares whole path segments, so C:\WindowsStuff is not "inside" C:\Windows.
fn inside(child: &Path, parent: &Path) -> bool {
    let (c, p) = (norm(child), norm(parent));
    c == p || c.strip_prefix(&p).is_some_and(|rest| rest.starts_with(SLASH))
}

/// Real path with links followed and short names expanded. None for network or device paths.
#[cfg(windows)]
pub fn real_path(p: &Path) -> Option<PathBuf> {
    let full = std::fs::canonicalize(p).ok()?;
    let text = full.to_str()?;
    let plain = text.strip_prefix(r"\\?\").unwrap_or(text);
    (plain.as_bytes().get(1) == Some(&b':')).then(|| PathBuf::from(plain))
}
/// Real path with links followed. None when its name is not proper text, because the page could not name it.
#[cfg(unix)]
pub fn real_path(p: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(p).ok().filter(|full| full.to_str().is_some())
}

/// The folder at the address, if it is one that may ever be opened. The bool is true for the demo folder,
/// the only exception to the rules: the exact folder this app created.
#[cfg(windows)]
fn allowed(input: &str, ctx: &Context) -> Result<(PathBuf, bool), String> {
    let no = |reason: &str| Err(reason.to_string());
    const NETWORK: &str = "Network folders are off limits. Files deleted there skip the Recycle Bin.";
    let raw = input.trim().trim_matches('"');
    if raw.is_empty() {
        return no("No folder was chosen.");
    }
    if raw.starts_with(['\\', '/']) {
        return no(NETWORK);
    }
    let b = raw.as_bytes();
    if b.len() < 3 || !b[0].is_ascii_alphabetic() || b[1] != b':' || !matches!(b[2], b'\\' | b'/') {
        return no("Use a full path, such as C:\\Users\\you\\Downloads.");
    }
    if std::fs::canonicalize(raw).is_err() {
        return no("That folder does not exist or cannot be opened.");
    }
    let Some(folder) = real_path(Path::new(raw)) else { return no(NETWORK) };
    if !folder.is_dir() {
        return no("That is a file. Choose the folder it is in.");
    }

    if same(&folder, &ctx.demo_dir) {
        return Ok((folder, true));
    }
    if folder.parent().is_none() {
        return no("That is a whole drive. Choose a folder inside it.");
    }
    let letter = folder.to_string_lossy().chars().next().unwrap_or('?');
    if !(ctx.is_fixed_drive)(letter) {
        return no("Only internal drives are allowed. Files deleted from other drives may skip the Recycle Bin.");
    }
    let text = norm(&folder);
    let segments: Vec<&str> = text.split('\\').skip(1).collect();
    if ROOT_SYSTEM_NAMES.contains(&segments[0]) {
        return no("Windows needs that folder.");
    }
    if let Some(tree) = ctx.protected_trees.iter().find(|t| inside(&folder, t)) {
        return Err(format!("Windows or your apps need {}. Nothing in it can be deleted here.", tree.display()));
    }
    if same(&folder, &ctx.users_root) {
        return no("That holds every user account on this PC.");
    }
    if inside(&folder, &ctx.users_root) && !inside(&folder, &ctx.home) {
        return no("That belongs to another user account.");
    }
    Ok((folder, false))
}
/// On a Mac and on Linux only the user's own folder is open, and only the part of it on the same drive.
/// Everything else belongs to the system, to other users, or to drives with another Trash.
#[cfg(unix)]
fn allowed(input: &str, ctx: &Context) -> Result<(PathBuf, bool), String> {
    use std::os::unix::fs::MetadataExt;
    let no = |reason: &str| Err(reason.to_string());
    if input.is_empty() {
        return no("No folder was chosen.");
    }
    if !input.starts_with('/') {
        return no("Use a full path, such as /home/you/Downloads.");
    }
    let Some(folder) = real_path(Path::new(input)) else { return no("That folder does not exist or cannot be opened.") };
    if !folder.is_dir() {
        return no("That is a file. Choose the folder it is in.");
    }
    if same(&folder, &ctx.demo_dir) {
        return Ok((folder, true));
    }
    if folder.parent().is_none() {
        return no("That is a whole drive. Choose a folder inside it.");
    }
    if let Some(tree) = ctx.protected_trees.iter().find(|t| inside(&folder, t)) {
        return Err(format!("Windows or your apps need {}. Nothing in it can be deleted here.", tree.display()));
    }
    if same(&folder, &ctx.users_root) {
        return no("That holds every user account on this PC.");
    }
    if !inside(&folder, &ctx.home) {
        return no(if inside(&folder, &ctx.users_root) { "That belongs to another user account." } else { "Only folders inside your own user folder can be opened." });
    }
    let drive = |p: &Path| std::fs::metadata(p).ok().map(|m| m.dev());
    if drive(&folder).is_none() || drive(&folder) != drive(&ctx.home) {
        return no("Only folders on the same drive as your user folder can be opened. Files deleted from other drives may skip the Recycle Bin.");
    }
    let package = |d: &&Path| !same(d, &ctx.home) && inside(d, &ctx.home) && d.extension().is_some_and(|e| PACKAGES.contains(&e.to_string_lossy().to_lowercase().as_str()));
    if cfg!(target_os = "macos") && folder.ancestors().any(|d| package(&d)) {
        return no("That is the inside of an app or a library. Deleting single files there can break it.");
    }
    Ok((folder, false))
}

/// The real folder, and a warning when the user should confirm first. An error means never.
/// Every "never" rule runs before the first warning can be returned.
pub fn check(input: &str, ctx: &Context) -> Result<(PathBuf, Option<String>), String> {
    let no = |reason: &str| Err(reason.to_string());
    let (folder, demo) = allowed(input, ctx)?;
    if demo {
        return Ok((folder, None));
    }
    let standard = |d: &Path| ctx.known.iter().any(|k| same(d, k));
    // The program may be run from Downloads itself, so standard folders stay open.
    if ctx.app_dir.as_ref().is_some_and(|a| same(&folder, a)) && !standard(&folder) {
        return no("That is this app's own folder.");
    }

    // From here on the folder may be opened, but some folders need a warning first.
    let warn = |reason: &str| Ok((folder.clone(), Some(reason.to_string())));
    if ctx.careful_trees.iter().any(|t| inside(&folder, t)) {
        return warn("This folder is part of AppData, where apps keep their settings and data. Deleting files here can reset or break an app.");
    }
    if same(&folder, &ctx.home) {
        return warn("This is your whole user folder. Some programs keep their settings directly in it.");
    }
    let text = norm(&folder);
    if text.split(SLASH).skip(1).any(|s| s.starts_with('.')) {
        return warn("Folders starting with a dot hold settings and keys. Deleting files here can break a program or lock you out of an account.");
    }
    for dir in folder.ancestors() {
        if dir.parent().is_none() || same(dir, &ctx.home) || standard(dir) {
            break;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return no("That folder cannot be opened.") };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if PROJECT_MARKERS.contains(&name.as_str()) || name.ends_with(".sln") {
                return warn(&format!("{} looks like a code project. Deleting single files can break it.", dir.display()));
            }
        }
    }
    Ok((folder, None))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;

    struct Pc(PathBuf, Context);
    impl Pc {
        fn new(tag: &str) -> Pc {
            let root = std::env::temp_dir().join(format!("swipe-guard-{}-{tag}", std::process::id()));
            for d in ["Windows/System32", "WindowsStuff", "Users/me/Downloads/sub", "Users/me/AppData/Local/x", "Users/me/AppData/Local/Microsoft/.keys", "Users/me/.ssh",
                "Users/me/code/app/src/img", "Users/me/code/app/.git", "Users/other/Pictures", "Users/me2/Pictures", "app", "demo/inner", "Photos"] {
                fs::create_dir_all(root.join(d)).unwrap();
            }
            let root = real_path(&root).unwrap();
            fs::write(root.join("Users/me/Downloads/package.json"), "{}").unwrap();
            fs::write(root.join("Users/me/package.json"), "{}").unwrap();
            let link = root.join(r"Users\me\Downloads\sneaky");
            let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(root.join("Windows")).output().unwrap();
            assert!(made.status.success());
            let ctx = Context {
                home: root.join(r"Users\me"), users_root: root.join("Users"),
                protected_trees: vec![root.join("Windows"), root.join(r"Users\me\AppData\Local\Microsoft")],
                careful_trees: vec![root.join(r"Users\me\AppData")],
                known: vec![root.join(r"Users\me\Downloads")], app_dir: Some(root.join("app")),
                demo_dir: root.join("demo"), is_fixed_drive: |_| true,
            };
            Pc(root, ctx)
        }
        fn try_(&self, p: &str) -> Result<(PathBuf, Option<String>), String> {
            check(&format!("{}\\{p}", self.0.display()), &self.1)
        }
        fn no(&self, p: &str, why: &str) {
            let e = self.try_(p).expect_err(p);
            assert!(e.contains(why), "{p}: {e}");
        }
        fn warns(&self, p: &str, why: &str) {
            let warning = self.try_(p).expect(p).1.expect(p);
            assert!(warning.contains(why), "{p}: {warning}");
        }
    }
    impl Drop for Pc {
        fn drop(&mut self) {
            let _ = fs::remove_dir(self.0.join(r"Users\me\Downloads\sneaky"));
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn allows_ordinary_folders() {
        let pc = Pc::new("ok");
        for p in [r"Users\me\Downloads", r"Users\me\Downloads\sub", "Photos", "WindowsStuff", "demo"] {
            assert!(matches!(pc.try_(p), Ok((_, None))), "{p}: {:?}", pc.try_(p));
        }
    }
    #[test]
    fn blocks_protected_trees_however_they_are_written() {
        let pc = Pc::new("trees");
        for p in ["Windows", "WINDOWS", "Windows\\", "windows/system32", r"Photos\..\Windows", r"Users\me\AppData\Local\Microsoft", r"Users\me\AppData\Local\Microsoft\.keys", r"Users\me\Downloads\sneaky"] {
            pc.no(p, "need");
        }
    }
    #[test]
    fn blocks_accounts_and_own_folder() {
        let pc = Pc::new("rest");
        pc.no("Users", "every user");
        pc.no(r"Users\other\Pictures", "another user");
        pc.no(r"Users\me2\Pictures", "another user");
        pc.no("app", "own folder");
        pc.no("nope", "does not exist");
        pc.no(r"Users\me\package.json", "is a file");
    }
    #[test]
    fn warns_about_app_data_dot_folders_projects_and_the_user_folder() {
        let pc = Pc::new("warn");
        pc.warns(r"Users\me", "whole user folder");
        pc.warns(r"Users\me\AppData", "AppData");
        pc.warns(r"users\ME\appdata\Local\x", "AppData");
        pc.warns(r"Users\me\.ssh", "dot");
        pc.warns(r"Users\me\code\app\src\img", "code project");
    }
    #[test]
    fn blocks_roots_network_other_drives_and_bad_input() {
        let mut pc = Pc::new("roots");
        for (p, why) in [("C:\\", "drive"), (r"\\server\share", "Network"), (r"\\?\C:\Windows", "Network"), ("Downloads", "full path"), ("C:", "full path"), ("", "No folder")] {
            let e = check(p, &pc.1).expect_err(p);
            assert!(e.contains(why), "{p}: {e}");
        }
        pc.1.is_fixed_drive = |_| false;
        pc.no("Photos", "internal drives");
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;

    struct Pc(PathBuf, Context);
    impl Pc {
        fn new(tag: &str) -> Pc {
            let root = std::env::temp_dir().join(format!("swipe-guard-{}-{tag}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for d in ["etc/ssl", "users/me/Downloads/sub", "users/me/Library/Keychains/x", "users/me/Library/Caches", "users/me/LibraryStuff", "users/me/.Trash/old", "users/me/.ssh",
                "users/me/Pictures/Photos.photoslibrary/originals", "users/me/code/app/src/img", "users/me/code/app/.git", "users/me/tool", "users/other/Pictures", "users/me2/Pictures",
                "users/me/Library/Tinderust/demo/inner", "opt/Photos"] {
                fs::create_dir_all(root.join(d)).unwrap();
            }
            let root = real_path(&root).unwrap();
            fs::write(root.join("users/me/Downloads/package.json"), "{}").unwrap();
            fs::write(root.join("users/me/package.json"), "{}").unwrap();
            for (name, to) in [("sneaky", "etc"), ("trash", "users/me/.Trash/old"), ("neighbor", "users/other/Pictures")] {
                std::os::unix::fs::symlink(root.join(to), root.join("users/me/Downloads").join(name)).unwrap();
            }
            let me = root.join("users/me");
            let ctx = Context {
                users_root: root.join("users"),
                protected_trees: vec![root.join("etc"), me.join("Library/Keychains"), me.join(".Trash"), me.join("Library/Tinderust")],
                careful_trees: vec![me.join("Library")],
                known: vec![me.join("Downloads")], app_dir: Some(me.join("tool")),
                demo_dir: me.join("Library/Tinderust/demo"), home: me,
            };
            Pc(root, ctx)
        }
        fn try_(&self, p: &str) -> Result<(PathBuf, Option<String>), String> { check(&format!("{}/{p}", self.0.display()), &self.1) }
        fn no(&self, p: &str, why: &str) {
            let e = self.try_(p).expect_err(p);
            assert!(e.contains(why), "{p}: {e}");
        }
        fn warns(&self, p: &str, why: &str) {
            let warning = self.try_(p).expect(p).1.expect(p);
            assert!(warning.contains(why), "{p}: {warning}");
        }
    }
    impl Drop for Pc {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn allows_ordinary_folders() {
        let pc = Pc::new("ok");
        for p in ["users/me/Downloads", "users/me/Downloads/", "users/me/Downloads/sub", "users/me/LibraryStuff", "users/me/Library/Tinderust/demo"] {
            assert!(matches!(pc.try_(p), Ok((_, None))), "{p}: {:?}", pc.try_(p));
        }
    }
    #[test]
    fn blocks_protected_trees_however_they_are_written() {
        let pc = Pc::new("trees");
        for p in ["etc", "etc/ssl", "users/me/../../etc", "users/me/Downloads/sneaky", "users/me/Downloads/sneaky/ssl", "users/me/Library/Keychains", "users/me/Library/Keychains/x",
            "users/me/.Trash", "users/me/Downloads/trash", "users/me/Library/Tinderust", "users/me/Library/Tinderust/demo/inner"] {
            pc.no(p, "need");
        }
    }
    #[test]
    fn capital_letters_follow_the_system() {
        let pc = Pc::new("case");
        // A Mac usually opens either spelling. Linux has no such folder.
        if cfg!(target_os = "macos") { assert!(pc.try_("users/me/library/keychains").is_err()); } else { pc.no("users/me/library/keychains", "does not exist"); }
        assert_eq!(same(Path::new("/a/B"), Path::new("/a/b")), cfg!(target_os = "macos"));
    }
    #[test]
    fn blocks_everything_outside_the_users_own_folder() {
        let pc = Pc::new("rest");
        pc.no("users", "every user");
        pc.no("users/other/Pictures", "another user");
        pc.no("users/me2/Pictures", "another user");
        pc.no("users/me/Downloads/neighbor", "another user");
        pc.no("opt/Photos", "own user folder");
        pc.no("users/me/tool", "own folder");
        pc.no("nope", "does not exist");
        pc.no("users/me/package.json", "is a file");
        for (p, why) in [("/", "drive"), ("Downloads", "full path"), ("~/Downloads", "full path"), ("", "No folder"), ("/tmp", "own user folder"), ("/dev", "own user folder")] {
            let e = check(p, &pc.1).expect_err(p);
            assert!(e.contains(why), "{p}: {e}");
        }
    }
    #[test]
    fn blocks_the_inside_of_mac_packages() {
        let pc = Pc::new("package");
        for p in ["users/me/Pictures/Photos.photoslibrary", "users/me/Pictures/Photos.photoslibrary/originals"] {
            if cfg!(target_os = "macos") { pc.no(p, "inside of an app"); } else { assert!(pc.try_(p).is_ok()); }
        }
    }
    #[test]
    fn warns_about_app_data_dot_folders_projects_and_the_user_folder() {
        let pc = Pc::new("warn");
        pc.warns("users/me", "whole user folder");
        pc.warns("users/me/Library", "AppData");
        pc.warns("users/me/Library/Caches", "AppData");
        pc.warns("users/me/.ssh", "dot");
        pc.warns("users/me/code/app/src/img", "code project");
    }
}

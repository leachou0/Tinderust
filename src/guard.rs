//! Decides whether a folder may be cleaned: yes, only after a warning, or never. Takes a context so tests can use a made-up PC.
use std::path::{Path, PathBuf};

const PROJECT_MARKERS: [&str; 8] =
    [".git", ".hg", ".svn", "node_modules", "package.json", "pyproject.toml", "cargo.toml", "go.mod"];
const ROOT_SYSTEM_NAMES: [&str; 7] =
    ["$recycle.bin", "system volume information", "recovery", "boot", "perflogs", "msocache", "$winreagent"];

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
    pub is_fixed_drive: fn(char) -> bool,
}

fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\").to_lowercase().trim_end_matches('\\').to_string()
}
pub fn same(a: &Path, b: &Path) -> bool {
    norm(a) == norm(b)
}
/// Compares whole path segments, so C:\WindowsStuff is not "inside" C:\Windows.
fn inside(child: &Path, parent: &Path) -> bool {
    let (c, p) = (norm(child), norm(parent));
    c == p || c.strip_prefix(&p).is_some_and(|rest| rest.starts_with('\\'))
}

/// Real path with links followed and short names expanded. None for network or device paths.
pub fn real_path(p: &Path) -> Option<PathBuf> {
    let full = std::fs::canonicalize(p).ok()?;
    let text = full.to_str()?;
    let plain = text.strip_prefix(r"\\?\").unwrap_or(text);
    (plain.as_bytes().get(1) == Some(&b':')).then(|| PathBuf::from(plain))
}

/// The real folder, and a warning when the user should confirm first. An error means never.
/// Every "never" rule runs before the first warning can be returned.
pub fn check(input: &str, ctx: &Context) -> Result<(PathBuf, Option<String>), String> {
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

    // The only exception to the rules below: the exact demo folder this app created.
    if same(&folder, &ctx.demo_dir) {
        return Ok((folder, None));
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
    let standard = |d: &Path| ctx.known.iter().any(|k| same(d, k));
    // The .exe may be run from Downloads itself, so standard folders stay open.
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
    if segments.iter().any(|s| s.starts_with('.')) {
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

#[cfg(test)]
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

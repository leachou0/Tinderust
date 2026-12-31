//! Installs Tinderust for the current user, and removes it again. Needs no administrator rights.
use crate::{shell::known_folder, update};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;
use windows::core::{GUID, HSTRING, Interface, Result as WinResult};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn key() -> HSTRING {
    let name = if cfg!(feature = "testing") { "Tinderust test" } else { "Tinderust" };
    HSTRING::from(format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}"))
}
fn folder(id: &GUID, test_name: &str) -> Option<PathBuf> {
    match update::test_setting("ROOT") { Some(root) => Some(Path::new(&root).join(test_name)), None => known_folder(id) }
}
fn home() -> Option<PathBuf> { Some(folder(&FOLDERID_LocalAppData, "local")?.join("Programs").join("Tinderust")) }
pub fn program() -> Option<PathBuf> { Some(home()?.join("Tinderust.exe")) }
/// Start menu, then desktop.
fn shortcuts() -> [Option<PathBuf>; 2] {
    [folder(&FOLDERID_Programs, "start"), folder(&FOLDERID_Desktop, "desktop")].map(|f| Some(f?.join("Tinderust.lnk")))
}
pub fn is_installed() -> bool { program().is_some_and(|p| p.is_file()) }

fn write_text(name: &str, value: &str) -> Result<(), String> {
    let wide: Vec<u16> = value.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key(), &HSTRING::from(name), REG_SZ.0, Some(wide.as_ptr() as _), wide.len() as u32 * 2) }.ok().map_err(|e| e.message())
}
fn write_number(name: &str, value: u32) -> Result<(), String> {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key(), &HSTRING::from(name), REG_DWORD.0, Some(&value as *const _ as _), 4) }.ok().map_err(|e| e.message())
}
/// The entry in Windows' list of installed apps.
fn list(exe: &Path) -> Result<(), String> {
    let path = exe.display();
    for (name, value) in [
        ("DisplayName", "Tinderust".to_string()), ("DisplayVersion", update::version()), ("Publisher", "leachou0".into()),
        ("DisplayIcon", path.to_string()), ("InstallLocation", exe.parent().unwrap_or(exe).display().to_string()),
        ("UninstallString", format!("\"{path}\" --uninstall")), ("URLInfoAbout", "https://github.com/leachou0/Tinderust".into()),
    ] { write_text(name, &value)?; }
    write_number("EstimatedSize", (std::fs::metadata(exe).map_or(0, |m| m.len()) / 1024) as u32)?;
    write_number("NoModify", 1)?;
    write_number("NoRepair", 1)
}
/// After an update, the installed copy corrects the version Windows shows for it.
pub fn refresh(exe: &Path) {
    let listed = unsafe { RegGetValueW(HKEY_CURRENT_USER, &key(), &HSTRING::from("DisplayName"), RRF_RT_REG_SZ, None, None, None) }.is_ok();
    if listed && program().is_some_and(|p| p == exe) { let _ = list(exe); }
}

fn shortcut(at: &Path, exe: &Path) -> WinResult<()> {
    if let Some(folder) = at.parent() { let _ = std::fs::create_dir_all(folder); }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe))?;
        link.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
        link.SetDescription(windows::core::w!("Swipe left to recycle a file, right to keep it."))?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    }
}
/// Copies this program into place, adds its shortcuts, and starts it.
pub fn install(desktop: bool) -> Result<(), String> {
    let exe = program().ok_or("Windows did not say where apps go.")?;
    let data = std::env::current_exe().and_then(std::fs::read).map_err(|e| format!("The setup file could not be read. {e}"))?;
    std::fs::create_dir_all(exe.parent().unwrap()).map_err(|e| e.to_string())?;
    // An open copy keeps running, and is replaced all the same.
    let swap = update::swap(&exe, &data).map_err(|e| format!("The program could not be copied. {e}"))?;
    let [start, desk] = shortcuts();
    let rest = || -> Result<(), String> {
        list(&exe)?;
        shortcut(&start.ok_or("There is no Start menu folder.")?, &exe).map_err(|e| format!("The Start menu shortcut could not be made. {}", e.message()))?;
        if let (true, Some(desk)) = (desktop, desk) { let _ = shortcut(&desk, &exe); }
        std::process::Command::new(&exe).current_dir(exe.parent().unwrap()).spawn().map(drop).map_err(|e| format!("Tinderust could not start. {e}"))
    };
    rest().inspect_err(|_| swap.undo())
}

/// Removes the shortcuts and the entry in Windows' list right away. The program cannot delete itself while it
/// runs, so a hidden command does that as soon as it has closed. Files the user sorted are never touched.
pub fn remove(settings: Option<&Path>) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if program().as_deref() != Some(&exe) { return Err("This copy of Tinderust was not installed. Delete its file to remove it.".into()); }
    for link in shortcuts().into_iter().flatten() { let _ = std::fs::remove_file(link); }
    unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &key()); }
    // The paths travel as variables, so no character in them can change the command.
    // `rmdir` without /s removes the program's folder only if it is empty.
    let mut command = std::process::Command::new(r"C:\Windows\System32\cmd.exe");
    command.raw_arg(concat!(
        r#"/d /v:off /c "for /l %i in (1,1,60) do @((del /f /q "%TINDERUST_EXE%" "%TINDERUST_EXE%.*.old" 2>nul)"#,
        r#" & (if defined TINDERUST_DATA rmdir /s /q "%TINDERUST_DATA%" 2>nul)"#,
        r#" & (if not exist "%TINDERUST_EXE%" (rmdir "%TINDERUST_HOME%" 2>nul & if not exist "%TINDERUST_DATA%\" exit))"#,
        r#" & ping -n 2 127.0.0.1 >nul)""#
    ));
    command.env("TINDERUST_EXE", &exe).env("TINDERUST_HOME", exe.parent().unwrap()).env_remove("TINDERUST_DATA");
    if let Some(data) = settings { command.env("TINDERUST_DATA", data); }
    command.current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW).spawn().map(drop).map_err(|e| e.to_string())
}

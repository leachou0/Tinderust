#![windows_subsystem = "windows"]
mod app;
mod demo;
mod guard;
mod install;
mod memory;
mod shell;
mod twins;
mod update;

use app::{App, Body};
use std::borrow::Cow;
use std::sync::Arc;
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{Icon, ResizeDirection, Window, WindowBuilder},
};
use windows::Win32::UI::Shell::FOLDERID_LocalAppData;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
use windows::core::{HSTRING, w};
use wry::{NewWindowResponse, WebContext, WebViewBuilder, http::{Request, Response}};

const HOME: &str = "http://swipe.localhost/";
const REMOVE: &str = "http://swipe.localhost/#remove";
const PAGE_RULES: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' blob:; media-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";
// Files are untrusted. If one were ever opened as a page, this stops it doing anything.
const FILE_RULES: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";

fn reply(status: u16, mime: &str, rules: &str, range: Option<String>, data: impl Into<Cow<'static, [u8]>>) -> Response<Cow<'static, [u8]>> {
    let mut r = Response::builder().status(status).header("Content-Type", mime).header("Content-Security-Policy", rules)
        .header("X-Content-Type-Options", "nosniff").header("Cache-Control", "no-store").header("Accept-Ranges", "bytes");
    if let Some(range) = range { r = r.header("Content-Range", range); }
    r.body(data.into()).unwrap()
}
fn finish(result: Result<Body, String>) -> Response<Cow<'static, [u8]>> {
    match result {
        Ok(Body::Json(v)) => reply(200, "application/json", FILE_RULES, None, v.to_string().into_bytes()),
        Ok(Body::Raw { status, mime, data, range }) => reply(status, mime, FILE_RULES, range, data),
        Err(e) => reply(400, "application/json", FILE_RULES, None, serde_json::json!({ "error": e }).to_string().into_bytes()),
    }
}
fn query(req: &Request<Vec<u8>>, key: &str) -> u64 {
    req.uri().query().unwrap_or("").split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == key).and_then(|p| p.1.parse().ok()).unwrap_or(0)
}

fn round_corners(window: &Window) {
    use windows::Win32::{Foundation::HWND, Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute}};
    let round = DWMWCP_ROUND;
    unsafe { let _ = DwmSetWindowAttribute(HWND(window.hwnd() as _), DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, size_of_val(&round) as u32); }
}
/// "#rrggbb" to its parts.
fn color(text: &str) -> Option<(u8, u8, u8)> {
    let hex = text.trim().strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
    let part = |i| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some((part(0)?, part(2)?, part(4)?))
}
/// Windows 11 draws a thin grey line around the window. Giving it the page's own color makes it disappear.
fn color_edge(window: &Window, (r, g, b): (u8, u8, u8)) {
    use windows::Win32::{Foundation::{COLORREF, HWND}, Graphics::Dwm::{DWMWA_BORDER_COLOR, DwmSetWindowAttribute}};
    let edge = COLORREF(u32::from_le_bytes([r, g, b, 0]));
    unsafe { let _ = DwmSetWindowAttribute(HWND(window.hwnd() as _), DWMWA_BORDER_COLOR, &edge as *const _ as _, size_of_val(&edge) as u32); }
}
/// Shows the new window only once its color is painted. Windows fills it with white before that, and
/// its opening fade would show that white, so the window stays cloaked for that moment.
fn appear(window: &Window) {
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
fn window_command(window: &Window, command: &str) {
    let edge = match command {
        "minimize" => return window.set_minimized(true),
        "maximize" => return window.set_maximized(!window.is_maximized()),
        "resize:n" => ResizeDirection::North, "resize:s" => ResizeDirection::South,
        "resize:e" => ResizeDirection::East, "resize:w" => ResizeDirection::West,
        "resize:ne" => ResizeDirection::NorthEast, "resize:nw" => ResizeDirection::NorthWest,
        "resize:se" => ResizeDirection::SouthEast, "resize:sw" => ResizeDirection::SouthWest,
        _ => return,
    };
    let _ = window.drag_resize_window(edge);
}

/// The app was called File Swipe before. Moves that folder over, so added folders are kept.
fn data_folder(base: std::path::PathBuf) -> std::path::PathBuf {
    let (old, new) = (base.join("FileSwipe"), base.join("Tinderust"));
    // The move fails while the old app is open. Use the old folder until the next start then.
    if !new.exists() && old.is_dir() && std::fs::rename(&old, &new).is_err() { return old; }
    new
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { App, Install, Remove }

/// Where the window was before an update restarted the app: x, y, width, height, and 1 if it was maximized.
fn spot(text: &str) -> Option<[i32; 5]> {
    let numbers: Vec<i32> = text.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    numbers.try_into().ok().filter(|s: &[i32; 5]| s[2] > 0 && s[3] > 0)
}
/// Swaps the program file for the downloaded one and starts it in the same place.
fn restart(updater: &update::Updater, window: &Window) -> Result<(), String> {
    let swap = updater.apply()?;
    let (at, size) = (window.outer_position().unwrap_or_default(), window.inner_size());
    let spot = format!("{},{},{},{},{}", at.x, at.y, size.width, size.height, window.is_maximized() as i32);
    let started = std::process::Command::new(swap.exe()).args([AFTER, &std::process::id().to_string(), &spot]).spawn();
    if let Err(e) = started {
        swap.undo();
        return Err(format!("The new version could not start, so nothing was changed. {e}"));
    }
    Ok(())
}
const AFTER: &str = "--after-update";

fn run(mode: Mode, after: Option<(u32, Option<[i32; 5]>)>) -> Result<(), String> {
    let base = update::test_setting("ROOT").map(|r| std::path::Path::new(&r).join("local")).or_else(|| shell::known_folder(&FOLDERID_LocalAppData));
    let data_dir = data_folder(base.ok_or("No local app data folder.")?);
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let commands = events.create_proxy();
    let mut builder = WindowBuilder::new().with_title("Tinderust");
    builder = match (mode, after.and_then(|a| a.1)) {
        (Mode::App, Some([x, y, w, h, full])) => builder.with_position(PhysicalPosition::new(x, y)).with_inner_size(PhysicalSize::new(w, h)).with_maximized(full == 1),
        (Mode::App, None) => builder.with_inner_size(LogicalSize::new(1280.0, 840.0)),
        _ => builder.with_inner_size(LogicalSize::new(420.0, 400.0)).with_resizable(false),
    };
    if mode == Mode::App { builder = builder.with_min_inner_size(LogicalSize::new(720.0, 560.0)); }
    // The last theme's background, so the window has the right color before the page is ready. Without
    // one, Windows shows it white until the page is drawn and again when the page goes away.
    let shade_file = data_dir.join("background.txt");
    let mut shade = std::fs::read_to_string(&shade_file).ok().and_then(|t| color(&t)).unwrap_or((23, 24, 27));
    let window = builder
        .with_background_color((shade.0, shade.1, shade.2, 255))
        .with_window_icon(Icon::from_resource(1, Some(PhysicalSize::new(16, 16))).ok())
        .with_taskbar_icon(Icon::from_resource(1, Some(PhysicalSize::new(256, 256))).ok())
        .with_decorations(false).with_undecorated_shadow(true).with_visible(false)
        .build(&events).map_err(|e| e.to_string())?;
    round_corners(&window);
    color_edge(&window, shade);
    appear(&window);
    // The new window is already up. The old copy must be gone before the page opens, because both use the same data.
    if let Some((old, _)) = after { shell::wait_for(old); }
    let mut app = App::new(&data_dir);
    app.owner = window.hwnd() as isize;
    let app = Arc::new(app);
    let updates = app.clone();
    // Deletes run one at a time. Thumbnails and the folder window never hold them up.
    let (deletes, dialogs, thumbs, setup) = (shell::Pool::new(1), shell::Pool::new(1), shell::Pool::new(4), shell::Pool::new(1));
    let (memory, twins, bin) = (shell::Pool::new(1), shell::Pool::new(1), shell::Pool::new(1));

    let mut context = WebContext::new(Some(data_dir.join("WebView2")));
    let _webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_asynchronous_custom_protocol("swipe".into(), move |_, req, responder| {
            let app = app.clone();
            let path = req.uri().path().to_string();
            if req.method() == "POST" {
                let Some(name) = path.strip_prefix("/api/").map(str::to_string) else { return responder.respond(finish(Err("Not found".into()))) };
                let body = serde_json::from_slice(req.body()).unwrap_or_default();
                let pool = match name.as_str() { "delete" | "undo" | "bin_empty" => &deletes, "bin" => &bin, "pick" => &dialogs, "update_check" | "update_download" | "install" | "remove" => &setup, "keep" | "forget" => &memory, "twins" => &twins, _ => &thumbs };
                return pool.run(move || responder.respond(finish(app.call(&name, &body))));
            }
            let (sid, id, number) = (query(&req, "sid"), query(&req, "id"), query(&req, "n") as u32);
            match path.as_str() {
                "/" => responder.respond(reply(200, "text/html; charset=utf-8", PAGE_RULES, None, if mode == Mode::App { include_bytes!("../ui/index.html").as_slice() } else { include_bytes!("../ui/setup.html").as_slice() })),
                "/app.js" => responder.respond(reply(200, "text/javascript; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/app.js").as_slice())),
                "/setup.js" => responder.respond(reply(200, "text/javascript; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/setup.js").as_slice())),
                "/words.js" => responder.respond(reply(200, "text/javascript; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/words.js").as_slice())),
                "/office.js" => responder.respond(reply(200, "text/javascript; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/office.js").as_slice())),
                "/theme.js" => responder.respond(reply(200, "text/javascript; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/theme.js").as_slice())),
                "/style.css" => responder.respond(reply(200, "text/css; charset=utf-8", PAGE_RULES, None, include_bytes!("../ui/style.css").as_slice())),
                "/inter.woff2" => responder.respond(reply(200, "font/woff2", FILE_RULES, None, include_bytes!("../assets/inter.woff2").as_slice())),
                "/inter-ext.woff2" => responder.respond(reply(200, "font/woff2", FILE_RULES, None, include_bytes!("../assets/inter-ext.woff2").as_slice())),
                "/thumb" => { let (px, icon) = (query(&req, "px") as i32, query(&req, "icon") == 1); thumbs.run(move || responder.respond(finish(app.thumb(sid, id, px, icon)))) }
                "/peek" => drop(std::thread::spawn(move || responder.respond(finish(app.peek(sid, id))))),
                "/page" => drop(std::thread::spawn(move || responder.respond(finish(app.page(sid, id, number))))),
                "/raw" => {
                    let range = req.headers().get("range").and_then(|r| r.to_str().ok()).map(str::to_string);
                    drop(std::thread::spawn(move || responder.respond(finish(app.raw(sid, id, range.as_deref())))))
                }
                _ => responder.respond(finish(Err("Not found".into()))),
            }
        })
        // The page draws its own title bar, so it asks for window actions here.
        .with_ipc_handler(move |req| { let _ = commands.send_event(req.body().clone()); })
        .with_background_color((shade.0, shade.1, shade.2, 255))
        .with_navigation_handler(|url| url == HOME || url == REMOVE)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_autoplay(true)
        .with_devtools(cfg!(debug_assertions))
        .with_url(if mode == Mode::Remove { REMOVE } else { HOME })
        .build(&window)
        .map_err(|e| format!("Microsoft Edge WebView2 could not start. It comes with Windows 11 and can be reinstalled from Microsoft.\n\n{e}"))?;

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep = &_webview;
        // Hidden while the page is still on it, so Windows fades out the app and not an empty window.
        let mut quit = || { window.set_visible(false); *flow = ControlFlow::Exit };
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => quit(),
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let _ = _webview.evaluate_script(&format!("document.documentElement.classList.toggle('maximized', {})", window.is_maximized()));
            }
            Event::UserEvent(command) if command == "close" => quit(),
            Event::UserEvent(command) if command.starts_with("frame:") => {
                let Some(new) = color(&command[6..]).filter(|c| *c != shade) else { return };
                shade = new;
                color_edge(&window, shade);
                window.set_background_color(Some((shade.0, shade.1, shade.2, 255)));
                let _ = _webview.set_background_color((shade.0, shade.1, shade.2, 255));
                let _ = std::fs::write(&shade_file, &command[6..]);
            }
            Event::UserEvent(command) if command == "author" => shell::open_author(),
            Event::UserEvent(command) if command == "services" => shell::open_services(),
            Event::UserEvent(command) if command == "release" => shell::open_release(),
            Event::UserEvent(command) if command == "restart" => match restart(&updates.updater, &window) {
                Ok(()) => quit(),
                Err(e) => { let _ = _webview.evaluate_script(&format!("updateFailed({})", serde_json::json!(e))); }
            },
            Event::UserEvent(command) => window_command(&window, &command),
            _ => {}
        }
    })
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() == 3 && args[1] == shell::READ_TEXT {
        use std::io::Write;
        if let Ok(text) = shell::filter_text(args[2].as_ref()) { let _ = std::io::stdout().write_all(text.as_bytes()); }
        return;
    }
    let text = |i: usize| args.get(i).and_then(|a| a.to_str()).unwrap_or("");
    let exe = std::env::current_exe().unwrap_or_default();
    // Browsers may rename the setup file, for example to "Tinderust-Setup (1).exe".
    let named_setup = exe.file_stem().is_some_and(|n| n.to_string_lossy().to_lowercase().contains("setup"));
    let mode = if text(1) == "--uninstall" { Mode::Remove } else if named_setup { Mode::Install } else { Mode::App };
    let after = (text(1) == AFTER).then(|| (text(2).parse().unwrap_or(0), spot(text(3))));
    if mode == Mode::App {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(4)); // the copy before an update has closed by then
            update::tidy(&exe);
            install::refresh(&exe);
        });
    }
    if let Err(e) = run(mode, after) {
        unsafe { MessageBoxW(None, &HSTRING::from(e), w!("Tinderust"), MB_ICONERROR); }
    }
}

#[cfg(test)]
mod tests {
    use super::{color, spot};
    #[test]
    fn window_places_are_read_and_anything_else_is_refused() {
        assert_eq!(spot("-5,10,1280,840,0"), Some([-5, 10, 1280, 840, 0]));
        for bad in ["", "1,2,3", "1,2,0,4,0", "1,2,3,4,x", "1,2,3,4,5,6"] { assert_eq!(spot(bad), None, "{bad}"); }
    }
    #[test]
    fn colors_are_read_and_anything_else_is_refused() {
        assert_eq!(color("#17181b"), Some((23, 24, 27)));
        assert_eq!(color(" #E2E3E9\n"), Some((226, 227, 233)));
        for bad in ["", "#", "17181b", "#17181", "#17181b0", "#gggggg", "#ééé", "red"] { assert_eq!(color(bad), None, "{bad}"); }
    }
}

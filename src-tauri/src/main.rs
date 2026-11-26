use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, PhysicalPosition, PhysicalSize};
fn place_sidebar(chat: &tauri::WebviewWindow, side: &str, width: u32) -> Result<(), String> {
    let monitor = chat.current_monitor().map_err(|e| e.to_string())?.or(chat.primary_monitor().map_err(|e| e.to_string())?).ok_or("No monitor available")?;
    let area = monitor.work_area();
    let w = ((width.clamp(320, 800) as f64 * monitor.scale_factor()).round() as u32).min(area.size.width);
    chat.set_size(PhysicalSize::new(w, area.size.height)).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    chat.set_position(PhysicalPosition::new(if side == "left" {area.position.x} else {area.position.x + (area.size.width - w) as i32}, area.position.y)).map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "windows"))]
    if std::env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland") {
        chat.set_position(PhysicalPosition::new(if side == "left" {area.position.x} else {area.position.x + (area.size.width - w) as i32}, area.position.y)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutPackage { schema: u32, version: u32, css: String }
fn parse_layout(raw: &str) -> Result<LayoutPackage, String> {
    if raw.len() > 65536 { return Err("Layout package too large".into()); }
    let p: LayoutPackage = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if p.schema != 1 || p.version == 0 || p.css.trim().is_empty() { return Err("Unsupported layout package".into()); }
    Ok(p)
}
fn verify_layout(raw: &str, signature: &[u8], public_key: &[u8; 32]) -> Result<LayoutPackage, String> {
    use ed25519_dalek::{Signature, VerifyingKey};
    if raw.len() > 65536 { return Err("Layout package too large".into()); }
    let key = VerifyingKey::from_bytes(public_key).map_err(|e| e.to_string())?;
    let sig = Signature::from_slice(signature).map_err(|e| e.to_string())?;
    key.verify_strict(raw.as_bytes(), &sig).map_err(|_| "Invalid layout signature".to_owned())?;
    parse_layout(raw)
}
// Public key supplied at release build time; no key means external updates are disabled.
fn publishing_key() -> Option<[u8; 32]> {
    let hex = option_env!("QM_LAYOUT_PUBLIC_KEY")?;
    if hex.len() != 64 || !hex.is_ascii() { return None; }
    let mut key = [0u8; 32];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i*2..i*2+2], 16).ok()?;
    }
    Some(key)
}
fn read_limited(path: &std::path::Path, max: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(max + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > max { return None; }
    Some(bytes)
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedEnvelope { package: String, signature: Vec<u8> }
fn signed_cached_layout(dir: &std::path::Path, key: &[u8;32], minimum: u32) -> Option<LayoutPackage> {
    let mut best = None;
    for name in ["signed-layout-envelope.json", "signed-layout-envelope-backup.json"] {
        if let Some(package) = read_signed_slot(&dir.join(name), key, minimum) {
            if best.as_ref().is_none_or(|p: &LayoutPackage| p.version < package.version) { best = Some(package); }
        }
    }
    best
}
fn read_signed_slot(path: &std::path::Path, key: &[u8;32], minimum: u32) -> Option<LayoutPackage> {
    let raw = read_limited(path, 262144)?;
    let envelope: SignedEnvelope = serde_json::from_slice(&raw).ok()?;
    let package = verify_layout(&envelope.package, &envelope.signature, key).ok()?;
    if package.version < minimum { return None; }
    Some(package)
}
fn download_layout(app: &tauri::AppHandle) -> Result<String, String> {
    use std::io::Read;
    static UPDATE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = UPDATE_LOCK.try_lock().map_err(|_| "Update already in progress")?;
    let key = publishing_key().ok_or("No trusted publishing key configured")?;
    let url = option_env!("QM_LAYOUT_UPDATE_URL").ok_or("No layout update channel configured")?;
    let parsed = tauri::Url::parse(url).map_err(|e| e.to_string())?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("github.com") || !parsed.username().is_empty() || parsed.password().is_some() { return Err("Invalid update channel".into()); }
    let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(20)).build().map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    client.get(url).send().and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?.take(262145).read_to_end(&mut raw).map_err(|e| e.to_string())?;
    if raw.len() > 262144 { return Err("Update too large".into()); }
    let envelope: SignedEnvelope = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let candidate = verify_layout(&envelope.package, &envelope.signature, &key)?;
    if candidate.version <= load_layout(app).version { return Ok("Layout already up to date".into()); }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let a = dir.join("signed-layout-envelope.json");
    let b = dir.join("signed-layout-envelope-backup.json");
    let av = read_signed_slot(&a, &key, 0).map_or(0, |p| p.version);
    let bv = read_signed_slot(&b, &key, 0).map_or(0, |p| p.version);
    let target = if av <= bv { a } else { b };
    let temporary = dir.join("signed-layout-envelope.tmp");
    {
        use std::io::Write;
        let mut file = std::fs::File::create(&temporary).map_err(|e| e.to_string())?;
        file.write_all(&raw).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
    }
    // Only replace the older slot, preserving the newest verified package.
    if target.exists() { std::fs::remove_file(&target).map_err(|e| e.to_string())?; }
    std::fs::rename(&temporary, &target).map_err(|e| e.to_string())?;
    Ok(format!("Layout version {} downloaded; reopen chat to apply", candidate.version))
}
fn load_layout(app: &tauri::AppHandle) -> LayoutPackage {
    let bundled = parse_layout(include_str!("layout-package.json")).unwrap_or_else(|_| LayoutPackage { schema: 1, version: 1, css: include_str!("compact.css").to_owned() });
    if let (Some(key), Ok(dir)) = (publishing_key(), app.path().app_config_dir()) {
        if let Some(package) = signed_cached_layout(&dir, &key, bundled.version) { return package; }
    }
    // Local development overrides only. Production must verify signatures before accepting cached packages.
    #[cfg(debug_assertions)]
    if let Ok(dir) = app.path().app_config_dir() {
        let path = dir.join("layout-package.json");
        if let Ok(file) = std::fs::File::open(path) {
            use std::io::Read;
            let mut raw = String::new();
            if file.take(65537).read_to_string(&mut raw).is_ok() {
                if let Ok(candidate) = parse_layout(&raw) {
                    if candidate.version >= bundled.version { return candidate; }
                }
            }
        }
    }
    bundled
}
fn compact_script(app: &tauri::AppHandle) -> String {
    let css = load_layout(app).css;
    let css = serde_json::to_string(&css).expect("CSS string serialization");
    format!(r#"if(location.origin==='https://chatgpt.com'){{const apply=()=>{{let s=document.getElementById('qm-compact');if(!s){{s=document.createElement('style');s.id='qm-compact';(document.head||document.documentElement).appendChild(s);}}s.textContent={};}};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',apply,{{once:true}});else apply();}}"#, css)
}
fn capture_window() {
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("spectacle").args(["--windowundercursor", "--onclick", "--background", "--copy-image"]).spawn();
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer.exe").arg("ms-screenclip:").spawn();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    match result {
        Ok(mut child) => { std::thread::spawn(move || { if let Ok(status) = child.wait() { if !status.success() { eprintln!("Window capture exited: {status}"); } } }); }
        Err(err) => eprintln!("Window capture failed: {err}"),
    }
}
fn capture_region(app: &tauri::AppHandle) {
    // Native interactive capture; user selects the region and explicitly pastes.
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer.exe").arg("ms-screenclip:").spawn();
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("spectacle").args(["--region", "--background", "--copy-image"]).spawn();
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    match result {
        Ok(mut child) => { std::thread::spawn(move || { match child.wait() { Ok(status) if !status.success() => eprintln!("Screenshot tool exited: {status}"), Err(err) => eprintln!("Screenshot tool wait failed: {err}"), _ => {} } }); }
        Err(err) => { eprintln!("Could not launch screenshot tool: {err}"); if let Some(settings) = app.get_webview_window("main") { let _ = settings.show(); } }
    }
}
fn toggle_chat(app: &tauri::AppHandle) {
    if let Some(chat) = app.get_webview_window("chat") {
        if chat.is_visible().unwrap_or(false) {
            let _ = chat.hide();
            if let Some(settings) = app.get_webview_window("main") { let _ = settings.hide(); }
        } else {
            let _ = chat.show();
            let _ = chat.set_focus();
        }
    } else if let Some(settings) = app.get_webview_window("main") {
        let _ = settings.show();
        let _ = settings.set_focus();
    }
}
#[tauri::command]
async fn open_chat(app: tauri::AppHandle, destination: String, side: String, width: u32, always_on_top: bool, compact: bool) -> Result<(), String> {
    let url = tauri::Url::parse(&destination).map_err(|e| e.to_string())?;
    if url.scheme() != "https" || url.host_str() != Some("chatgpt.com") || url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return Err("Only HTTPS ChatGPT URLs are supported.".into());
    }
    if let Some(chat) = app.get_webview_window("chat") {
        if chat.url().map_err(|e| e.to_string())? != url {
            chat.navigate(url).map_err(|e| e.to_string())?;
        }
        chat.show().map_err(|e| e.to_string())?;
        chat.set_focus().map_err(|e| e.to_string())?;
    } else {
        let settings = MenuItem::with_id(&app, "settings", "Settings", true, None::<&str>).map_err(|e| e.to_string())?;
        let hide = MenuItem::with_id(&app, "toggle_chat", "Hide chat", true, None::<&str>).map_err(|e| e.to_string())?;
        let capture = MenuItem::with_id(&app, "capture_region", "Capture region", true, None::<&str>).map_err(|e| e.to_string())?;
        let window_capture = MenuItem::with_id(&app, "capture_window", "Capture window", true, None::<&str>).map_err(|e| e.to_string())?;
        let restore = MenuItem::with_id(&app, "restore_layout", "Restore normal ChatGPT", true, None::<&str>).map_err(|e| e.to_string())?;
        let update = MenuItem::with_id(&app, "check_layout_update", "Check for layout update", true, None::<&str>).map_err(|e| e.to_string())?;
        let menu = Menu::with_items(&app, &[&window_capture, &capture, &settings, &hide, &restore, &update]).map_err(|e| e.to_string())?;
        #[cfg(debug_assertions)]
        {
            let inspect = MenuItem::with_id(&app, "inspect_chat", "Inspect layout", true, None::<&str>).map_err(|e| e.to_string())?;
            menu.append(&inspect).map_err(|e| e.to_string())?;
            let reload = MenuItem::with_id(&app, "reload_layout", "Reload layout package", true, None::<&str>).map_err(|e| e.to_string())?;
            menu.append(&reload).map_err(|e| e.to_string())?;
        }
        WebviewWindowBuilder::new(&app, "chat", WebviewUrl::External(url))
            .title("Question Mini")
            .inner_size(440.0, 780.0)
            .min_inner_size(320.0, 360.0)
            .resizable(true)
            .menu(menu)
            .initialization_script(if compact { compact_script(&app) } else { String::new() })
            .build().map_err(|e| e.to_string())?;
    }
    if let Some(chat) = app.get_webview_window("chat") {
        if compact {
            chat.eval(compact_script(&app)).map_err(|e| e.to_string())?;
        } else {
            chat.eval("document.getElementById('qm-compact')?.remove();document.documentElement.style.removeProperty('--thread-content-margin');").map_err(|e| e.to_string())?;
        }
        place_sidebar(&chat, &side, width)?;
        chat.set_always_on_top(always_on_top).map_err(|e| e.to_string())?;
    }
    if let Some(settings) = app.get_webview_window("main") {
        settings.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed { toggle_chat(app); }
        }).build())
        .setup(|app| {
            let toggle = MenuItem::with_id(app, "toggle_chat", "Show / hide chat", true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &settings, &quit])?;
            let mut tray = TrayIconBuilder::new().menu(&menu).tooltip("Question Mini");
            if let Some(icon) = app.default_window_icon() { tray = tray.icon(icon.clone()); }
            tray.build(app)?;
            if let Err(err) = app.global_shortcut().register("Ctrl+Shift+Space") { eprintln!("Global shortcut unavailable: {err}"); }
            Ok(())
        })
        .on_menu_event(|app, event| {
            #[cfg(debug_assertions)]
            if event.id().as_ref() == "reload_layout" {
                if let Some(chat) = app.get_webview_window("chat") {
                    let _ = chat.eval(compact_script(app));
                }
            }
            #[cfg(debug_assertions)]
            if event.id().as_ref() == "inspect_chat" {
                if let Some(chat) = app.get_webview_window("chat") { chat.open_devtools(); }
            }
            if event.id().as_ref() == "check_layout_update" {
                let app = app.clone();
                std::thread::spawn(move || {
                    match download_layout(&app) {
                        Ok(message) => eprintln!("{message}"),
                        Err(error) => eprintln!("Layout update: {error}"),
                    }
                });
            }
            if event.id().as_ref() == "restore_layout" {
                if let Some(chat) = app.get_webview_window("chat") {
                    let _ = chat.eval("document.getElementById('qm-compact')?.remove();document.documentElement.style.removeProperty('--thread-content-margin');");
                }
            }
            if event.id().as_ref() == "capture_window" { capture_window(); }
            if event.id().as_ref() == "capture_region" { capture_region(app); }
            if event.id().as_ref() == "toggle_chat" { toggle_chat(app); }
            if event.id().as_ref() == "quit" { app.exit(0); }
            if event.id().as_ref() == "settings" {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .on_window_event(|window, event| {
            if window.label() == "chat" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    if let Some(settings) = window.app_handle().get_webview_window("main") {
                        let _ = settings.show();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![open_chat])
        .run(tauri::generate_context!())
        .expect("Question Mini failed to start");
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test] fn signed_package_verification() {
        use ed25519_dalek::{Signer, SigningKey};
        // Deterministic test key only; never used for production.
        let key = SigningKey::from_bytes(&[42; 32]);
        let raw = include_str!("layout-package.json");
        let sig = key.sign(raw.as_bytes()).to_bytes();
        let public = key.verifying_key().to_bytes();
        assert!(verify_layout(raw, &sig, &public).is_ok());
        assert!(verify_layout(&format!("{raw} "), &sig, &public).is_err());
        assert!(verify_layout(raw, &[0; 64], &public).is_err());
        assert!(verify_layout(raw, &sig, &SigningKey::from_bytes(&[43;32]).verifying_key().to_bytes()).is_err());
    }
    #[test] fn bundled_package_valid() { assert!(parse_layout(include_str!("layout-package.json")).is_ok()); }
    #[test] fn rejects_unknown_schema() { assert!(parse_layout(r#"{"schema":2,"version":1,"css":"body {}"}"#).is_err()); }
    #[test] fn rejects_empty_css() { assert!(parse_layout(r#"{"schema":1,"version":1,"css":""}"#).is_err()); }
}

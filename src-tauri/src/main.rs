#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, PhysicalPosition, PhysicalSize};
#[cfg(target_os="windows")]
mod windows_dock;
#[cfg(target_os="windows")]
mod windows_capture;
#[derive(Default)]
struct DockPreference(std::sync::Mutex<Option<(String,u32)>>);
fn release_dock(window: &tauri::Window) {
    #[cfg(target_os="windows")] windows_dock::undock(window);
    #[cfg(not(target_os="windows"))] let _=window;
}
fn restore_dock(window: &tauri::Window) -> Result<(),String> {
    #[cfg(target_os="windows")] {
        let pref=window.app_handle().state::<DockPreference>().0.lock().map_err(|e|e.to_string())?.clone();
        if let Some((side,width))=pref { windows_dock::reserve(window,&side,width)?; }
    }
    #[cfg(not(target_os="windows"))] let _=window;
    Ok(())
}
fn apply_window_mode(window:&tauri::Window,mode:&str,side:&str,width:u32)->Result<(),String>{
    release_dock(window);
    let dock=mode=="dock" && cfg!(target_os="windows");
    *window.app_handle().state::<DockPreference>().0.lock().map_err(|e|e.to_string())?=if dock{Some((side.to_owned(),width))}else{None};
    // AppBar geometry describes the visible sidebar, not a decorated frame
    // with invisible resize margins. Keep native chrome in other modes.
    window.set_decorations(!dock).map_err(|e|e.to_string())?;
    window.set_resizable(!dock).map_err(|e|e.to_string())?;
    window.set_maximizable(!dock).map_err(|e|e.to_string())?;
    window.set_minimizable(!dock).map_err(|e|e.to_string())?;
    #[cfg(target_os="windows")]
    {
        // Tauri's default shadow on an undecorated HWND adds a visible
        // frame and can keep rounded corners on Windows 11.
        window.set_shadow(!dock).map_err(|e|e.to_string())?;
        windows_dock::frame_appearance(window,dock)?;
    }
    if dock {
        if let Err(e)=restore_dock(window){
            *window.app_handle().state::<DockPreference>().0.lock().map_err(|e|e.to_string())?=None;
            let _=window.set_decorations(true);let _=window.set_resizable(true);let _=window.set_maximizable(true);let _=window.set_minimizable(true);
            #[cfg(target_os="windows")] {
                let _=window.set_shadow(true);
                let _=windows_dock::frame_appearance(window,false);
            }
            return Err(e);
        }
    } else if mode!="floating" { place_sidebar(window,side,width)?; }
    Ok(())
}
fn place_sidebar(chat: &tauri::Window, side: &str, width: u32) -> Result<(), String> {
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
    let hex = option_env!("QM_LAYOUT_PUBLIC_KEY").unwrap_or("2f9351c1b69539830d5de395799b1b345d1e98d3e04e1c8077e17986e317bbbd");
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
    let url = option_env!("QM_LAYOUT_UPDATE_URL").unwrap_or("https://github.com/razed-developer/question-mini/releases/download/layout-stable/layout-envelope.json");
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
    Ok(format!("Layout version {} downloaded", candidate.version))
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
    format!(r#"if(location.origin==='https://chatgpt.com'){{const apply=()=>{{let s=document.getElementById('qm-compact');if(!s){{s=document.createElement('style');s.id='qm-compact';(document.head||document.documentElement).appendChild(s);}}s.textContent={};}};if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',apply,{{once:true}});else apply();
const clean=()=>{{if(!document.getElementById('qm-compact'))return;const project=/^\/g\/[^/]+\/project\/?$/.test(location.pathname);for(const el of document.querySelectorAll('[data-qm-project-heading]'))el.removeAttribute('data-qm-project-heading');if(!project)return;const main=document.querySelector('main');if(!main)return;for(const el of main.querySelectorAll('button')){{const label=[el.getAttribute('aria-label'),el.title,el.getAttribute('data-testid'),el.textContent].filter(Boolean).join(' ');if(!/share/i.test(label))continue;const row=el.parentElement;if(row&&row.innerText.trim().length<120&&!row.querySelector('form,textarea,[contenteditable=true],[role=tablist]'))row.setAttribute('data-qm-project-heading','');}}}};if(!window.__qmHeadingTimer)window.__qmHeadingTimer=setInterval(clean,800);clean();}}"#, css)
}
async fn capture_window(app:&tauri::AppHandle)->Result<String,String> {
    #[cfg(target_os="windows")] {
        let owner=app.get_window("sidebar").ok_or("Sidebar unavailable")?.hwnd().map_err(|e|e.to_string())?.0 as isize;
        return tauri::async_runtime::spawn_blocking(move || windows_capture::capture(owner)).await.map_err(|e|e.to_string())?;
    }
    #[cfg(target_os="linux")] {
        let _=app;
        let mut child=std::process::Command::new("spectacle").args(["--windowundercursor","--onclick","--background","--copy-image"]).spawn().map_err(|e|e.to_string())?;
        std::thread::spawn(move||{let _=child.wait();});
        Ok("Select a window, then paste into the chat.".into())
    }
    #[cfg(not(any(target_os="windows",target_os="linux")))] {
        let _=app;Err("Window capture is unavailable on this platform".into())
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
#[derive(Default)]
struct BossState(std::sync::atomic::AtomicBool);
struct BossShortcuts(std::sync::Mutex<(String,String)>);
impl Default for BossShortcuts {
    fn default()->Self{Self(std::sync::Mutex::new(("Ctrl+Shift+Space".into(),"Ctrl+Shift+B".into())))}
}
const HIDE_KEYS:&[&str]=&["Ctrl+Shift+Space","Ctrl+Alt+Space","Ctrl+Shift+F9","Ctrl+Alt+F9"];
const NOTE_KEYS:&[&str]=&["Ctrl+Shift+B","Ctrl+Alt+B","Ctrl+Shift+F10","Ctrl+Alt+F10"];
fn configure_shortcuts(app:&tauri::AppHandle,hide:&str,note:&str)->Result<(),String>{
    if !HIDE_KEYS.contains(&hide)||!NOTE_KEYS.contains(&note){return Err("Unsupported shortcut selection".into());}
    let state=app.state::<BossShortcuts>();
    let mut old=state.0.lock().map_err(|e|e.to_string())?;
    let manager=app.global_shortcut();
    let mut added=Vec::new();
    for (key,is_note) in [(hide,false),(note,true)] {
        if manager.is_registered(key){continue;}
        let result=manager.on_shortcut(key,move |app,_,event|{
            if event.state()==ShortcutState::Pressed{
                if is_note {
                    let a=app.clone();
                    let _=app.run_on_main_thread(move ||{if let Err(e)=toggle_notepad(&a){eprintln!("Notepad: {e}");}});
                }else{toggle_chat(app);}
            }
        });
        if let Err(e)=result {
            for previous in added {let _=manager.unregister(previous);}
            return Err(format!("Cannot register {key}: {e}. Choose a different shortcut or use the tray."));
        }
        added.push(key);
    }
    for (previous,current) in [(&old.0,hide),(&old.1,note)] {
        if previous!=current && manager.is_registered(previous.as_str()){
            if let Err(e)=manager.unregister(previous.as_str()){
                eprintln!("Could not unregister previous shortcut {previous}: {e}");
            }
        }
    }
    *old=(hide.to_owned(),note.to_owned());
    Ok(())
}
fn hide_companions(app: &tauri::AppHandle) {
    for label in ["main", "panel-settings", "panel-help"] {
        if let Some(window) = app.get_webview_window(label) { let _ = window.hide(); }
    }
}
fn toggle_chat(app: &tauri::AppHandle) {
    let handle=app.clone();
    let _=app.run_on_main_thread(move || toggle_chat_main(&handle));
}
fn toggle_chat_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_window("sidebar") {
        if window.is_visible().unwrap_or(false) {
            hide_companions(app);
            release_dock(&window);
            let _ = window.hide();
        } else {
            if let Err(e)=restore_dock(&window){eprintln!("Restore docking: {e}");}
            let _ = window.show();
            let _ = window.set_focus();
        }
    } else if let Some(settings) = app.get_webview_window("main") {
        if settings.is_visible().unwrap_or(false) { hide_companions(app); }
        else { let _ = settings.show(); let _ = settings.set_focus(); }
    }
}
fn notepad_icon()->tauri::image::Image<'static>{
    let mut pixels=vec![0u8;32*32*4];
    for y in 3..29 { for x in 6..26 {
        let color=if x==6||x==25||y==3||y==28{[90,101,114,255]}else if (y==10||y==15||y==20)&&x>=10&&x<22{[114,137,156,255]}else{[245,247,250,255]};
        let i=(y*32+x)*4;pixels[i..i+4].copy_from_slice(&color);
    }}
    tauri::image::Image::new_owned(pixels,32,32)
}
fn toggle_notepad(app: &tauri::AppHandle) -> Result<(), String> {
    use std::sync::atomic::Ordering;
    let window = app.get_window("sidebar").ok_or("Open Question Mini first")?;
    let state = app.state::<BossState>();
    let notes = app.get_webview("notepad").ok_or("Notepad unavailable")?;
    let toolbar = app.get_webview("toolbar").ok_or("Toolbar unavailable")?;
    let chat = app.get_webview("chat").ok_or("Chat unavailable")?;
    hide_companions(app);
    let entering = !state.0.load(Ordering::SeqCst);
    let was_hidden=!window.is_visible().unwrap_or(false);
    // Fail closed: never leave chat visible if switching to the local view fails.
    if entering {
        let result = (|| -> tauri::Result<()> {
            chat.hide()?;
            toolbar.hide()?;
            window.set_title("Notepad")?;
            window.set_icon(notepad_icon())?;
            notes.show()?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = notes.hide();
            release_dock(&window);
            let _ = window.hide();
            let _ = toolbar.show();
            let _ = chat.show();
            let _ = window.set_title("Question Mini");
            if let Some(icon)=app.default_window_icon(){let _=window.set_icon(icon.clone());}
            return Err(e.to_string());
        }
    } else {
        notes.hide().map_err(|e| e.to_string())?;
        toolbar.show().map_err(|e| e.to_string())?;
        chat.show().map_err(|e| e.to_string())?;
        window.set_title("Question Mini").map_err(|e| e.to_string())?;
        if let Some(icon)=app.default_window_icon(){window.set_icon(icon.clone()).map_err(|e|e.to_string())?;}
    }
    state.0.store(entering, Ordering::SeqCst);
    resize_children(&window);
    if was_hidden { restore_dock(&window)?; }
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    if entering { let _ = notes.set_focus(); } else { let _ = chat.set_focus(); }
    Ok(())
}
#[cfg(target_os="linux")]
fn resize_children(window: &tauri::Window) {
    use gtk::prelude::*;
    let height=45;
    for (label,expand) in [("toolbar",false),("chat",true),("notepad",true)] {
        if let Some(view)=window.app_handle().get_webview(label) {
            let result=view.with_webview(move |native| {
                let widget=native.inner();
                if let Some(parent)=widget.parent().and_then(|p|p.downcast::<gtk::Box>().ok()) {
                    widget.set_size_request(-1,if expand {-1} else {height});
                    parent.set_homogeneous(false);
                    widget.set_hexpand(true);
                    widget.set_vexpand_set(true);
                    widget.set_vexpand(expand);
                    parent.set_child_packing(&widget,expand,expand,0,gtk::PackType::Start);
                    if !expand { widget.set_valign(gtk::Align::Start); } else { widget.set_valign(gtk::Align::Fill); }
                    widget.queue_resize();
                    parent.queue_resize();
                    parent.check_resize();
                } else { eprintln!("Question Mini: {label} is not packed in a GTK box"); }
            });
            if let Err(e)=result { eprintln!("GTK layout: {e}"); }
        }
    }
}
#[cfg(not(target_os="linux"))]
fn resize_children(window: &tauri::Window) {
    if let Ok(size) = window.inner_size() {
        let scale = window.scale_factor().unwrap_or(1.0);
        let height = 45;
        if let Some(view) = window.app_handle().get_webview("notepad") {
            let _ = view.set_auto_resize(false);
            let _ = view.set_bounds(tauri::Rect { position: PhysicalPosition::new(0,0).into(), size: size.into() });
        }
        let bar = ((height as f64 * scale).round() as u32).min(size.height.saturating_sub(1));
        if let Some(view) = window.app_handle().get_webview("toolbar") {
            let _ = view.set_auto_resize(false);
            if let Err(e)=view.set_bounds(tauri::Rect { position: PhysicalPosition::new(0,0).into(), size: PhysicalSize::new(size.width,bar).into() }) { eprintln!("Toolbar bounds: {e}"); }
        }
        if let Some(view) = window.app_handle().get_webview("chat") {
            let _ = view.set_auto_resize(false);
            if let Err(e)=view.set_bounds(tauri::Rect { position: PhysicalPosition::new(0,bar as i32).into(), size: PhysicalSize::new(size.width,size.height.saturating_sub(bar).max(1)).into() }) { eprintln!("Chat bounds: {e}"); }
        }
    }
}
fn prepare_panel(app:&tauri::AppHandle,kind:&str)->Result<tauri::WebviewWindow,String>{
    let label=format!("panel-{kind}");
    if let Some(panel)=app.get_webview_window(&label){return Ok(panel);}
    tauri::WebviewWindowBuilder::new(app,&label,WebviewUrl::App(format!("index.html?panel={kind}").into()))
        .title(if kind=="help"{"Question Mini Help"}else{"Question Mini Settings"}).inner_size(360.,if kind=="help"{420.}else{650.}).decorations(false).always_on_top(true).skip_taskbar(true).visible(false).build().map_err(|e|e.to_string())
}
fn toggle_panel(app:&tauri::AppHandle,kind:&str)->Result<(),String>{
    let panel=prepare_panel(app,kind)?;
    if panel.is_visible().unwrap_or(false){return panel.hide().map_err(|e|e.to_string());}
    for other in ["panel-settings","panel-help"] {if other!=panel.label(){if let Some(p)=app.get_webview_window(other){let _=p.hide();}}}
    let sidebar=app.get_window("sidebar").ok_or("Sidebar unavailable")?;
    if let (Ok(pos),Ok(size),Ok(scale),Ok(Some(monitor)))=(sidebar.outer_position(),sidebar.outer_size(),sidebar.scale_factor(),sidebar.current_monitor()){
        let area=monitor.work_area();let pw=(360.*scale) as i32;
        let left=pos.x-pw-8;let right=pos.x+size.width as i32+8;
        let x=if left>=area.position.x{left}else{right.min(area.position.x+area.size.width as i32-pw).max(area.position.x)};
        let _=panel.set_position(PhysicalPosition::new(x,pos.y+(35.*scale) as i32));
    }
    panel.show().map_err(|e|e.to_string())?;
    panel.set_focus().map_err(|e|e.to_string())
}
#[tauri::command]
async fn notepad_action(app:tauri::AppHandle,webview:tauri::Webview,action:String)->Result<(),String>{
    if webview.label()!="notepad"{return Err("Untrusted caller".into());}
    if !matches!(action.as_str(),"return"|"hide"){return Err("Unknown notepad action".into());}
    let (tx,rx)=std::sync::mpsc::channel();
    let a=app.clone();
    app.run_on_main_thread(move || {
        let result=if !a.state::<BossState>().0.load(std::sync::atomic::Ordering::SeqCst){
            Err("Notepad is not active".into())
        }else if action=="return"{toggle_notepad(&a)}else{toggle_chat_main(&a);Ok(())};
        let _=tx.send(result);
    }).map_err(|e|e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e|e.to_string())).await.map_err(|e|e.to_string())??
}
#[tauri::command]
async fn toolbar_action(app: tauri::AppHandle, webview: tauri::Webview, action: String) -> Result<String,String> {
    if !matches!(webview.label(),"toolbar"|"panel-settings"|"panel-help") { return Err("Untrusted caller".into()); }
    match action.as_str() {
        "inspect_layout" => { #[cfg(debug_assertions)] { if let Some(c)=app.get_webview("chat"){c.open_devtools();} } #[cfg(not(debug_assertions))] return Err("Available only in development builds".into()); },
        "refresh" => { if let Some(c)=app.get_webview("chat"){c.reload().map_err(|e|e.to_string())?;} },
        "dock_diagnostics" => {
            #[cfg(target_os="windows")] {
                let w=app.get_window("sidebar").ok_or("Sidebar unavailable")?;
                let (tx,rx)=std::sync::mpsc::channel();
                app.run_on_main_thread(move || {let _=tx.send(windows_dock::geometry(&w));}).map_err(|e|e.to_string())?;
                return tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e|e.to_string())).await.map_err(|e|e.to_string())??;
            }
            #[cfg(not(target_os="windows"))] return Err("Windows docking diagnostics are only available on Windows".into());
        },
        "capture_window" => return capture_window(&app).await,
        "capture_region" => capture_region(&app),
        "settings" => toggle_panel(&app,"settings")?,
        "help" => toggle_panel(&app,"help")?,
        "close_panel" => { if webview.label().starts_with("panel-") { if let Some(p)=app.get_webview_window(webview.label()){let _=p.hide();} } },
        "hide" => toggle_chat(&app),
        "notepad" => { let a=app.clone(); app.run_on_main_thread(move || {if let Err(e)=toggle_notepad(&a){eprintln!("Notepad: {e}");}}).map_err(|e|e.to_string())?; },
        "restore" => { if let Some(c)=app.get_webview("chat") { c.eval("document.getElementById('qm-compact')?.remove()").map_err(|e|e.to_string())?; } return Ok("Normal layout restored".into()); },
        "update" => { let a=app.clone(); let msg=tauri::async_runtime::spawn_blocking(move || download_layout(&a)).await.map_err(|e|e.to_string())??; if let Some(c)=app.get_webview("chat") { let _=c.eval(format!("if(document.getElementById('qm-compact')){{ {} }}",compact_script(&app))); } return Ok(msg); },
        "project" => { let destination=app.state::<std::sync::Mutex<String>>().lock().map_err(|e|e.to_string())?.clone(); if let Some(c)=app.get_webview("chat") { c.navigate(tauri::Url::parse(&destination).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?; } },
        _ => return Err("Unknown action".into())
    }
    Ok(String::new())
}
#[tauri::command]
async fn open_chat(app: tauri::AppHandle, webview:tauri::Webview, destination: String, side: String, width: u32, always_on_top: bool, compact: bool, theme: String, mode:String, hide_shortcut:String, note_shortcut:String) -> Result<(), String> {
    if !matches!(webview.label(),"main"|"panel-settings"){return Err("Untrusted caller".into());}
    if !matches!(mode.as_str(),"floating"|"snap"|"dock")||!matches!(side.as_str(),"left"|"right"){return Err("Invalid window mode or edge".into());}
    if mode=="dock" && !cfg!(target_os="windows"){return Err("Reserved sidebar mode requires Windows".into());}
    if theme.len()!=7 || !theme.starts_with('#') || !theme.as_bytes()[1..].iter().all(|b|b.is_ascii_hexdigit()) { return Err("Invalid background color".into()); }
    let theme_script = format!(r#"if(location.origin==='https://chatgpt.com'){{let s=document.getElementById('qm-theme');if(!s){{s=document.createElement('style');s.id='qm-theme';(document.head||document.documentElement).appendChild(s);}}s.textContent='html, body, main, #root {{ background-color: {} !important; }}';}}"#,theme);
    let url = tauri::Url::parse(&destination).map_err(|e| e.to_string())?;
    if url.origin().ascii_serialization() != "https://chatgpt.com" || !url.username().is_empty() || url.password().is_some() { return Err("Only HTTPS ChatGPT URLs are supported.".into()); }
    if let Err(e)=configure_shortcuts(&app,&hide_shortcut,&note_shortcut){
        if cfg!(target_os="windows") && app.get_window("sidebar").is_some(){return Err(e);}
        eprintln!("Global shortcuts unavailable, tray controls remain usable: {e}");
    }
    let changed = { let state=app.state::<std::sync::Mutex<String>>(); let mut old=state.lock().map_err(|e|e.to_string())?; let changed=*old!=destination; *old=destination; changed };
    let window = if let Some(window)=app.get_window("sidebar") {
        if changed { if let Some(chat)=app.get_webview("chat") { chat.navigate(url).map_err(|e|e.to_string())?; } }
        window
    } else {
        let window=tauri::window::WindowBuilder::new(&app,"sidebar").title("Question Mini").inner_size(440.,780.).min_inner_size(320.,360.).visible(false).build().map_err(|e|e.to_string())?;
        let result=(|| -> Result<(),String> {
            window.add_child(tauri::webview::WebviewBuilder::new("toolbar",WebviewUrl::App("index.html?toolbar=1".into())),tauri::LogicalPosition::new(0.,0.),tauri::LogicalSize::new(440.,45.)).map_err(|e|e.to_string())?;
            window.add_child(tauri::webview::WebviewBuilder::new("chat",WebviewUrl::External(url)).initialization_script(format!("{};{}",if compact {compact_script(&app)} else {String::new()},theme_script)),tauri::LogicalPosition::new(0.,45.),tauri::LogicalSize::new(440.,735.)).map_err(|e|e.to_string())?;
            let notes = window.add_child(tauri::webview::WebviewBuilder::new("notepad",WebviewUrl::App("index.html?notepad=1".into())),tauri::LogicalPosition::new(0.,0.),tauri::LogicalSize::new(440.,780.)).map_err(|e|e.to_string())?;
            notes.hide().map_err(|e|e.to_string())?;
            app.state::<BossState>().0.store(false, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })();
        if let Err(e)=result { let _=window.destroy(); return Err(e); }
        window
    };
    if let Some(chat)=app.get_webview("chat") { let _=chat.eval(if compact {compact_script(&app)} else {"document.getElementById('qm-compact')?.remove()".into()}); }
    if let Some(chat)=app.get_webview("chat") { chat.eval(&theme_script).map_err(|e|e.to_string())?; }
    let (tx,rx)=std::sync::mpsc::channel();
    let target=window.clone();
    app.run_on_main_thread(move || {let _=tx.send(apply_window_mode(&target,&mode,&side,width));}).map_err(|e|e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e|e.to_string())).await.map_err(|e|e.to_string())???;
    resize_children(&window);
    let handle=app.clone();
    std::thread::spawn(move || { for delay in [100,300,700] { std::thread::sleep(std::time::Duration::from_millis(delay)); let a=handle.clone(); let _=handle.run_on_main_thread(move || { if let Some(w)=a.get_window("sidebar") { resize_children(&w); } }); } });
    if !app.state::<BossState>().0.load(std::sync::atomic::Ordering::SeqCst) {
        if let Some(icon)=app.default_window_icon(){let _=window.set_icon(icon.clone());}
    }
    window.set_always_on_top(always_on_top).map_err(|e|e.to_string())?;
    window.show().map_err(|e|e.to_string())?;
    if let Some(settings)=app.get_webview_window("main") { let _=settings.hide(); }
    Ok(())
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(std::sync::Mutex::new(String::new()))
        .manage(BossState::default())
        .manage(BossShortcuts::default())
        .manage(DockPreference::default())

        .setup(|app| {
            #[cfg(target_os="windows")]
            windows_capture::start_tracking();
            let toggle = MenuItem::with_id(app, "toggle_chat", "Show / hide chat", true, None::<&str>)?;
            let notepad = MenuItem::with_id(app, "notepad", "Switch notepad / chat", true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &notepad, &settings, &quit])?;
            let mut tray = TrayIconBuilder::new().menu(&menu).tooltip("Question Mini");
            if let Some(icon) = app.default_window_icon() { tray = tray.icon(icon.clone()); }
            tray.build(app)?;
            if let Err(err)=configure_shortcuts(app.handle(),"Ctrl+Shift+Space","Ctrl+Shift+B"){eprintln!("Global shortcuts: {err}");}
            for kind in ["settings","help"] { if let Err(e)=prepare_panel(app.handle(),kind){eprintln!("Panel preload: {e}");} }
            Ok(())
        })
        .on_menu_event(|app, event| {
            #[cfg(debug_assertions)]
            if event.id().as_ref() == "reload_layout" {
                if let Some(chat) = app.get_webview("chat") {
                    let _ = chat.eval(compact_script(app));
                }
            }
            #[cfg(debug_assertions)]
            if event.id().as_ref() == "inspect_chat" {
                if let Some(chat) = app.get_webview("chat") { chat.open_devtools(); }
            }
            if event.id().as_ref() == "check_layout_update" {
                let app = app.clone();
                std::thread::spawn(move || {
                    match download_layout(&app) {
                        Ok(message) => {
                            eprintln!("{message}");
                            if let Some(chat) = app.get_webview("chat") {
                                let script = format!("if(document.getElementById('qm-compact')){{ {} }}", compact_script(&app));
                                let result = chat.eval(script);
                                let notice = if result.is_ok() { message } else { format!("{message}; reopen chat to apply") };
                                let _ = chat.eval(format!("alert({})", serde_json::to_string(&notice).unwrap()));
                            }
                        }
                        Err(error) => {
                            eprintln!("Layout update: {error}");
                            if let Some(chat) = app.get_webview("chat") {
                                let _ = chat.eval(format!("alert({})", serde_json::to_string(&format!("Could not check for layout updates: {error}")).unwrap()));
                            }
                        }
                    }
                });
            }
            if event.id().as_ref() == "restore_layout" {
                if let Some(chat) = app.get_webview("chat") {
                    let _ = chat.eval("document.getElementById('qm-compact')?.remove();document.documentElement.style.removeProperty('--thread-content-margin');");
                }
            }
            if event.id().as_ref() == "capture_window" {
                let a=app.clone();tauri::async_runtime::spawn(async move {if let Err(e)=capture_window(&a).await{eprintln!("Window capture: {e}");}});
            }
            if event.id().as_ref() == "capture_region" { capture_region(app); }
            if event.id().as_ref() == "toggle_chat" { toggle_chat(app); }
            if event.id().as_ref() == "notepad" { if let Err(e) = toggle_notepad(app) { eprintln!("Notepad: {e}"); } }
            if event.id().as_ref() == "quit" { if let Some(w)=app.get_window("sidebar"){release_dock(&w);} app.exit(0); }
            if event.id().as_ref() == "settings" {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .on_window_event(|window, event| {
            if window.label().starts_with("panel-") {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event { api.prevent_close(); let _=window.hide(); }
                if matches!(event,tauri::WindowEvent::Focused(false)) { let _=window.hide(); }
            }
            if window.label() == "sidebar" {
                if matches!(event, tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }) { resize_children(window); }
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    hide_companions(window.app_handle());
                    release_dock(window);
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![open_chat, toolbar_action, notepad_action])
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

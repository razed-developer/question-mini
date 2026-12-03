# Question Mini — V1 acceptance

Updated 2026-12-02. V1 is feature-complete and approved by the owner for release preparation, with physical Windows testing explicitly pending. A versioned release build is not itself native-runtime certification.

## Approved scope
Windows first. Retain the stable ChatGPT webview; keep privileged IPC out of remote content. Support floating, edge-positioned native Windows Snap, and reserved desktop sidebar modes. Boss mode offers full hide or a functional local notepad; retain conversation, draft, and sidebar position. Provide tray recovery and configurable shortcut choices. Linux is supported with compositor-specific limitations.

## WinBoat smoke acceptance — 2026-12-02
Owner reports the final dock-frame build is working properly; the visible gap is gone. Previous reported passes include capture, notepad redesign, discreet return menu and boss controls. No remaining functional defects reported. Build SHA-256: `c9518ff145a0feef07528b10a3b659e4261600fe19c2c9460c6402f15c54ad18`. The individual cases below have not all been explicitly evidenced; no physical Windows certification is claimed. Existing signed-layout release mismatch and release version/tag remain outstanding.

## Native Windows test matrix (manual; not fully executed)
Use a fresh candidate installer in WinBoat first, then native Windows 11. Do not confuse a compiler pass or virtualized smoke test with native verification.

| ID | Test | Acceptance |
|---|---|---|
| W01 | Install/launch/uninstall | Correct icon, WebView2 login and app starts without crashing. |
| W02 | Floating / Snap | Drag, resize, Win+Left/Right, maximize button hover Snap Layouts, maximize and restore; other apps unaffected. |
| W03 | Reserved sidebar | Left and right docking at 320/440/800 logical pixels; maximized app respects reserved work area; taskbar unobstructed. |
| W04 | Mixed DPI and monitors | 100%/125%/150%; secondary monitor on either side; display/DPI change; no clipping or orphaned reservation. |
| W05 | Mode changes | Switch dock to floating/Snap, hide/restore, close to tray, quit; work area releases on hide/close/quit and reacquires only when visible. |
| W06 | Boss hide | Trigger from another app with settings/help open; sidebar and companion windows vanish; no visible taskbar/Alt+Tab entry for hidden sidebar. |
| W07 | Boss notepad | No chat or controls visible; title/icon change; reserved work area/size retained; restore original view without reloading. |
| W08 | Chat preservation | Draft text and attachment intact, scroll position and conversation retained; streaming response continues or resumes accurately while hidden/notepad. |
| W09 | Notepad | New/rename/search/delete (confirm)/edit; Ctrl+Z/Y/X/C/V; font/theme; hide/restore; restart and recover persisted notes; test storage error messaging. |
| W10 | Shortcuts | Defaults and alternatives work from unrelated focused app; conflicts handled; tray fallback; repeat switching; no accidental reload. |
| W11 | Existing functions | Project navigation, compact layout, settings/help, manual screenshot attachment, no auto-send. |
| W12 | Layout updates | Existing public signing key verifies signed v10+ package; stale/invalid package rejected; update preserves draft. |
| W13 | Explorer and fullscreen | Restart Explorer, display changes, fullscreen app interaction; no stranded reservation. |

## Release gate
- TypeScript/Vite build, Linux Rust compile/test and Windows x64 build/link/package complete with recorded results.
- Run W01–W13 in Windows as applicable; record evidence, limitations and any accepted deferrals.
- Signed layout channel publication is deferred pending trusted local signing using the original private key. The bundled layout remains available and rejects older signed versions. Do not rotate trust root without approval.
- Retain existing work; review Git diff before commit/tag. Do not label 1.0.0 released until gate met.
- Notepad is local plain text, not encrypted. Window title/icon are a visual alternative, not a security boundary. Tray/process identity can still identify Question Mini.

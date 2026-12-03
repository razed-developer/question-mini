# Question Mini

An unofficial lightweight desktop ChatGPT sidebar for Windows and Linux. Version 1.0 focuses on a compact desktop experience using your existing ChatGPT account.

## Getting started — Windows 11 x64

1. Install the Windows x64 setup executable from the release assets.
2. Open Question Mini, enter a ChatGPT project URL or use https://chatgpt.com/, then sign in.
3. Choose a window mode, side and width in Settings. Reserved desktop sidebar makes room for other maximized applications; edge placement does not reserve desktop space.
4. For a window screenshot, focus the target application, click Capture window in Question Mini, then paste with Ctrl+V. Region capture opens the native snipping tool. Nothing is automatically sent.

## Notepad and window controls

- Ctrl+Shift+Space: hide or restore the sidebar.
- Ctrl+Shift+B: switch between ChatGPT and the local Notepad. Use the three-dot menu > Switch workspace to return, or the tray menu.
- Shortcuts can be changed in Settings. Quit via the tray to exit completely.

The Notepad supports saved local notes, search, editing, themes and adjustable font size. Notes are stored as plain local application data, not encrypted. Window switching is a visual convenience, not a security boundary.

## Release status

V1 development is complete. The preceding release candidate passed owner testing in WinBoat; physical Windows compatibility testing is pending. Windows installers are unsigned. The bundled compact layout is version 10, while the optional signed layout update channel currently serves an older package. Older packages cannot replace the bundled layout. Some hardware-rendered or capture-protected windows cannot be captured directly; use region capture for compatible visible content. Linux support is secondary; Wayland window placement and global shortcuts depend on compositor support.

See [release notes](RELEASE-NOTES.md), [acceptance criteria](V1-ACCEPTANCE.md) and [layout publishing](LAYOUT-UPDATES.md).

## Development

Install Node.js, Rust and Tauri platform prerequisites. Run `npm ci` and `npm run tauri dev`.

Checks: `npm run build` and `cargo test --manifest-path src-tauri/Cargo.toml --bin question-mini`.

Windows package: `npm run tauri build -- --bundles nsis` on Windows, or `npm run tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --ci` on a configured Linux cross-build host.

Linux Debian package: `npm run tauri build -- --bundles deb` on a compatible Linux build host.

Question Mini is an independent project and is not affiliated with OpenAI.

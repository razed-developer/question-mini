# Question Mini 1.0.0

First feature-complete release. Windows 11 x64 is the primary target.

## Highlights
- Floating, native Windows Snap-compatible and reserved desktop sidebar modes; gap-free docked frame verified in WinBoat.
- Compact ChatGPT interface with remembered project URL, settings, theme and screenshot controls.
- Window capture and separate region capture, with explicit manual paste.
- Global hide/restore and local Notepad switching, configurable shortcut presets, tray recovery.
- Functional modern Notepad with saved notes, search, menus, dark mode, word wrap, font controls and Switch workspace.

## Verification and remaining work
The 0.1.0 candidate with the same functional implementation was accepted by the owner in WinBoat on 2026-12-02. The 1.0.0 packaging changes do not constitute a new native-runtime test. Real-world physical Windows testing (including mixed DPI, multi-monitor, Explorer restart and draft/attachment persistence cases) remains pending. The installer is unsigned and may show Windows reputation warnings. Linux is secondary and desktop runtime/packaging compatibility is not certified.

The app bundles compact layout version 10. The signed update channel currently serves version 2; older packages cannot replace the bundled version. Publishing the current package requires the existing private signing key in a trusted local terminal. This is deferred pending local signing, not resolved. No trust-root changes are included.

Direct window capture may fail for some GPU-rendered or protected windows. Region capture remains available for compatible visible content. Local notes are not encrypted. Question Mini is independent of OpenAI.

Development is frozen for V1; subsequent changes should address bugs discovered during real-world testing. New features belong in V2.

# Question Mini

## Goal
A lightweight desktop ChatGPT sidebar for Windows (primary) and Linux. Use the user's own ChatGPT account; no API backend or whiteboard.

## Initial scope
- Persistent ChatGPT webview and login; resize and dock left/right.
- Remember selected ChatGPT project URL and last conversation within that project; no custom project manager.
- Explicit capture of last active external window, attach to draft, never auto-send. Region capture fallback.
- Global hide/restore shortcut and tray; preserve draft and release reserved desktop space when hidden.
- Windows installer and Linux package. WinBoat smoke testing followed by native Windows verification.

## Architecture decision
Keep one stable native host for the ChatGPT webview; avoid reparenting. Separate trusted local controls from remote content and do not grant remote pages native IPC. Use platform adapters for docking and capture. Reuse validated URL persistence and Windows clipboard/snipping patterns from Question, not its whiteboard or arbitrary script execution interface.

## V1 additions approved 2026-12-02
- Floating, native Snap-compatible edge placement, and Windows AppBar reserved sidebar modes. Use native Snap gestures rather than emulating Windows' snap groups.
- Two boss actions: hide/restore all app windows (release/reacquire reserved space), and switch to a functional local notepad without replacing/reloading ChatGPT.
- Local notes: create, rename, search, delete with confirmation, auto-save, native text editing/undo, font size and light/dark appearance.
- Configurable shortcut presets and tray recovery. See V1-ACCEPTANCE.md for Windows verification gates.
- Notepad notes are plain local storage, not encrypted. Window title/icon change is visual only, not process concealment.

## V1 maintenance status
Feature development is complete as of 2026-12-02; the owner accepted the final tested 0.1.0 candidate in WinBoat. Version 1.0.0 preparation retains that implementation. Real-world Windows compatibility and signed layout channel publication remain pending. No new features for V1; bug fixes only. See RELEASE-NOTES.md and V1-ACCEPTANCE.md.

## Deferred
Local Markdown archive, extra providers, project management, whiteboard.

## Risks
Embedded authentication and attachment compatibility require live verification. Wayland may require user-mediated capture and compositor-specific docking. WinBoat cannot replace physical Windows testing.

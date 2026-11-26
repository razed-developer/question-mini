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

## Deferred
Local Markdown archive, extra providers, project management, whiteboard.

## Risks
Embedded authentication and attachment compatibility require live verification. Wayland may require user-mediated capture and compositor-specific docking. WinBoat cannot replace physical Windows testing.

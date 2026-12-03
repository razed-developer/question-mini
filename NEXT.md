# Next — Question Mini 1.0.0

**Repository:** https://github.com/razed-developer/question-mini
**Branch:** main
**Updated:** 2026-12-02

## Status
V1 development complete; owner accepted the feature-complete 0.1.0 candidate in WinBoat on 2026-12-02, including the corrected gap-free docking. Version 1.0.0 keeps that functional implementation. No further V1 feature development; bug fixes arising from real-world testing only.

## Release build
Windows x64 installer: `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/Question Mini_1.0.0_x64-setup.exe`
SHA-256: `104699a5d882dee3a6c0da1dd948ed67ce8e59768d71ed1001856d19b5f882a4`

Verified 2026-12-02:
- All application version manifests and lockfiles set to 1.0.0.
- TypeScript/Vite build passed.
- Linux Rust locked test build and all four existing layout validation tests passed.
- Windows release compilation/link and NSIS package passed (3.20 MiB).
- Release executable confirmed PE32+ Windows GUI x86-64.
- Git diff validation passed. Windows linker emitted debug-symbol warnings; installer is unsigned.
- Prior candidate passed WinBoat owner smoke testing; this versioned installer has not itself been runtime-tested.

Prior accepted candidate SHA-256: `c9518ff145a0feef07528b10a3b659e4261600fe19c2c9460c6402f15c54ad18`.

## Release handoff
See README.md, RELEASE-NOTES.md, V1-ACCEPTANCE.md and LAYOUT-UPDATES.md. Prepare the GitHub 1.0.0 release as a draft pending owner publication decision and real-world testing. Windows x64 is the initial package; Linux runtime and packaged distribution are not certified.

## Remaining real-world tests
Physical Windows, mixed DPI, multiple monitors, Explorer restart, preservation of draft/attachments and streaming responses, note persistence after restart, and shortcut conflicts. See the acceptance matrix. Do not claim individual untested cases passed.

## Signed layout channel — deferred
Live channel checked on 2026-12-02: version 2, while bundled layout is version 10. Older packages cannot replace the bundled layout. The existing trust root is unchanged. Publish the exact bundled package using the original private key in a trusted local terminal following LAYOUT-UPDATES.md. No signing-key access or replacement was attempted in the AI sandbox. Real-world signed-update verification is still pending.

## Maintenance
V1 bug fixes only. New functionality belongs in V2.

# Layout compatibility releases

Stable channel: https://github.com/razed-developer/question-mini/releases/download/layout-stable/layout-envelope.json

## One-time publisher setup (run in a trusted local terminal, not CI)

```bash
umask 077
mkdir -p "$HOME/.config/question-mini-publisher"
python3 -c 'import os,pathlib; p=pathlib.Path.home()/".config/question-mini-publisher/layout.key"; f=p.open("xb"); f.write(os.urandom(32)); f.close()'
```

Keep the key outside Git, back it up securely, and never share it. The command refuses to overwrite an existing key.

## Sign a package

From the project root, increment the version in src-tauri/src/layout-package.json before each new release. Then:

```bash
cargo run --manifest-path src-tauri/Cargo.toml --bin sign-layout -- "$HOME/.config/question-mini-publisher/layout.key" src-tauri/src/layout-package.json layout-envelope.json
```

The signer prints only the public key. Output must not already exist. Configure application builds with QM_LAYOUT_PUBLIC_KEY (printed 64-character hex) and QM_LAYOUT_UPDATE_URL (stable channel above). Upload layout-envelope.json to the layout-stable GitHub release, replacing the old asset for subsequent releases. Keep prior signed packages for recovery. The envelope contains exact package text and a 64-byte signature array. Schema 1 is CSS-only; no executable code.

Unsigned overrides are debug-only. The app selects the newest valid signed cache slot or bundled fallback. Current status (2026-12-02): the application embeds the existing public key `2f9351c1b69539830d5de395799b1b345d1e98d3e04e1c8077e17986e317bbbd` by default. The live stable asset reports layout version 2; the bundled version is 10. Older packages cannot replace the bundled version. Publishing the exact bundled package is deferred until the original private key is available in the trusted local terminal. Do not generate a replacement key or upload an envelope whose printed public key differs from the embedded key. Verify persistent recovery, live application, user-visible errors and end-to-end signed update during real-world testing.

# Layout compatibility releases
Use a dedicated public GitHub release asset, layout-envelope.json. Configure release builds with QM_LAYOUT_PUBLIC_KEY (64 hex characters, raw Ed25519 public key) and QM_LAYOUT_UPDATE_URL (HTTPS GitHub asset URL). Never commit the private key.
The envelope is JSON with package (the exact UTF-8 layout-package.json text) and signature (64 integer bytes). Sign the exact package bytes. Increment version for every release. Schema currently 1. Keep CSS-only updates; no executable code.
Unsigned local overrides are debug-only. Production falls back to bundled rules if signature or schema fails.
Before shipping: verify Windows cache replacement, concurrent update handling, persistent recovery, live application, user-visible errors, and end-to-end signed update. No production key or endpoint configured yet.

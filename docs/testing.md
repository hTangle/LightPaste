# Testing

## Automated checks

```sh
npm test -- --run
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml --features desktop
cargo clippy --manifest-path src-tauri/Cargo.toml --features desktop --all-targets -- -D warnings
```

Frontend tests cover search and stale responses, IME protection, menu access, modal focus, tags, shortcut recording, explicit errors, thumbnail response races and image preview. Rust tests cover authenticated encryption, credential-file recovery, persistence, deduplication, tag search, retention, capture recovery, preview sizing and permission policy decisions.

## Opt-in macOS integration

These tests write the system clipboard. Pause other clipboard-history applications first. Scripts preserve and restore available clipboard item data; never run them while copying sensitive content.

```sh
swift scripts/test-macos-clipboard.swift
npm run build
cargo build --manifest-path src-tauri/Cargo.toml --features desktop-smoke,production
swift scripts/test-macos-desktop.swift
```

The smoke build uses an isolated data directory, separate test shortcut and test-only IPC. It checks native background text/image capture, pause, favorites/tags, WebView IPC, window visibility, tray/shortcut registration and a separate resizable image preview. `desktop-smoke` is not enabled in normal production bundles.

Temporary output uses the system temporary directory. Set `LIGHTPASTE_TEMP_DIR` to select another directory. Reports contain test fixture results, not user clipboard contents.

Optional persistence and performance checks:

```sh
LIGHTPASTE_SMOKE_DATA=/path/to/isolated/smoke/data cargo test --manifest-path src-tauri/Cargo.toml --test smoke_persistence -- --ignored
cargo test --manifest-path src-tauri/Cargo.toml --release --test performance -- --ignored --nocapture
python3 scripts/test_install_arch.py
```

## Manual acceptance matrix

Run separately on macOS Apple Silicon / Intel and Windows x64:

- Copy Unicode text and images; verify capture, deduplication and restart persistence.
- Create/rename/remove tags; search content with `#tag` and `#"tag name"`; click row tags to filter.
- Verify favorites survive expiration and ordinary-history limits.
- Open a large image preview, resize/zoom, close it without exiting the app.
- Record a keyboard shortcut; test occupied bindings and error reporting.
- Test tray show/pause/quit and main-window drag/focus behavior.
- Verify local file permissions, including removal of broad pre-existing Windows ACL entries.
- In an isolated data directory, test missing/corrupt keys and failed writes; data must not be silently replaced.
- Search stored database bytes for known fixture text/tag/PNG; plaintext must not appear.
- Test optional automatic paste with granted/denied permissions and invalid target windows. A successful build does not establish successful OS input.

## Evidence and limitations

Native macOS smoke, core tests and frontend checks have been exercised during development. Windows cross compilation has passed, but Windows runtime/ACL/material behavior and minimum-system-version compatibility still require native acceptance testing. Current unsigned builds are not notarized release artifacts. System image decoding can allocate memory before application size validation.

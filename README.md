# Go by GoLand for Zed

Run JetBrains' GoLand language server (Go by GoLand LSP) in Zed as an alternative to gopls.

This extension is not affiliated with JetBrains. The language server itself is in public preview, and officially supports VS Code and Cursor only; this launcher makes it work in Zed.

## How it works

The extension is a launcher. When Zed opens a Go file, it runs:

```
<server-dir>/bin/lsp-router --server-launcher <server-dir>/bin/intellij-server -- --eula <hash>
```

`lsp-router` launches `intellij-server`, the actual language server (JVM-based, with a bundled JRE in `jbr/`). `--eula` is the EULA acceptance: the first 16 hex characters of the SHA-256 of `EULA.txt`, which is fixed per server version.

Verified capabilities include completion, go-to-definition, hover, references, rename, semantic tokens, and diagnostics.

## Installation

No Rust toolchain is needed to install: `extension.wasm` is prebuilt (`wasm32-wasip2`) and included in the release zip. Run these commands in a terminal:

```sh
# Download the latest release. curl does not attach the quarantine flag
# that browsers do, so macOS won't block the server binaries.
curl -L -o /tmp/goland-zed-extension.zip \
  https://github.com/XGrin/goland-zed-extension/releases/latest/download/goland-zed-extension.zip

# Extract it (the zip contains a top-level goland/ folder)
unzip -o /tmp/goland-zed-extension.zip -d /tmp

# Replace the installed extension
rm -rf "$HOME/Library/Application Support/Zed/extensions/installed/goland"
mv /tmp/goland "$HOME/Library/Application Support/Zed/extensions/installed/goland"
```

Then restart Zed, and route Go to this server instead of gopls in Zed's `settings.json`:

```json
"languages": {
  "Go": {
    "language_servers": ["goland"]
  }
}
```

The server bundle is included in the release zip (about 800 MB extracted). The extension directory must stay at `~/Library/Application Support/Zed/extensions/installed/goland/` — the launcher resolves the server path from `$HOME`.

### macOS Gatekeeper

If you download the zip in a browser instead of with curl, the files carry a quarantine flag and macOS will block the bundled server binaries (lsp-router, intellij-server, the bundled Java runtime) one by one on first launch. When that happens, open System Settings → Privacy & Security and click "Open Anyway" next to each blocked item, then restart Zed.

## Building from source

Requires Rust with the `wasm32-wasip2` target:

```
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

The built wasm is at `target/wasm32-wasip2/release/zed_goland.wasm`. Copy it to `extension.wasm` in the extension directory, or install it as a dev extension from Zed (Extensions → Install Dev Extension). Note that installing as a dev extension makes Zed compile it, so cargo must be on the PATH of the shell that launches Zed (for example, `source ~/.cargo/env && open -a Zed`).

## Updating

Preview builds expire 30 days after release. A GitHub Action checks Open VSX daily (15:00 CST) for a new server version; when one appears, it downloads the bundle, updates the EULA hash and server path, rebuilds the wasm, and publishes a new release — both a versioned release and a floating `latest` release. To update, run the installation commands above again; the `latest` download link always points to the newest release. The workflow can also be triggered manually from the Actions tab.

## Known limitations

- The server does not implement `source.organizeImports`: unused imports are reported as diagnostics but not removed on save. Use `goimports` as an external formatter in Zed if you want that behavior.
- These releases bundle the macOS (Apple Silicon) server only.
- This layout is for manual installation; it cannot be published to the Zed extension registry, which distributes only the compiled wasm.

## License

The bundled server is covered by JetBrains' EULA (see `EULA.txt` in the server directory).

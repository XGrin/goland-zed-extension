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

No Rust toolchain is needed to install: `extension.wasm` is prebuilt (`wasm32-wasip2`) and included in the release zip.

1. Download the latest `goland-zed-extension-<version>.zip` from the [Releases](../../releases) page and extract it to `~/Library/Application Support/Zed/extensions/installed/`, replacing the existing `goland` folder. Remove the old `goland-server-<old-version>` directory.
2. Restart Zed.
3. In Zed's `settings.json`, route Go to this server instead of gopls:

```json
"languages": {
  "Go": {
    "language_servers": ["goland"]
  }
}
```

The server bundle is included in the release zip (about 800 MB extracted). The extension directory must stay at `~/Library/Application Support/Zed/extensions/installed/goland/` — the launcher resolves the server path from `$HOME`.

## Building from source

Requires Rust with the `wasm32-wasip2` target:

```
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

The built wasm is at `target/wasm32-wasip2/release/zed_goland.wasm`. Copy it to `extension.wasm` in the extension directory, or install it as a dev extension from Zed (Extensions → Install Dev Extension). Note that installing as a dev extension makes Zed compile it, so cargo must be on the PATH of the shell that launches Zed (for example, `source ~/.cargo/env && open -a Zed`).

## Updating

Preview builds expire 30 days after release. A GitHub Action checks Open VSX daily (15:00 CST) for a new server version; when one appears, it downloads the bundle, updates the EULA hash and server path, rebuilds the wasm, and publishes a new release. To update, download the latest release zip and follow the installation steps above. The workflow can also be triggered manually from the Actions tab.

## Known limitations

- The server does not implement `source.organizeImports`: unused imports are reported as diagnostics but not removed on save. Use `goimports` as an external formatter in Zed if you want that behavior.
- These releases bundle the macOS (Apple Silicon) server only.
- This layout is for manual installation; it cannot be published to the Zed extension registry, which distributes only the compiled wasm.

## License

The bundled server is covered by JetBrains' EULA (see `EULA.txt` in the server directory).

# Go by GoLand for Zed

把 JetBrains 的 GoLand 语言服务器（Go by GoLand LSP）接进 Zed，替代 gopls。

## 它是怎么跑起来的

扩展本身只是一个启动器。Zed 打开 Go 文件时，扩展执行：

```
<server-dir>/bin/lsp-router --server-launcher <server-dir>/bin/intellij-server -- --eula <hash>
```

`lsp-router` 是启动器，`intellij-server` 是真正的 server（JVM 的，自带 JRE，在 `jbr/` 里）。
`--eula` 是接受 EULA 的凭证：EULA.txt 内容的 SHA-256 前 16 位。这个值每个 server
版本固定，271.4062.0 的就是 `a4448bfd2f0ac4c2`（已在 `src/lib.rs` 里写死）。
启动命令是实测验证过的：`initialize` 返回
`IntelliJ Language Server by JetBrains ILS-271.4062.0`，带补全、跳转、hover、
引用、重命名、semantic tokens、diagnostics 等全套能力。

## 准备 server

server 跟扩展放在同一个目录里，扩展启动时从 `$HOME` 拼出路径，不用写死用户名：

`~/Library/Application Support/Zed/extensions/installed/goland/goland-server-271.4062.0`

不用自己下载 server：去仓库的 Releases 页下最新版的 zip，里面已经带了解压好的 server。

## 使用

不用在本机装 Rust，`extension.wasm` 已经编好了（`wasm32-wasip2`），直接用：

1. 去 Releases 页下载最新版的 `goland-zed-extension-<版本>.zip`，解压到
   `~/Library/Application Support/Zed/extensions/installed/`，
   覆盖旧的 `goland` 文件夹（注意是 `installed/` 里面，不是直接放在 `extensions/` 下），
   再删掉旧的 `goland-server-<旧版本>` 文件夹。
2. 重启 Zed。
3. 让 Go 文件走这个 server 而不是 gopls，在 Zed 的 `settings.json` 里加：
   ```json
   "languages": {
     "Go": {
       "language_servers": ["goland"]
     }
   }
   ```

想从源码编的话（需要 Rust + wasm target）：
```
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```
编完的 wasm 在 `target/wasm32-wasip2/release/zed_goland.wasm`。
也可以走 Zed 的 Extensions → Install Dev Extension → 选这个目录，
但那条路 Zed 会自己编译，需要启动 Zed 的 shell 能找到 cargo
（`source ~/.cargo/env && open -a Zed`）。

## 维护

- 预览版 server 每 30 天过期，GitHub Action 每天 09:00（CST）检查一次 Open VSX，
  有新版就自动下载 server、算 EULA 哈希、改 `SERVER_RELATIVE_PATH` 和 `EULA_HASH`、
  编译 wasm、打包发 release。去 Releases 页下新版 zip 按上面步骤安装就行，
  不用手动改代码。也可以在 Actions 页手动点 Run workflow 触发一次。
- EULA 方面：这个用法是预览条款之外的（官方只支持 VS Code / Cursor），
  个人试用没问题，公开发布前先看一眼 `EULA.txt`。

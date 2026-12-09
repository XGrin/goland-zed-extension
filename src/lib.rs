use zed_extension_api as zed;

// Server 跟扩展放在同一个目录里，扩展启动时从 $HOME 拼出路径，
// 不用写死用户名：
//   ~/Library/Application Support/Zed/extensions/installed/goland/goland-server-271.4777.0
// 换版本时由 GitHub Action 自动改下面的目录名和 EULA 哈希。
const SERVER_RELATIVE_PATH: &str =
    "Library/Application Support/Zed/extensions/installed/goland/goland-server-271.4777.0";

// EULA 接受凭证：EULA.txt 内容的 SHA-256 前 16 位十六进制字符。
// 这个值每个 server 版本固定，算法：sha256sum EULA.txt，取前 16 位。
// （由 GitHub Action 在新版本发布时自动更新。）
const EULA_HASH: &str = "a4448bfd2f0ac4c2";

struct GolandExtension;

impl zed::Extension for GolandExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let home = worktree
            .shell_env()
            .iter()
            .find(|(k, _)| k == "HOME")
            .map(|(_, v)| v.clone())
            .ok_or("could not find HOME in shell environment")?;
        let server_dir = format!("{home}/{SERVER_RELATIVE_PATH}");
        Ok(zed::Command {
            command: format!("{server_dir}/bin/lsp-router"),
            args: vec![
                "--server-launcher".to_string(),
                format!("{server_dir}/bin/intellij-server"),
                "--".to_string(),
                "--eula".to_string(),
                EULA_HASH.to_string(),
            ],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(GolandExtension);

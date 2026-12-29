//! 长驻 CLI 会话（REPL），对齐 Python 版 `shell` 子命令。

use crate::cli::{run_argv, SECURITY_NOTICE};

const SHELL_HELP: &str = "长驻 CLI 会话命令：
  help 或 ?                      显示本帮助
  interfaces                     列出无线网卡
  scan --iface-index 0           扫描附近 Wi-Fi
  test --ssid \"你的WiFi名称\" --password-file passwords.txt --security WPA2PSK --i-am-authorized
  clear                          清屏
  exit 或 quit                   退出会话

提示：
  也可以输入完整命令，例如：wstt scan --iface-index 0
  Windows 路径建议使用引号或正斜杠，例如：\"C:\\Users\\you\\passwords.txt\" 或 C:/Users/you/passwords.txt";

/// 进入 REPL 循环，返回进程退出码。
pub fn run() -> i32 {
    println!("{SECURITY_NOTICE}");
    println!();
    println!("已进入长驻 CLI 会话。输入 help 查看命令，输入 exit 退出。");
    println!();

    loop {
        print!("wstt> ");
        let _ = std::io::Write::flush(&mut std::io::stdout());

        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => {
                println!();
                println!("已退出长驻 CLI 会话。");
                return 0;
            }
            Ok(_) => {}
            Err(_) => return 0,
        }

        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        match line.to_lowercase().as_str() {
            "exit" | "quit" | "q" => {
                println!("已退出长驻 CLI 会话。");
                return 0;
            }
            "help" | "?" => {
                println!("{SHELL_HELP}");
                continue;
            }
            "clear" | "cls" => {
                println!("\n\n");
                continue;
            }
            _ => {}
        }

        let parts = match shell_words::split(&line) {
            Ok(parts) => parts,
            Err(e) => {
                println!("命令解析错误：{e}");
                continue;
            }
        };

        let mut parts: Vec<String> = parts;
        // 剥掉前导命令名（wstt / wlan-sec-test-tool-cli）。
        if let Some(first) = parts.first() {
            if first == "wstt" || first == "wlan-sec-test-tool-cli" {
                parts.remove(0);
            }
        }
        if parts.first().map(|s| s == "shell").unwrap_or(false) {
            println!("已经在长驻 CLI 会话中。");
            continue;
        }

        let argv: Vec<String> = std::iter::once("wstt".to_string()).chain(parts).collect();
        let code = run_argv(argv);
        if code != 0 {
            println!("命令结束，退出码：{code}");
        }
    }
}

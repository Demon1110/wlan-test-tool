//! 日志：同时输出到终端与 `log/wifi_test_log_YYYYMMDD.txt`。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use chrono::Local;

use crate::error::WsttResult;

/// 日志颜色（对齐 Python 版前端颜色名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogColor {
    Black,
    Red,
    Green,
    Blue,
    Orange,
}

impl LogColor {
    fn ansi(self) -> &'static str {
        match self {
            // 普通信息沿用终端默认前景色：不强制黑色，避免深色背景上黑字不可见。
            LogColor::Black => "\x1b[39m",
            // 状态色使用亮色系，保证深色终端背景下仍有足够对比度。
            LogColor::Red => "\x1b[91m",
            LogColor::Green => "\x1b[92m",
            LogColor::Blue => "\x1b[94m",
            LogColor::Orange => "\x1b[93m",
        }
    }
}

/// 记录一条带时间戳的日志。
pub fn log(msg: &str, color: LogColor) -> WsttResult<()> {
    ensure_log_dir()?;
    let now = Local::now();
    let stamp = now.format("%Y-%m-%d %H:%M:%S").to_string();
    let line = format!("{stamp} >> {msg}");

    // 终端输出（带 ANSI 颜色）。
    println!("{}{}\x1b[0m", color.ansi(), line);

    // 文件输出（纯文本）。
    let file_name = format!("wifi_test_log_{}.txt", now.format("%Y%m%d"));
    let path = Path::new("log").join(file_name);
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// 记录一条默认颜色日志。
pub fn info(msg: &str) -> WsttResult<()> {
    log(msg, LogColor::Black)
}

fn ensure_log_dir() -> WsttResult<()> {
    if !Path::new("log").exists() {
        fs::create_dir_all("log")?;
    }
    Ok(())
}

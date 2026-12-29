//! 无线网络安全测试工具（Rust 版）入口。

use std::process::exit;

use wlan_test_tool::{cli, config, engine};

fn main() {
    // 注册中断信号：设置全局停止标记，由测试循环优雅退出。
    // 注册失败时显式告警，避免静默吞掉导致 Ctrl+C 无法优雅退出且无从排查。
    if let Err(e) = ctrlc::set_handler(engine::request_stop) {
        eprintln!("警告：中断信号注册失败（Ctrl+C 将无法优雅退出）：{e}");
    }

    if let Err(e) = config::ensure_runtime_dirs() {
        eprintln!("错误：{e}");
        exit(2);
    }

    let code = cli::run_argv(std::env::args().collect());

    // 退出前持久化配置（与 Python 版行为一致）。
    if let Ok(settings) = config::Settings::load() {
        let _ = settings.save();
    }

    exit(code);
}

//! 无线网络安全测试工具（Rust 版）入口。

mod backend;
mod cli;
mod config;
mod dictionary;
mod engine;
mod error;
mod gen;
mod logutil;
mod model;

use std::process::exit;

fn main() {
    // 注册中断信号：设置全局停止标记，由测试循环优雅退出。
    let _ = ctrlc::set_handler(engine::request_stop);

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

//! wlan-test-tool 库 crate：核心逻辑、后端抽象与字典生成。
//!
//! binary 入口（`src/main.rs`）与集成测试（`tests/`）共用本 crate 的公开 API。

pub mod backend;
pub mod cli;
pub mod config;
pub mod dictionary;
pub mod engine;
pub mod error;
pub mod gen;
pub mod logutil;
pub mod model;
pub mod util;

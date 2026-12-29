//! 密码候选来源加载：txt 密码本 + JSON SSID 字典。

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{WsttError, WsttResult};

/// PSK 口令最短长度（WPA/WPA2/WPA3 预共享密钥）。
const MIN_PSK_LEN: usize = 8;
/// PSK 口令最长长度（passphrase 上限 63 字符）。
const MAX_PSK_LEN: usize = 63;

/// JSON 字典条目（对应 Python 版 docs/dict/pwdict.json）。
#[derive(Debug, Deserialize)]
struct DictEntry {
    ssid: String,
    pwd: String,
}

/// 口令是否满足 PSK 长度要求（8~63 字符）。
fn is_valid_len(pwd: &str) -> bool {
    (MIN_PSK_LEN..=MAX_PSK_LEN).contains(&pwd.chars().count())
}

/// 剪枝收集器：按出现顺序去重，仅保留满足 PSK 长度的候选。
struct Pruner {
    seen: HashSet<String>,
    out: Vec<String>,
}

impl Pruner {
    fn new() -> Self {
        Self {
            seen: HashSet::new(),
            out: Vec::new(),
        }
    }

    fn push(&mut self, pwd: &str) {
        let pwd = pwd.trim();
        if pwd.is_empty() || !is_valid_len(pwd) || !self.seen.insert(pwd.to_string()) {
            return;
        }
        self.out.push(pwd.to_string());
    }

    fn finish(self) -> Vec<String> {
        self.out
    }
}

/// 读取纯文本密码本：每行一个密码，空行与注释跳过；按 PSK 长度过滤并保序去重。
pub fn load_text_passwords(path: &Path) -> WsttResult<Vec<String>> {
    if !path.exists() {
        return Err(WsttError::PasswordFileMissing(path.display().to_string()));
    }
    if !path.is_file() {
        return Err(WsttError::PasswordFileNotFile(path.display().to_string()));
    }
    let text = fs::read_to_string(path)
        .map_err(|_| WsttError::PasswordFileNotFile(path.display().to_string()))?;
    let mut pruner = Pruner::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        pruner.push(line);
    }
    Ok(pruner.finish())
}

/// 读取 JSON 字典，返回与目标 SSID 匹配的密码列表；按 PSK 长度过滤并保序去重。
pub fn load_json_dict(path: &Path, ssid: &str) -> WsttResult<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    if !path.is_file() {
        return Err(WsttError::DictNotFile(path.display().to_string()));
    }
    let text = fs::read_to_string(path)?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| WsttError::InvalidDictJson(format!("{path}: {e}", path = path.display())))?;
    let arr = value
        .as_array()
        .ok_or_else(|| WsttError::DictNotList(path.display().to_string()))?;
    let entries: Vec<DictEntry> = serde_json::from_value(serde_json::Value::Array(arr.clone()))
        .map_err(|e| WsttError::InvalidDictJson(format!("{path}: {e}", path = path.display())))?;
    let mut pruner = Pruner::new();
    for entry in entries {
        if entry.ssid == ssid {
            pruner.push(&entry.pwd);
        }
    }
    Ok(pruner.finish())
}

//! 密码候选来源加载：txt 密码本 + JSON SSID 字典。

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{WsttError, WsttResult};

/// JSON 字典条目（对应 Python 版 docs/dict/pwdict.json）。
#[derive(Debug, Deserialize)]
struct DictEntry {
    ssid: String,
    pwd: String,
}

/// 读取纯文本密码本：每行一个密码，空行跳过，忽略解码错误。
pub fn load_text_passwords(path: &Path) -> WsttResult<Vec<String>> {
    if !path.exists() {
        return Err(WsttError::PasswordFileMissing(path.display().to_string()));
    }
    if !path.is_file() {
        return Err(WsttError::PasswordFileNotFile(path.display().to_string()));
    }
    let text = fs::read_to_string(path)
        .map_err(|_| WsttError::PasswordFileNotFile(path.display().to_string()))?;
    let passwords = text
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    Ok(passwords)
}

/// 读取 JSON 字典，返回与目标 SSID 匹配的密码列表。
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
    Ok(entries
        .into_iter()
        .filter(|entry| entry.ssid == ssid)
        .map(|entry| entry.pwd)
        .filter(|pwd| !pwd.is_empty())
        .collect())
}

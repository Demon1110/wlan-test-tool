//! 运行期配置（对应 Python 版 config/settings.json）。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::WsttResult;

/// 默认密码本路径（相对当前工作目录）。
#[allow(dead_code)]
pub const DEFAULT_PASSWORD_FILE: &str = "passwords.txt";
/// 默认 SSID 字典路径。
#[allow(dead_code)]
pub const DEFAULT_DICT_FILE: &str = "docs/dict/pwdict.json";

/// 持久化到 `config/settings.json` 的配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_scan_time")]
    pub scan_time: f64,
    #[serde(default = "default_connect_time")]
    pub connect_time: f64,
    #[serde(default = "default_pwd_path")]
    pub pwd_txt_path: String,
}

fn default_scan_time() -> f64 {
    8.0
}

fn default_connect_time() -> f64 {
    3.0
}

fn default_pwd_path() -> String {
    DEFAULT_PASSWORD_FILE.to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scan_time: default_scan_time(),
            connect_time: default_connect_time(),
            pwd_txt_path: default_pwd_path(),
        }
    }
}

impl Settings {
    /// 配置文件所在目录。
    pub fn config_dir() -> PathBuf {
        PathBuf::from("config")
    }

    fn config_file() -> PathBuf {
        Self::config_dir().join("settings.json")
    }

    /// 读取配置；文件不存在时返回默认值并落盘。
    pub fn load() -> WsttResult<Self> {
        let path = Self::config_file();
        if !path.exists() {
            let settings = Self::default();
            settings.save()?;
            return Ok(settings);
        }
        let text = fs::read_to_string(&path)?;
        let settings: Settings = serde_json::from_str(&text).unwrap_or_else(|_| Self::default());
        Ok(settings)
    }

    /// 保存配置到磁盘。
    pub fn save(&self) -> WsttResult<()> {
        fs::create_dir_all(Self::config_dir())?;
        let text = serde_json::to_string_pretty(self)?;
        fs::write(Self::config_file(), text)?;
        Ok(())
    }
}

/// 确保运行期目录（config / docs/dict / log）存在。
pub fn ensure_runtime_dirs() -> WsttResult<()> {
    for dir in ["config", "docs/dict", "log"] {
        fs::create_dir_all(Path::new(dir))?;
    }
    Ok(())
}

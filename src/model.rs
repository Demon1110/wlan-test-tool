//! 核心数据模型：安全类型、网卡信息、扫描到的网络、连接状态。

use std::fmt;
use std::str::FromStr;

use crate::error::WsttError;

/// 网卡连接状态，语义对齐 pywifi.const。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IfaceStatus {
    Disconnected,
    Scanning,
    Connecting,
    Connected,
    Inactive,
}

/// 加密/认证套件类型，对齐 pywifi AKM 常量编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityType {
    Auto,
    Wpa,
    WpaPsk,
    Wpa2,
    Wpa2Psk,
    Wpa3,
    Wpa3Sae,
    Open,
}

impl SecurityType {
    /// 返回 pywifi 体系下的 AKM 数值编号。
    pub fn akm_value(self) -> u8 {
        match self {
            SecurityType::Open => 0,
            SecurityType::Wpa => 1,
            SecurityType::WpaPsk => 2,
            SecurityType::Wpa2 => 3,
            SecurityType::Wpa2Psk => 4,
            SecurityType::Wpa3 => 5,
            SecurityType::Wpa3Sae => 6,
            SecurityType::Auto => 4, // 自动模式下回退 WPA2PSK
        }
    }

    /// Windows WLAN 配置文件 XML 中 `<authentication>` 取值。
    pub fn netsh_authentication(self) -> &'static str {
        match self {
            SecurityType::Open => "open",
            SecurityType::Wpa => "WPA",
            SecurityType::WpaPsk => "WPAPSK",
            SecurityType::Wpa2 => "WPA2",
            SecurityType::Wpa2Psk => "WPA2PSK",
            SecurityType::Wpa3 => "WPA3",
            SecurityType::Wpa3Sae => "WPA3SAE",
            SecurityType::Auto => "WPA2PSK",
        }
    }

    /// 从 netsh `Authentication` 展示文本推断安全类型。
    pub fn from_netsh_auth(auth: &str) -> Option<SecurityType> {
        match auth.trim() {
            "Open" => Some(SecurityType::Open),
            "WPA-Personal" => Some(SecurityType::WpaPsk),
            "WPA-Enterprise" => Some(SecurityType::Wpa),
            "WPA2-Personal" => Some(SecurityType::Wpa2Psk),
            "WPA2-Enterprise" => Some(SecurityType::Wpa2),
            "WPA3-Personal" => Some(SecurityType::Wpa3Sae),
            "WPA3-Enterprise" => Some(SecurityType::Wpa3),
            _ => None,
        }
    }
}

impl fmt::Display for SecurityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SecurityType::Auto => "auto",
            SecurityType::Wpa => "WPA",
            SecurityType::WpaPsk => "WPAPSK",
            SecurityType::Wpa2 => "WPA2",
            SecurityType::Wpa2Psk => "WPA2PSK",
            SecurityType::Wpa3 => "WPA3",
            SecurityType::Wpa3Sae => "WPA3SAE",
            SecurityType::Open => "OPEN",
        };
        f.write_str(s)
    }
}

impl FromStr for SecurityType {
    type Err = WsttError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "auto" => Ok(SecurityType::Auto),
            "WPA" => Ok(SecurityType::Wpa),
            "WPAPSK" => Ok(SecurityType::WpaPsk),
            "WPA2" => Ok(SecurityType::Wpa2),
            "WPA2PSK" => Ok(SecurityType::Wpa2Psk),
            "WPA3" => Ok(SecurityType::Wpa3),
            "WPA3SAE" => Ok(SecurityType::Wpa3Sae),
            "OPEN" => Ok(SecurityType::Open),
            other => Err(WsttError::InvalidSecurity(other.to_string())),
        }
    }
}

/// 无线网卡信息。
#[derive(Debug, Clone)]
pub struct InterfaceInfo {
    pub name: String,
    pub description: String,
    pub guid: String,
    pub state: IfaceStatus,
}

/// 扫描到的一个 Wi-Fi 网络。
#[derive(Debug, Clone)]
pub struct Network {
    pub ssid: String,
    pub bssid: String,
    pub authentication: String,
    pub encryption: String,
    pub signal: i32,
    pub channel: u32,
    /// 由认证文本推断出的安全类型（可能为 None）。
    pub security: Option<SecurityType>,
}

impl Network {
    /// 单行安全描述，用于终端展示。
    pub fn security_label(&self) -> String {
        if self.authentication.is_empty() {
            format!(
                "akm={}, cipher={}",
                self.security.map(SecurityType::akm_value).unwrap_or(0),
                self.encryption
            )
        } else {
            format!("{} / {}", self.authentication, self.encryption)
        }
    }
}

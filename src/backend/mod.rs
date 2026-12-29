//! 跨平台 Wi-Fi 后端抽象。

use crate::error::WsttResult;
use crate::model::{IfaceStatus, InterfaceInfo, Network, SecurityType};

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(windows)]
pub mod netsh;

/// 无线网卡操作后端，语义对齐 pywifi 的 Interface / PyWiFi。
pub trait WifiBackend {
    /// 列出本机无线网卡。
    fn interfaces(&self) -> WsttResult<Vec<InterfaceInfo>>;

    /// 扫描指定网卡附近的 Wi-Fi 网络，`scan_time` 为扫描等待秒数。
    fn scan(&self, iface_index: usize, scan_time: f64) -> WsttResult<Vec<Network>>;

    /// 使用给定密码尝试连接，返回是否连接成功。
    fn connect(
        &self,
        iface_index: usize,
        network: Option<&Network>,
        password: &str,
        security: SecurityType,
        connect_time: f64,
    ) -> WsttResult<bool>;

    /// 断开指定网卡当前连接。
    fn disconnect(&self, iface_index: usize) -> WsttResult<()>;

    /// 清理测试过程中复用的临时配置文件（跨平台默认空实现）。
    fn cleanup_profile(&self, _iface_index: usize) -> WsttResult<()> {
        Ok(())
    }

    /// 读取本机已保存 profile 的真实安全类型；目标网络未保存过时返回 None。
    /// 过渡模式下扫描文本常显示 WPA2-Personal，保存 profile 里的认证类型才是实际协商结果。
    fn saved_profile_security(&self, _ssid: &str) -> WsttResult<Option<SecurityType>> {
        Ok(None)
    }

    /// 查询指定网卡当前连接状态。
    fn status(&self, iface_index: usize) -> WsttResult<IfaceStatus>;

    /// 返回后端枚举网卡时的原始命令输出，用于排查解析为空的问题。
    fn raw_dump(&self) -> WsttResult<String> {
        Err(crate::error::WsttError::UnsupportedPlatform(
            "当前后端无原始输出".to_string(),
        ))
    }
}

/// 按当前操作系统创建后端实例。
pub fn create_backend() -> WsttResult<Box<dyn WifiBackend>> {
    #[cfg(windows)]
    {
        Ok(Box::new(netsh::NetshBackend::new()?))
    }
    #[cfg(target_os = "macos")]
    {
        Ok(Box::new(macos::MacosBackend::new()?))
    }
    #[cfg(target_os = "linux")]
    {
        Ok(Box::new(linux::LinuxBackend::new()?))
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Err(crate::error::WsttError::UnsupportedPlatform(
            std::env::consts::OS.to_string(),
        ))
    }
}

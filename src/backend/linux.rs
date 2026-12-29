//! Linux 后端占位：当前版本暂未接入 NetworkManager/nmcli，后续按需补充。

use crate::backend::WifiBackend;
use crate::error::{WsttError, WsttResult};
use crate::model::{IfaceStatus, InterfaceInfo, Network, SecurityType};

pub struct LinuxBackend;

impl LinuxBackend {
    pub fn new() -> WsttResult<Self> {
        Err(WsttError::UnsupportedPlatform(
            "Linux 后端待接入 nmcli".to_string(),
        ))
    }
}

impl WifiBackend for LinuxBackend {
    fn interfaces(&self) -> WsttResult<Vec<InterfaceInfo>> {
        Err(WsttError::UnsupportedPlatform("Linux".into()))
    }

    fn scan(&self, _iface_index: usize, _scan_time: f64) -> WsttResult<Vec<Network>> {
        Err(WsttError::UnsupportedPlatform("Linux".into()))
    }

    fn connect(
        &self,
        _iface_index: usize,
        _network: Option<&Network>,
        _password: &str,
        _security: SecurityType,
        _connect_time: f64,
    ) -> WsttResult<bool> {
        Err(WsttError::UnsupportedPlatform("Linux".into()))
    }

    fn disconnect(&self, _iface_index: usize) -> WsttResult<()> {
        Err(WsttError::UnsupportedPlatform("Linux".into()))
    }

    fn status(&self, _iface_index: usize) -> WsttResult<IfaceStatus> {
        Err(WsttError::UnsupportedPlatform("Linux".into()))
    }
}

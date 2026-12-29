//! macOS 后端：通过 `networksetup` / `system_profiler` 完成扫描与连接（对齐 wifi_macos.py）。

use std::process::Command;
use std::time::Duration;

use crate::backend::WifiBackend;
use crate::error::{WsttError, WsttResult};
use crate::model::{IfaceStatus, InterfaceInfo, Network, SecurityType};

pub struct MacosBackend {
    iface: String,
}

impl MacosBackend {
    pub fn new() -> WsttResult<Self> {
        let iface = detect_default_iface()?;
        Ok(Self { iface })
    }

    fn run(cmd: &str, args: &[&str]) -> WsttResult<String> {
        let output = Command::new(cmd)
            .args(args)
            .output()
            .map_err(WsttError::Io)?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(WsttError::CommandExit(
                format!("{cmd} {}", args.join(" ")),
                output.status.code().unwrap_or(-1),
                stderr,
            ));
        }
        Ok(stdout)
    }
}

impl WifiBackend for MacosBackend {
    fn interfaces(&self) -> WsttResult<Vec<InterfaceInfo>> {
        Ok(vec![InterfaceInfo {
            name: self.iface.clone(),
            description: "Wi-Fi".to_string(),
            guid: String::new(),
            state: self.status(0)?,
        }])
    }

    fn scan(&self, _iface_index: usize, scan_time: f64) -> WsttResult<Vec<Network>> {
        std::thread::sleep(Duration::from_secs_f64(scan_time.max(0.1)));
        let output = Self::run("system_profiler", &["SPAirPortDataType"])?;
        Ok(parse_system_profiler(&output))
    }

    fn connect(
        &self,
        _iface_index: usize,
        network: Option<&Network>,
        password: &str,
        _security: SecurityType,
        connect_time: f64,
    ) -> WsttResult<bool> {
        let ssid = match network {
            Some(net) => net.ssid.clone(),
            None => return Err(WsttError::other("连接时缺少目标网络信息")),
        };
        Self::run(
            "networksetup",
            &["-setairportnetwork", &self.iface, &ssid, password],
        )?;
        std::thread::sleep(Duration::from_secs_f64(connect_time.max(0.1)));
        Ok(self.status(0)? == IfaceStatus::Connected)
    }

    fn disconnect(&self, _iface_index: usize) -> WsttResult<()> {
        Self::run("networksetup", &["-setairportpower", &self.iface, "off"])?;
        std::thread::sleep(Duration::from_secs(1));
        Self::run("networksetup", &["-setairportpower", &self.iface, "on"])?;
        Ok(())
    }

    fn status(&self, _iface_index: usize) -> WsttResult<IfaceStatus> {
        let output = Self::run("networksetup", &["-getairportnetwork", &self.iface])?;
        if output.contains("Current Wi-Fi Network:") {
            Ok(IfaceStatus::Connected)
        } else if output.contains("not associated") {
            Ok(IfaceStatus::Disconnected)
        } else {
            Ok(IfaceStatus::Inactive)
        }
    }
}

/// 检测默认 Wi-Fi 接口（默认 en0）。
fn detect_default_iface() -> WsttResult<String> {
    let output = MacosBackend::run("networksetup", &["-listallhardwareports"])?;
    let mut lines = output.lines();
    while let Some(line) = lines.next() {
        if line.contains("Wi-Fi") || line.contains("AirPort") {
            if let Some(next) = lines.next() {
                if let Some(iface) = next.strip_prefix("Device:") {
                    return Ok(iface.trim().to_string());
                }
            }
        }
    }
    Ok("en0".to_string())
}

/// 解析 system_profiler SPAirPortDataType 输出（简化版，按缩进层级区分网络块）。
fn parse_system_profiler(output: &str) -> Vec<Network> {
    let mut networks = Vec::new();
    let mut current: Option<Network> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.ends_with(':') && !trimmed.contains(" ") {
            if let Some(prev) = current.take() {
                if !prev.ssid.is_empty() {
                    networks.push(prev);
                }
            }
            current = Some(Network {
                ssid: trimmed.trim_end_matches(':').to_string(),
                bssid: String::new(),
                authentication: String::new(),
                encryption: String::new(),
                signal: -100,
                channel: 0,
                security: None,
            });
            continue;
        }
        let Some(c) = current.as_mut() else { continue };
        if let Some(rest) = trimmed.strip_prefix("Security:") {
            c.authentication = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("Channel:") {
            c.channel = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }
    if let Some(prev) = current {
        if !prev.ssid.is_empty() {
            networks.push(prev);
        }
    }
    networks
}

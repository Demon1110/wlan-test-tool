//! Windows 后端：通过 `netsh wlan` 命令完成网卡枚举、扫描、连接与断开。

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use crate::backend::WifiBackend;
use crate::error::{WsttError, WsttResult};
use crate::model::{IfaceStatus, InterfaceInfo, Network, SecurityType};

/// 临时 WLAN 配置文件名（netsh profile 名与 XML 内 `<name>` 保持一致）。
const TEMP_PROFILE_NAME: &str = "wstt-temp";

pub struct NetshBackend;

impl NetshBackend {
    pub fn new() -> WsttResult<Self> {
        Ok(Self)
    }

    /// 执行 netsh 并返回标准输出；失败时带上退出码与诊断信息。
    /// netsh 的错误提示通常写入 stdout，stderr 可能为空，因此两者合并作为诊断详情。
    fn run_netsh(args: &[&str]) -> WsttResult<String> {
        let output = Command::new("netsh")
            .args(args)
            .output()
            .map_err(WsttError::Io)?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        if !output.status.success() {
            let detail = match (stdout.trim().is_empty(), stderr.trim().is_empty()) {
                (false, true) => stdout,
                (true, false) => stderr,
                (false, false) => format!("{stdout}\n{stderr}"),
                (true, true) => String::new(),
            };
            return Err(WsttError::CommandExit(
                format!("netsh {}", args.join(" ")),
                output.status.code().unwrap_or(-1),
                detail,
            ));
        }
        Ok(stdout)
    }

    /// 取网卡序号对应的接口名，越界时返回错误。
    fn interface_name(&self, iface_index: usize) -> WsttResult<String> {
        let interfaces = self.interfaces()?;
        if interfaces.is_empty() {
            return Err(WsttError::NoInterface);
        }
        let iface = interfaces
            .get(iface_index)
            .ok_or(WsttError::InvalidInterfaceIndex(
                iface_index,
                interfaces.len(),
            ))?;
        Ok(iface.name.clone())
    }
}

impl WifiBackend for NetshBackend {
    fn interfaces(&self) -> WsttResult<Vec<InterfaceInfo>> {
        let output = Self::run_netsh(&["wlan", "show", "interfaces"])?;
        Ok(parse_interfaces(&output))
    }

    fn raw_dump(&self) -> WsttResult<String> {
        Self::run_netsh(&["wlan", "show", "interfaces"])
    }

    fn scan(&self, iface_index: usize, scan_time: f64) -> WsttResult<Vec<Network>> {
        let iface = self.interface_name(iface_index)?;
        // 先触发一次系统扫描，等待 scan_time 后再读取刷新结果。
        let _ = Self::run_netsh(&[
            "wlan",
            "show",
            "networks",
            "mode=bssid",
            &format!("interface={iface}"),
        ]);
        std::thread::sleep(Duration::from_secs_f64(scan_time.max(0.1)));
        let output = Self::run_netsh(&[
            "wlan",
            "show",
            "networks",
            "mode=bssid",
            &format!("interface={iface}"),
        ])?;
        Ok(parse_networks(&output))
    }

    fn connect(
        &self,
        iface_index: usize,
        network: Option<&Network>,
        password: &str,
        security: SecurityType,
        connect_time: f64,
    ) -> WsttResult<bool> {
        let iface = self.interface_name(iface_index)?;
        let ssid = match network {
            Some(net) => net.ssid.clone(),
            None => return Err(WsttError::other("连接时缺少目标网络信息")),
        };

        // 自动模式：优先沿用扫描结果中的安全类型。
        let effective = match security {
            SecurityType::Auto => network
                .and_then(|net| net.security)
                .unwrap_or(SecurityType::Wpa2Psk),
            other => other,
        };

        let xml = build_profile_xml(&ssid, effective, password);
        let xml_path = write_temp_profile_xml(&xml)?;

        // 加入配置文件，连接，等待结果，最后清理配置文件。
        let add = Self::run_netsh(&[
            "wlan",
            "add",
            "profile",
            &format!("filename={}", xml_path.display()),
            &format!("interface={iface}"),
        ]);
        if let Err(e) = add {
            let _ = std::fs::remove_file(&xml_path);
            return Err(e);
        }

        let connect = Self::run_netsh(&[
            "wlan",
            "connect",
            &format!("name={TEMP_PROFILE_NAME}"),
            &format!("ssid={ssid}"),
            &format!("interface={iface}"),
        ]);
        std::thread::sleep(Duration::from_secs_f64(connect_time.max(0.1)));
        let connected = self.status(iface_index)? == IfaceStatus::Connected;

        // 清理：删除临时配置文件与 XML。
        let _ = Self::run_netsh(&[
            "wlan",
            "delete",
            "profile",
            &format!("name={TEMP_PROFILE_NAME}"),
            &format!("interface={iface}"),
        ]);
        let _ = std::fs::remove_file(&xml_path);

        if connect.is_err() {
            return Err(WsttError::Command("触发连接失败".into()));
        }
        Ok(connected)
    }

    fn disconnect(&self, iface_index: usize) -> WsttResult<()> {
        let iface = self.interface_name(iface_index)?;
        Self::run_netsh(&["wlan", "disconnect", &format!("interface={iface}")])?;
        Ok(())
    }

    fn status(&self, iface_index: usize) -> WsttResult<IfaceStatus> {
        let interfaces = self.interfaces()?;
        let iface = interfaces
            .get(iface_index)
            .ok_or(WsttError::InvalidInterfaceIndex(
                iface_index,
                interfaces.len(),
            ))?;
        Ok(iface.state)
    }
}

/// 解析 `netsh wlan show interfaces` 输出。
fn parse_interfaces(output: &str) -> Vec<InterfaceInfo> {
    let mut result = Vec::new();
    let mut current: Option<InterfaceInfo> = None;

    for line in output.lines() {
        let line = line.trim_end();
        let Some((key, value)) = split_kv(line) else {
            continue;
        };
        match field_kind(&key) {
            "name" => {
                if let Some(prev) = current.take() {
                    result.push(prev);
                }
                current = Some(InterfaceInfo {
                    name: value,
                    description: String::new(),
                    guid: String::new(),
                    state: IfaceStatus::Inactive,
                });
            }
            "description" => {
                if let Some(c) = current.as_mut() {
                    c.description = value;
                }
            }
            "guid" => {
                if let Some(c) = current.as_mut() {
                    c.guid = value;
                }
            }
            "state" => {
                if let Some(c) = current.as_mut() {
                    c.state = parse_state(&value);
                }
            }
            _ => {}
        }
    }
    if let Some(prev) = current {
        result.push(prev);
    }
    result
}

/// 解析 `netsh wlan show networks mode=bssid` 输出。
fn parse_networks(output: &str) -> Vec<Network> {
    let mut networks: Vec<Network> = Vec::new();
    let mut current: Option<Network> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(ssid) = trimmed.strip_prefix("SSID ") {
            // 保存上一个网络。
            if let Some(prev) = current.take() {
                networks.push(prev);
            }
            let ssid = ssid
                .split_once(':')
                .map(|(_, v)| v.trim())
                .unwrap_or(ssid.trim())
                .to_string();
            current = Some(Network {
                ssid,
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
        let Some((key, value)) = split_kv(line) else {
            continue;
        };
        let key_norm = key.trim_end_matches(|c: char| c.is_ascii_digit()).trim();
        match key_norm {
            "Authentication" => {
                c.authentication = value.clone();
                c.security = SecurityType::from_netsh_auth(&value);
            }
            "Encryption" => c.encryption = value,
            "BSSID" => {
                if c.bssid.is_empty() {
                    c.bssid = value;
                }
            }
            "Signal" => {
                let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
                c.signal = digits.parse().unwrap_or(-100);
            }
            "Channel" => {
                let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
                c.channel = digits.parse().unwrap_or(0);
            }
            _ => {}
        }
    }
    if let Some(prev) = current {
        networks.push(prev);
    }

    // 去掉空 SSID（与 Python 版行为一致）。
    networks.retain(|net| !net.ssid.replace(' ', "").is_empty());
    networks
}

/// 网卡字段归类，兼容中英文键名。
fn field_kind(key: &str) -> &'static str {
    match key {
        "Name" | "名称" => "name",
        "Description" | "描述" | "适配器描述" => "description",
        "GUID" => "guid",
        "State" | "状态" => "state",
        _ => "",
    }
}

/// 按 `:` 拆分一行 `key : value`，键值均去空白。
fn split_kv(line: &str) -> Option<(String, String)> {
    let idx = line.find(':')?;
    let key = line[..idx].trim().to_string();
    let value = line[idx + 1..].trim().to_string();
    if key.is_empty() {
        None
    } else {
        Some((key, value))
    }
}

/// 解析 netsh State 文本。
fn parse_state(value: &str) -> IfaceStatus {
    match value.to_lowercase().as_str() {
        "connected" | "已连接" => IfaceStatus::Connected,
        "disconnected" | "已断开" | "未连接" => IfaceStatus::Disconnected,
        "associating" | "authenticating" => IfaceStatus::Connecting,
        "scanning" => IfaceStatus::Scanning,
        _ => IfaceStatus::Inactive,
    }
}

/// 生成 Windows WLAN 配置文件 XML。
fn build_profile_xml(ssid: &str, security: SecurityType, password: &str) -> String {
    let open = security == SecurityType::Open;
    let authentication = security.netsh_authentication();
    // schema 枚举接受 AES（CCMP 是 AES 的封装模式），Open 网络用 none。
    let encryption = if open { "none" } else { "AES" };

    let shared_key = if open {
        String::new()
    } else {
        format!(
            r#"      <sharedKey>
        <keyType>passPhrase</keyType>
        <protected>false</protected>
        <keyMaterial>{}</keyMaterial>
      </sharedKey>"#,
            xml_escape(password)
        )
    };

    format!(
        r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
  <name>{TEMP_PROFILE_NAME}</name>
  <SSIDConfig>
    <SSID>
      <name>{ssid}</name>
    </SSID>
  </SSIDConfig>
  <connectionType>ESS</connectionType>
  <connectionMode>auto</connectionMode>
  <MSM>
    <security>
      <authEncryption>
        <authentication>{authentication}</authentication>
        <encryption>{encryption}</encryption>
        <useOneX>false</useOneX>
      </authEncryption>
{shared_key}
    </security>
  </MSM>
</WLANProfile>"#,
        ssid = xml_escape(ssid),
        shared_key = shared_key,
    )
}

/// 写入临时 XML 配置文件，返回路径。
fn write_temp_profile_xml(xml: &str) -> WsttResult<PathBuf> {
    let mut path = std::env::temp_dir();
    path.push("wstt-wlan-profile.xml");
    std::fs::write(&path, xml)?;
    Ok(path)
}

/// XML 特殊字符转义。
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_interfaces_sample() {
        let output = "There is 1 interface on the system:\n\n    Name                   : WLAN\n    Description            : Intel(R) Wi-Fi 6 AX201\n    GUID                   : df867a2b-6cc4-4604-a796-a8d4bd803f60\n    State                  : disconnected\n";
        let ifaces = parse_interfaces(output);
        assert_eq!(ifaces.len(), 1);
        assert_eq!(ifaces[0].name, "WLAN");
        assert_eq!(ifaces[0].description, "Intel(R) Wi-Fi 6 AX201");
        assert_eq!(ifaces[0].state, IfaceStatus::Disconnected);
    }

    #[test]
    fn parse_interfaces_chinese_keys() {
        let output = "There is 1 interface on the system:\n\n    名称                   : WLAN\n    描述            : Intel AX201\n    GUID                   : df867a2b\n    状态                  : 已连接\n";
        let ifaces = parse_interfaces(output);
        assert_eq!(ifaces.len(), 1);
        assert_eq!(ifaces[0].name, "WLAN");
        assert_eq!(ifaces[0].description, "Intel AX201");
        assert_eq!(ifaces[0].state, IfaceStatus::Connected);
    }

    #[test]
    fn parse_networks_sample() {
        let output = "Interface name : WLAN\nThere are 2 networks currently visible.\n\nSSID 1 : Foo\n    Network type            : Infrastructure\n    Authentication          : WPA2-Personal\n    Encryption              : CCMP\n    BSSID 1                 : aa:bb:cc:dd:ee:ff\n         Signal             : 89%\n         Channel            : 11\n\nSSID 2 : \n    Network type            : Infrastructure\n    Authentication          : Open\n    Encryption              : None\n";
        let networks = parse_networks(output);
        assert_eq!(networks.len(), 1);
        let net = &networks[0];
        assert_eq!(net.ssid, "Foo");
        assert_eq!(net.bssid, "aa:bb:cc:dd:ee:ff");
        assert_eq!(net.security, Some(SecurityType::Wpa2Psk));
        assert_eq!(net.signal, 89);
        assert_eq!(net.channel, 11);
    }

    #[test]
    fn profile_xml_escapes_special_chars() {
        let xml = build_profile_xml("Foo&Bar", SecurityType::Wpa2Psk, "p@ss\"w<rd>");
        assert!(xml.contains("<name>Foo&amp;Bar</name>"));
        assert!(xml.contains("p@ss&quot;w&lt;rd&gt;"));
        assert!(xml.contains("<authentication>WPA2PSK</authentication>"));
        assert!(xml.contains("<encryption>AES</encryption>"));
    }
}

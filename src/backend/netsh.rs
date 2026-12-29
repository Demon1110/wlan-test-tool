//! Windows 后端：通过 `netsh wlan` 命令完成网卡枚举、扫描、连接与断开。

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use crate::backend::WifiBackend;
use crate::error::{WsttError, WsttResult};
use crate::model::{IfaceStatus, InterfaceInfo, Network, SecurityType};

/// 临时 WLAN 配置文件名（netsh profile 名与 XML 内 `<name>` 保持一致）。
const TEMP_PROFILE_NAME: &str = "wstt-temp";

/// 连接状态轮询间隔（秒）：在 `connect_time` 内反复查询，避免睡满整段等待。
const POLL_INTERVAL: f64 = 0.25;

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

        // 加入配置文件（同名 profile 已存在时 add 会覆盖更新，实现 profile 复用），再触发连接。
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

        // 触发连接；只传 profile 名，SSID 由 profile 提供。带 ssid= 参数时 netsh 会在 profile 内
        // 二次匹配，中文 SSID 易被判 "does not exist in profile"。失败时保留原始退出码与输出。
        if let Err(e) = Self::run_netsh(&[
            "wlan",
            "connect",
            &format!("name={TEMP_PROFILE_NAME}"),
            &format!("interface={iface}"),
        ]) {
            let _ = std::fs::remove_file(&xml_path);
            return Err(match e {
                WsttError::CommandExit(cmd, code, detail) => {
                    let hint = if detail.contains("not available") {
                        "；目标网络不在范围，或 profile 安全类型与实际不符（如 WPA2PSK/WPA3SAE），可改用 --security auto 或匹配的类型"
                    } else {
                        ""
                    };
                    WsttError::CommandExit(cmd, code, format!("{detail}{hint}"))
                }
                other => other,
            });
        }

        // 轮询状态：连上即成功；认证失败会从连接态回落，提前跳出，不必睡满 connect_time。
        let connected = wait_connected(self, iface_index, connect_time)?;

        // 保留 profile 供下一条口令覆盖复用，仅清理临时 XML。
        let _ = std::fs::remove_file(&xml_path);
        Ok(connected)
    }

    /// 收尾清理：删除复用的临时 profile。
    fn cleanup_profile(&self, iface_index: usize) -> WsttResult<()> {
        let iface = self.interface_name(iface_index)?;
        let _ = Self::run_netsh(&[
            "wlan",
            "delete",
            "profile",
            &format!("name={TEMP_PROFILE_NAME}"),
            &format!("interface={iface}"),
        ]);
        Ok(())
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

    fn saved_profile_security(&self, ssid: &str) -> WsttResult<Option<SecurityType>> {
        let profiles = Self::run_netsh(&["wlan", "show", "profiles"])?;
        if !parse_profile_names(&profiles).contains(&ssid.to_string()) {
            return Ok(None);
        }
        let detail = Self::run_netsh(&["wlan", "show", "profile", &format!("name={ssid}")])?;
        Ok(parse_profile_security(&detail))
    }
}

/// 解析 `netsh wlan show profiles` 输出，取已保存 profile 名（即 SSID）列表。
pub fn parse_profile_names(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let (key, value) = split_kv(line)?;
            (key.contains("Profile") && !value.is_empty()).then_some(value)
        })
        .collect()
}

/// 解析 `netsh wlan show profile name=<ssid>` 详情里的认证类型。
/// 过渡模式会同时列出 WPA3/WPA2 多条，优先判定为 WPA3SAE。
pub fn parse_profile_security(output: &str) -> Option<SecurityType> {
    let mut auths: Vec<String> = Vec::new();
    for line in output.lines() {
        let Some((key, value)) = split_kv(line) else {
            continue;
        };
        if key == "Authentication" {
            auths.push(value);
        }
    }
    if auths.iter().any(|a| a.contains("WPA3")) {
        return Some(SecurityType::Wpa3Sae);
    }
    auths.first().and_then(|a| SecurityType::from_netsh_auth(a))
}

/// 解析 `netsh wlan show interfaces` 输出。
pub fn parse_interfaces(output: &str) -> Vec<InterfaceInfo> {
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
pub fn parse_networks(output: &str) -> Vec<Network> {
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

/// 轮询连接状态：连上立即返回 true；在 `connect_time` 内认证失败回落则提前返回 false。
///
/// 错误口令通常在认证阶段被拒并回到断开态，固定睡满等待会浪费时间；这里按短间隔
/// 反复查询，一旦处于 Connected 即判定成功，回落 Disconnected/Inactive 即判定失败。
fn wait_connected(
    backend: &NetshBackend,
    iface_index: usize,
    connect_time: f64,
) -> WsttResult<bool> {
    let deadline = Duration::from_secs_f64(connect_time.max(0.1));
    let poll = Duration::from_secs_f64(POLL_INTERVAL.max(0.05));
    let mut elapsed = Duration::ZERO;

    loop {
        let status = backend.status(iface_index)?;
        match status {
            IfaceStatus::Connected => return Ok(true),
            // 已回落到断开/不可用态，说明本轮认证失败，提前结束。
            IfaceStatus::Disconnected | IfaceStatus::Inactive if !elapsed.is_zero() => {
                return Ok(false);
            }
            _ => {}
        }
        if elapsed >= deadline {
            return Ok(false);
        }
        std::thread::sleep(poll);
        elapsed += poll;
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
/// 连接模式固定 manual：auto 下 netsh 会做自动关联能力匹配，弱信号或过渡网络易被判 unavailable。
pub fn build_profile_xml(ssid: &str, security: SecurityType, password: &str) -> String {
    let open = security == SecurityType::Open;
    let authentication = security.netsh_authentication();
    // schema 枚举接受 AES（CCMP 是 AES 的封装模式），Open 网络用 none。
    let encryption = if open { "none" } else { "AES" };
    // 中文/非 ASCII SSID 同时给出十六进制字节，避免关联时按 name 解码偏差导致选不到 BSS。
    let ssid_hex = ssid_hex(ssid);
    // WPA3/WPA2 过渡模式需显式声明 transitionMode，否则网卡只按 SAE AKM 关联，过渡 AP 会拒绝。
    let transition = if security == SecurityType::Wpa3Sae {
        r#"        <transitionMode xmlns="http://www.microsoft.com/networking/WLAN/profile/v4">true</transitionMode>"#
            .to_string()
    } else {
        String::new()
    };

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
      <hex>{ssid_hex}</hex>
      <name>{ssid}</name>
    </SSID>
  </SSIDConfig>
  <connectionType>ESS</connectionType>
  <connectionMode>manual</connectionMode>
  <MSM>
    <security>
      <authEncryption>
        <authentication>{authentication}</authentication>
        <encryption>{encryption}</encryption>
        <useOneX>false</useOneX>
{transition}
      </authEncryption>
{shared_key}
    </security>
  </MSM>
</WLANProfile>"#,
        ssid = xml_escape(ssid),
        ssid_hex = ssid_hex,
        transition = transition,
        shared_key = shared_key,
    )
}

/// 计算 SSID 的 UTF-8 字节十六进制（大写），对应 profile 里的 `<hex>` 字段。
fn ssid_hex(ssid: &str) -> String {
    ssid.as_bytes().iter().map(|b| format!("{b:02X}")).collect()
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

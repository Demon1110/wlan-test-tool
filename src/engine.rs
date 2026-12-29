//! 测试流程引擎：扫描识别安全类型 → 依次尝试密码候选 → 判定连接结果。

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::backend::create_backend;
use crate::dictionary;
use crate::error::{WsttError, WsttResult};
use crate::logutil::{self, LogColor};
use crate::model::{Network, SecurityType};
use crate::util::clean_line;

/// 全局中断标记（由 ctrlc 信号或停止命令设置）。
static STOP: AtomicBool = AtomicBool::new(false);

/// 请求终止当前测试。
///
/// 该回调运行在信号处理线程内，仅做置位与最小化提示，避免在回调里重入日志/文件 IO。
pub fn request_stop() {
    STOP.store(true, Ordering::SeqCst);
    // 终端留痕：便于区分“用户主动中断”与“非预期信号导致的提前终止”。
    eprintln!(">> 收到中断信号，准备停止当前测试。");
}

/// 是否已收到终止请求。
pub fn stop_requested() -> bool {
    STOP.load(Ordering::SeqCst)
}

/// 单次测试的参数。
#[derive(Debug, Clone)]
pub struct TestParams {
    pub ssid: String,
    pub password_file: String,
    pub dict_file: String,
    pub iface_index: usize,
    pub security: SecurityType,
    pub scan_time: f64,
    pub connect_time: f64,
    pub max_attempts: Option<usize>,
    pub authorized: bool,
}

/// 执行测试，返回是否成功连接。
pub fn run_test(params: &TestParams) -> WsttResult<bool> {
    if !params.authorized {
        return Err(WsttError::NotAuthorized);
    }

    logutil::info(
        "安全测试说明：本工具仅允许用于学习研究、授权安全测试或本人拥有并控制的无线网络安全检查。",
    )?;

    let backend = create_backend()?;
    let interfaces = backend.interfaces()?;
    if interfaces.is_empty() {
        return Err(WsttError::NoInterface);
    }
    interfaces
        .get(params.iface_index)
        .ok_or(WsttError::InvalidInterfaceIndex(
            params.iface_index,
            interfaces.len(),
        ))?;

    // 自动模式：优先取本机已保存 profile 的真实认证类型，其次扫描结果，最后兜底 WPA2PSK。
    let mut scanned: Option<Network> = None;
    let mut resolved: Option<SecurityType> = None;
    let mut resolved_from = "手动指定";
    if params.security == SecurityType::Auto {
        resolved = backend.saved_profile_security(&params.ssid)?;
        if resolved.is_some() {
            resolved_from = "本机已保存 profile";
        } else {
            logutil::info("正在扫描一次，用于识别目标网络安全类型 ...")?;
            let networks = backend.scan(params.iface_index, params.scan_time)?;
            scanned = networks.into_iter().find(|net| net.ssid == params.ssid);
            resolved = scanned.as_ref().and_then(|net| net.security);
            resolved_from = "扫描结果";
            if scanned.is_none() {
                logutil::info("警告：扫描时未找到目标 SSID，将回退为 WPA2PSK 配置。")?;
            }
        }
    }

    let target = scanned.unwrap_or(Network {
        ssid: params.ssid.clone(),
        bssid: String::new(),
        authentication: String::new(),
        encryption: String::new(),
        signal: -100,
        channel: 0,
        security: None,
    });

    let effective_security = match params.security {
        SecurityType::Auto => resolved.unwrap_or(SecurityType::Wpa2Psk),
        other => other,
    };
    logutil::info(&format!(
        "安全类型：{}（识别来源：{}）。",
        effective_security, resolved_from
    ))?;

    logutil::info(&format!(
        "正在使用无线网卡 [{}] {} 测试 SSID={}。",
        params.iface_index,
        clean_line(&interfaces[params.iface_index].name),
        clean_line(&target.ssid)
    ))?;
    logutil::info("开始依次尝试候选密码，当前密码与尝试次序一并打印。")?;

    // 断开现有连接后再开始尝试。
    backend.disconnect(params.iface_index)?;
    std::thread::sleep(Duration::from_secs(1));

    // 候选密码：JSON 字典（按 SSID 匹配）优先，其次文本密码本。
    let mut candidates: Vec<(String, String)> = Vec::new();
    let dict_pwds = dictionary::load_json_dict(Path::new(&params.dict_file), &params.ssid)?;
    for pwd in dict_pwds {
        candidates.push(("JSON 字典".to_string(), pwd));
    }
    let txt_pwds = dictionary::load_text_passwords(Path::new(&params.password_file))?;
    for pwd in txt_pwds {
        candidates.push(("文本密码本".to_string(), pwd));
    }

    let total = candidates.len();
    if total == 0 {
        logutil::info("密码本与字典中均无候选密码，无法开始测试。")?;
        return Ok(false);
    }
    logutil::info(&format!("剪枝后候选密码共 {total} 条。"))?;

    let mut attempts = 0usize;
    let result = run_candidates(
        &*backend,
        params,
        &target,
        effective_security,
        candidates,
        total,
        &mut attempts,
    );

    // 收尾：断开并清理复用的临时 profile。
    let _ = backend.disconnect(params.iface_index);
    let _ = backend.cleanup_profile(params.iface_index);

    result
}

/// 依次尝试候选密码，返回是否连接成功。
fn run_candidates(
    backend: &dyn crate::backend::WifiBackend,
    params: &TestParams,
    target: &Network,
    security: SecurityType,
    candidates: Vec<(String, String)>,
    total: usize,
    attempts: &mut usize,
) -> WsttResult<bool> {
    for (source, password) in candidates {
        if stop_requested() {
            logutil::log(
                "测试已终止：收到中断信号，未继续后续候选。",
                LogColor::Orange,
            )?;
            return Ok(false);
        }
        if let Some(max) = params.max_attempts {
            if *attempts >= max {
                logutil::info(&format!("已达到 --max-attempts={max}，停止测试。"))?;
                return Ok(false);
            }
        }
        *attempts += 1;
        logutil::info(&format!(
            "第 {attempts}/{total} 次尝试（来源：{source}），候选密码：{}",
            clean_line(&password)
        ))?;

        let connected = backend.connect(
            params.iface_index,
            Some(target),
            &password,
            security,
            params.connect_time,
        )?;

        if connected {
            logutil::log("测试连接成功", LogColor::Green)?;
            logutil::log(
                &format!(
                    "发现 WiFi[{}] 密码存在安全风险，建议立即修改密码！",
                    clean_line(&target.ssid)
                ),
                LogColor::Red,
            )?;
            let _ = backend.disconnect(params.iface_index);
            return Ok(true);
        }
        logutil::log("测试连接失败", LogColor::Blue)?;
    }

    logutil::info(&format!(
        "已完成 {attempts}/{total} 次尝试，未发现可成功连接的候选密码。"
    ))?;
    Ok(false)
}

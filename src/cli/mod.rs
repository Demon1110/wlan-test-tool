//! 命令行入口：clap 子命令解析与分发。

mod shell;

use std::str::FromStr;

use clap::{Parser, Subcommand};

use crate::backend::create_backend;
use crate::engine::{self, TestParams};
use crate::error::WsttError;
use crate::logutil;
use crate::model::SecurityType;

/// 授权与合规声明（对齐 Python 版 SECURITY_NOTICE）。
pub const SECURITY_NOTICE: &str = "安全测试说明：
本工具仅允许用于学习研究、授权安全测试或你本人拥有并控制的无线网络安全检查。
严禁用于未授权网络访问、密码猜测、非法渗透测试、牟利、破坏或任何违反法律法规的行为。
测试前必须显式加入授权确认参数：--i-am-authorized
继续运行即表示你确认已经获得目标网络所有者的明确授权，并自行承担合规责任。";

pub const AUTHORIZED_TEST_EXAMPLE: &str =
    "wstt test --ssid \"你的WiFi名称\" --password-file passwords.txt --security WPA2PSK --i-am-authorized";

/// 无线网络安全测试命令行工具（仅限授权测试，禁止非法使用）。
#[derive(Debug, Parser)]
#[command(
    name = "wstt",
    version,
    about = "无线网络安全测试工具（Rust 版）",
    long_about = SECURITY_NOTICE,
    after_help = AUTHORIZED_TEST_EXAMPLE
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// 进入长驻 CLI 会话。
    Shell,
    /// 列出无线网卡。
    Interfaces,
    /// 扫描附近 Wi-Fi 网络。
    Scan {
        /// 无线网卡序号。
        #[arg(long, default_value_t = 0)]
        iface_index: usize,
        /// 扫描等待时间（秒）。
        #[arg(long, default_value_t = 8.0)]
        scan_time: f64,
    },
    /// 使用密码本测试已授权的 Wi-Fi 网络。
    Test {
        /// 目标 Wi-Fi 的 SSID。
        #[arg(long, required = true)]
        ssid: String,
        /// 文本密码本路径。
        #[arg(long, default_value = "passwords.txt")]
        password_file: String,
        /// SSID JSON 密码字典路径。
        #[arg(long, default_value = "dict/pwdict.json")]
        dict_file: String,
        /// 无线网卡序号。
        #[arg(long, default_value_t = 0)]
        iface_index: usize,
        /// 安全类型，可选值：auto, WPA, WPAPSK, WPA2, WPA2PSK, WPA3, WPA3SAE, OPEN。
        #[arg(long, default_value = "auto")]
        security: String,
        /// Windows 自动识别安全类型时的扫描等待时间（秒）。
        #[arg(long, default_value_t = 8.0)]
        scan_time: f64,
        /// 每次连接尝试的等待时间（秒）。
        #[arg(long, default_value_t = 3.0)]
        connect_time: f64,
        /// 最多尝试的候选密码数量。
        #[arg(long)]
        max_attempts: Option<usize>,
        /// 必填确认：表示你已获得目标网络所有者明确授权。
        #[arg(long)]
        i_am_authorized: bool,
    },
}

/// 解析并执行命令行参数，返回进程退出码。
pub fn run_argv(argv: Vec<String>) -> i32 {
    let cli = match Cli::try_parse_from(argv) {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            return 2;
        }
    };

    match cli.command.unwrap_or(Command::Shell) {
        Command::Shell => shell::run(),
        Command::Interfaces => report(cmd_interfaces()),
        Command::Scan {
            iface_index,
            scan_time,
        } => report(cmd_scan(iface_index, scan_time)),
        Command::Test {
            ssid,
            password_file,
            dict_file,
            iface_index,
            security,
            scan_time,
            connect_time,
            max_attempts,
            i_am_authorized,
        } => {
            let security = match SecurityType::from_str(&security) {
                Ok(s) => s,
                Err(e) => return report(Err(e)),
            };
            let params = TestParams {
                ssid,
                password_file,
                dict_file,
                iface_index,
                security,
                scan_time,
                connect_time,
                max_attempts,
                authorized: i_am_authorized,
            };
            match engine::run_test(&params) {
                Ok(true) => 0,
                Ok(false) => 1,
                Err(e) => report(Err(e)),
            }
        }
    }
}

/// 网卡列表命令。
fn cmd_interfaces() -> crate::error::WsttResult<i32> {
    let backend = create_backend()?;
    let interfaces = backend.interfaces()?;
    if interfaces.is_empty() {
        println!("未找到无线网卡。");
        match backend.raw_dump() {
            Ok(dump) if !dump.trim().is_empty() => {
                println!("netsh 原始输出：\n{dump}");
            }
            Ok(_) => {}
            Err(e) => println!("（原始输出获取失败：{e}）"),
        }
        println!(
            "排查建议：确认 WLAN AutoConfig(WlanSvc) 服务已启动、无线网卡已启用、飞行模式已关闭。"
        );
        return Ok(0);
    }
    for (index, iface) in interfaces.iter().enumerate() {
        println!("[{index}] {}", clean_line(&iface.name));
    }
    Ok(0)
}

/// 扫描命令。
fn cmd_scan(iface_index: usize, scan_time: f64) -> crate::error::WsttResult<i32> {
    let backend = create_backend()?;
    let interfaces = backend.interfaces()?;
    let iface = interfaces
        .get(iface_index)
        .ok_or(WsttError::InvalidInterfaceIndex(
            iface_index,
            interfaces.len(),
        ))?;
    logutil::info(&format!(
        "正在使用无线网卡 [{iface_index}] {} 扫描 Wi-Fi ...",
        clean_line(&iface.name)
    ))?;

    let networks = backend.scan(iface_index, scan_time)?;
    if networks.is_empty() {
        logutil::info("未扫描到 Wi-Fi 网络。")?;
        return Ok(0);
    }

    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (index, net) in networks.iter().enumerate() {
        *seen.entry(net.ssid.clone()).or_insert(0) += 1;
        let bssid = if net.bssid.is_empty() {
            "-"
        } else {
            &net.bssid
        };
        println!(
            "{:>3}. SSID={}  BSSID={}  安全类型={}",
            index + 1,
            clean_line(&net.ssid),
            bssid,
            net.security_label()
        );
    }

    let duplicates: Vec<&String> = seen
        .iter()
        .filter(|(ssid, count)| !ssid.is_empty() && **count > 1)
        .map(|(ssid, _)| ssid)
        .collect();
    if !duplicates.is_empty() {
        println!();
        println!("警告：发现重复 SSID。测试前建议先人工确认目标网络：");
        for ssid in duplicates {
            println!("  - {}", clean_line(ssid));
        }
    }
    Ok(0)
}

/// 统一错误上报：打印错误文本并返回退出码 2。
fn report(result: crate::error::WsttResult<i32>) -> i32 {
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("错误：{e}");
            2
        }
    }
}

/// 去除单行文本中的换行/回车。
fn clean_line(value: &str) -> String {
    value.replace('\r', "\\r").replace('\n', "\\n")
}

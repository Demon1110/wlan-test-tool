//! 命令行入口：clap 子命令解析与分发。

mod shell;
mod wizard;

use std::path::Path;
use std::str::FromStr;

use clap::{Parser, Subcommand};

use crate::backend::create_backend;
use crate::engine::{self, TestParams};
use crate::error::WsttError;
use crate::gen::transform::split_list;
use crate::gen::{self, write_passwords, GenFormat, GenMode, GenOpts, SocialInput};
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
#[allow(clippy::large_enum_variant)]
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
        #[arg(long, default_value = "docs/dict/pwdict.json")]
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
    /// 生成弱口令密码字典（支持多种模式与输出格式）。
    Gen {
        /// 生成模式：social（社会工程学）/ combo（组合）/ charset（字符集）/ pattern（模板）/ advanced（规则链）。
        #[arg(long, default_value = "social")]
        mode: String,
        /// 输出格式：txt（每行一个）/ json（数组）/ csv（单列）。
        #[arg(long, default_value = "txt")]
        format: String,
        /// 输出密码本路径。
        #[arg(long, default_value = "passwords.txt")]
        output: String,
        /// 收录口令最短长度。
        #[arg(long, default_value_t = 6)]
        min_length: usize,
        /// 收录口令最长长度（不填不限制）。
        #[arg(long)]
        max_length: Option<usize>,
        /// 候选数量上限（charset / pattern 规模拦截阈值，默认 1000000）。
        #[arg(long)]
        max_combinations: Option<usize>,

        // —— social 模式：个人 / 公司信息 ——
        /// 职员姓名中文全称，如：王小明（不传则交互提问）。
        #[arg(long)]
        chinese_name: Option<String>,
        /// 公司花名，如：adai。
        #[arg(long)]
        hua_ming: Option<String>,
        /// 姓（首字母大写拼音），如：Wang。
        #[arg(long)]
        xing: Option<String>,
        /// 驼峰命名的名，如：XiaoMing。
        #[arg(long)]
        tuo_fen_ming: Option<String>,
        /// 名首字母大写，如：Xiaoming。
        #[arg(long)]
        tuo_fen_tail_ming: Option<String>,
        /// 名首字母，如：xm。
        #[arg(long)]
        ming_shou_zi_mu: Option<String>,
        /// 公司名拼音全称，如：qiangshengkeji。
        #[arg(long)]
        gong_si_quan_chen: Option<String>,
        /// 公司名简拼，如：qs。
        #[arg(long)]
        gong_si_jian_chen: Option<String>,
        /// 公司主域名，如：baidu.com。
        #[arg(long)]
        gong_si_domain: Option<String>,

        // —— social 模式：网页个人信息列表（逗号分隔）——
        /// 姓名简拼，逗号分隔，如：zs,zhangsan。
        #[arg(long, default_value = "")]
        name_jp: String,
        /// 姓名全拼，逗号分隔，如：zhangsan,lisi。
        #[arg(long, default_value = "")]
        name_qp: String,
        /// 英文名，逗号分隔。
        #[arg(long, default_value = "")]
        ename: String,
        /// 用户名，逗号分隔。
        #[arg(long, default_value = "")]
        username: String,
        /// 手机号，逗号分隔。
        #[arg(long, default_value = "")]
        tel: String,
        /// QQ 号，逗号分隔。
        #[arg(long, default_value = "")]
        qq: String,
        /// 出生日期，逗号分隔，如：19950101,1995-01-01。
        #[arg(long, default_value = "")]
        birth: String,
        /// 特殊数字，逗号分隔，如：520,1314,888。
        #[arg(long, default_value = "")]
        extra_num: String,
        /// 邮箱前缀，逗号分隔。
        #[arg(long, default_value = "")]
        email: String,
        /// 历史密码，逗号分隔。
        #[arg(long, default_value = "")]
        history_pass: String,
        /// 伴侣姓名简拼，逗号分隔。
        #[arg(long, default_value = "")]
        wife_jp: String,
        /// 伴侣姓名全拼，逗号分隔。
        #[arg(long, default_value = "")]
        wife_qp: String,

        // —— social 生成选项开关 ——
        /// 大写变体（默认开启）。
        #[arg(long, default_value_t = true)]
        upper: bool,
        /// 数字后缀（默认开启）。
        #[arg(long, default_value_t = true)]
        num_suffix: bool,
        /// 特殊字符前后缀（默认开启）。
        #[arg(long, default_value_t = true)]
        special: bool,
        /// 生日组合（默认开启）。
        #[arg(long, default_value_t = true)]
        birth_combo: bool,
        /// 键盘模式（默认开启）。
        #[arg(long, default_value_t = true)]
        keyboard: bool,
        /// 反转变体（默认关闭）。
        #[arg(long, default_value_t = false)]
        reverse: bool,
        /// 重复变体（默认关闭）。
        #[arg(long, default_value_t = false)]
        double: bool,
        /// Leet 变体（默认关闭）。
        #[arg(long, default_value_t = false)]
        leet: bool,

        // —— combo / pattern / advanced 共用列表（逗号分隔）——
        /// 基础词列表，逗号分隔（combo / pattern / advanced）。
        #[arg(long, default_value = "")]
        words: String,
        /// 前缀列表，逗号分隔（combo）。
        #[arg(long, default_value = "")]
        prefixes: String,
        /// 后缀列表，逗号分隔（combo）。
        #[arg(long, default_value = "")]
        suffixes: String,

        // —— combo 组合选项开关（默认值对齐网页）——
        /// 仅基础词（combo，默认开启）。
        #[arg(long, default_value_t = true)]
        combo_base: bool,
        /// 前缀 + 基础词（combo，默认开启）。
        #[arg(long, default_value_t = true)]
        combo_prefix: bool,
        /// 基础词 + 后缀（combo，默认开启）。
        #[arg(long, default_value_t = true)]
        combo_suffix: bool,
        /// 前缀 + 基础词 + 后缀（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_both: bool,
        /// 基础词重复（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_double: bool,
        /// 反转变体（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_reverse: bool,
        /// 大写变体（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_upper: bool,
        /// 首字母大写（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_capitalize: bool,
        /// 两词组合（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_swap: bool,
        /// Leet 变体（combo，默认关闭）。
        #[arg(long, default_value_t = false)]
        combo_leet: bool,

        // —— pattern 模式 ——
        /// 模板列表，逗号分隔，如：%w123,%w%n（pattern）。
        #[arg(long, default_value = "")]
        patterns: String,
        /// 数字列表，逗号分隔（pattern）。
        #[arg(long, default_value = "")]
        numbers: String,
        /// 特殊字符列表，逗号分隔（pattern）。
        #[arg(long, default_value = "")]
        specials: String,
        /// 日期列表，逗号分隔（pattern）。
        #[arg(long, default_value = "")]
        dates: String,
        /// 日期区间起始年份（pattern %D，默认 1960）。
        #[arg(long)]
        birth_start: Option<usize>,
        /// 日期区间结束年份（pattern %D，默认 2014）。
        #[arg(long)]
        birth_end: Option<usize>,
        /// 数字区间起始值（pattern %R，默认 0）。
        #[arg(long)]
        num_start: Option<usize>,
        /// 数字区间结束值（pattern %R，默认 9999）。
        #[arg(long)]
        num_end: Option<usize>,
        /// 数字区间补零位宽（pattern %R，默认 4）。
        #[arg(long)]
        num_width: Option<usize>,

        // —— charset 模式 ——
        /// 字符集（charset）。
        #[arg(long, default_value = "abcdefghijklmnopqrstuvwxyz0123456789")]
        charset: String,
        /// 字符集模式下同一字符是否不重复。
        #[arg(long, default_value_t = true)]
        unique_chars: bool,
        /// 字符集结果按长度排序（charset，默认关闭）。
        #[arg(long, default_value_t = false)]
        charset_sort: bool,

        // —— advanced 模式 ——
        /// 追加数字，逗号分隔（advanced）。
        #[arg(long, default_value = "")]
        append_nums: String,
        /// 前置数字，逗号分隔（advanced）。
        #[arg(long, default_value = "")]
        prepend_nums: String,
        /// 追加特殊字符，逗号分隔（advanced）。
        #[arg(long, default_value = "")]
        append_specials: String,
        /// 前置特殊字符，逗号分隔（advanced）。
        #[arg(long, default_value = "")]
        prepend_specials: String,

        // —— advanced 规则配置开关（默认值对齐网页）——
        /// 首字母大写（advanced，默认开启）。
        #[arg(long, default_value_t = true)]
        adv_capitalize: bool,
        /// 全大写（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_uppercase: bool,
        /// 全小写（advanced，默认开启）。
        #[arg(long, default_value_t = true)]
        adv_lowercase: bool,
        /// 反转（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_reverse: bool,
        /// 重复（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_double: bool,
        /// Leet 替换（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_leet: bool,
        /// 追加数字（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_append_num: bool,
        /// 追加特殊字符（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_append_special: bool,
        /// 前置数字（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_prepend_num: bool,
        /// 前置特殊字符（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_prepend_special: bool,
        /// 字符轮转（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_rotate: bool,
        /// 键盘移位（advanced，默认关闭）。
        #[arg(long, default_value_t = false)]
        adv_shift: bool,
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
        Command::Gen {
            mode,
            format,
            output,
            min_length,
            max_length,
            max_combinations,
            chinese_name,
            hua_ming,
            xing,
            tuo_fen_ming,
            tuo_fen_tail_ming,
            ming_shou_zi_mu,
            gong_si_quan_chen,
            gong_si_jian_chen,
            gong_si_domain,
            name_jp,
            name_qp,
            ename,
            username,
            tel,
            qq,
            birth,
            extra_num,
            email,
            history_pass,
            wife_jp,
            wife_qp,
            upper,
            num_suffix,
            special,
            birth_combo,
            keyboard,
            reverse,
            double,
            leet,
            words,
            prefixes,
            suffixes,
            combo_base,
            combo_prefix,
            combo_suffix,
            combo_both,
            combo_double,
            combo_reverse,
            combo_upper,
            combo_capitalize,
            combo_swap,
            combo_leet,
            patterns,
            numbers,
            specials,
            dates,
            birth_start,
            birth_end,
            num_start,
            num_end,
            num_width,
            charset,
            unique_chars,
            charset_sort,
            append_nums,
            prepend_nums,
            append_specials,
            prepend_specials,
            adv_capitalize,
            adv_uppercase,
            adv_lowercase,
            adv_reverse,
            adv_double,
            adv_leet,
            adv_append_num,
            adv_append_special,
            adv_prepend_num,
            adv_prepend_special,
            adv_rotate,
            adv_shift,
        } => {
            let mut opts = GenOpts {
                min_len: min_length,
                max_len: max_length,
                max_combinations: max_combinations.unwrap_or(1_000_000),
                social: SocialInput {
                    chinese_name: chinese_name.unwrap_or_default(),
                    hua_ming: hua_ming.unwrap_or_default(),
                    xing: xing.unwrap_or_default(),
                    tuo_fen_ming: tuo_fen_ming.unwrap_or_default(),
                    tuo_fen_tail_ming: tuo_fen_tail_ming.unwrap_or_default(),
                    ming_shou_zi_mu: ming_shou_zi_mu.unwrap_or_default(),
                    gong_si_quan_chen: gong_si_quan_chen.unwrap_or_default(),
                    gong_si_jian_chen: gong_si_jian_chen.unwrap_or_default(),
                    gong_si_domain: gong_si_domain.unwrap_or_default(),
                    namejp: split_list(&name_jp),
                    nameqp: split_list(&name_qp),
                    ename: split_list(&ename),
                    username: split_list(&username),
                    tel: split_list(&tel),
                    qq: split_list(&qq),
                    birth: split_list(&birth),
                    extra_num: split_list(&extra_num),
                    email: split_list(&email),
                    history_pass: split_list(&history_pass),
                    wifejp: split_list(&wife_jp),
                    wifeqp: split_list(&wife_qp),
                },
                words: split_list(&words),
                prefixes: split_list(&prefixes),
                suffixes: split_list(&suffixes),
                patterns: split_list(&patterns),
                numbers: split_list(&numbers),
                specials: split_list(&specials),
                dates: split_list(&dates),
                birth_start,
                birth_end,
                num_start,
                num_end,
                num_width,
                charset,
                unique_chars,
                charset_sort,
                append_nums: split_list(&append_nums),
                prepend_nums: split_list(&prepend_nums),
                append_specials: split_list(&append_specials),
                prepend_specials: split_list(&prepend_specials),
                social_upper: upper,
                social_num_suffix: num_suffix,
                social_special: special,
                social_birth_combo: birth_combo,
                social_keyboard: keyboard,
                social_reverse: reverse,
                social_double: double,
                social_leet: leet,
                combo_base,
                combo_prefix,
                combo_suffix,
                combo_both,
                combo_double,
                combo_reverse,
                combo_upper,
                combo_capitalize,
                combo_swap,
                combo_leet,
                adv_capitalize,
                adv_uppercase,
                adv_lowercase,
                adv_reverse,
                adv_double,
                adv_leet,
                adv_append_num,
                adv_append_special,
                adv_prepend_num,
                adv_prepend_special,
                adv_rotate,
                adv_shift,
            };
            let mut mode = mode;
            let mut format = format;
            let mut output = output;
            report(
                wizard::guide(&mut opts, &mut mode, &mut format, &mut output)
                    .and_then(|_| cmd_gen(mode, format, output, opts)),
            )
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

/// 生成字典命令。
/// 空结果原因：返回 `Some(原因)` 表示缺少必要输入；`None` 表示输入正常，但候选被长度区间或数量上限过滤。
fn empty_reason(mode: GenMode, opts: &GenOpts) -> Option<&'static str> {
    match mode {
        GenMode::Combo | GenMode::Advanced if opts.words.is_empty() => {
            Some("基础词列表为空：请填写至少一个基础词（--words，或在向导“基础词”一项输入）。")
        }
        GenMode::Charset if opts.charset.is_empty() => {
            Some("字符集为空：请填写待枚举的字符（--charset，或在向导“字符集”一项输入）。")
        }
        GenMode::Pattern if opts.patterns.is_empty() => Some(
            "模板列表为空：请填写至少一个模板，如 %D（生日）、%R（递增数字）、%L%D（字母加生日）。",
        ),
        _ => None,
    }
}

fn cmd_gen(
    mode: String,
    format: String,
    output: String,
    opts: GenOpts,
) -> crate::error::WsttResult<i32> {
    let mode = GenMode::from_str(&mode)?;
    let format = GenFormat::from_str(&format)?;
    let passwords = gen::generate(mode, &opts)?;
    if passwords.is_empty() {
        match empty_reason(mode, &opts) {
            Some(reason) => println!("{reason}"),
            None => {
                let max = opts.max_len.map_or("不限".to_string(), |v| v.to_string());
                println!(
                    "未生成满足长度要求的口令：长度区间（{}~{max}）或数量上限把候选全部过滤，可放宽 --min-length / --max-length，或提高 --max-combinations。",
                    opts.min_len
                );
            }
        }
        return Ok(0);
    }
    let path = Path::new(&output);
    write_passwords(path, format, &passwords)?;
    println!(
        "字典生成完毕：共 {} 条口令，已写入 {output}",
        passwords.len()
    );
    Ok(0)
}

/// 去除单行文本中的换行/回车。
fn clean_line(value: &str) -> String {
    value.replace('\r', "\\r").replace('\n', "\\n")
}

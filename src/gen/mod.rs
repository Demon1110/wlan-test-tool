//! 弱口令字典生成器：多模式生成 + 多格式输出。
//!
//! 生成模式：社会工程学（social）、组合生成（combo）、字符集枚举（charset）、
//! 模板模式（pattern）、高级规则链（advanced）。
//! 输出格式：纯文本 txt、JSON 数组、CSV 单列。

mod advanced;
mod charset;
mod combo;
mod pattern;
mod social;
pub(crate) mod transform;

pub use pattern::placeholders;
pub use social::SocialInput;

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use crate::error::{WsttError, WsttResult};

/// 单次生成允许的最大候选数量，避免字符集 / 模板组合爆炸。
const MAX_COMBINATIONS: usize = 1_000_000;

/// 字典生成模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenMode {
    /// 社会工程学：个人 / 公司信息交叉拼接。
    Social,
    /// 组合生成：基础词 + 前缀 + 后缀。
    Combo,
    /// 字符集枚举：按字符集与长度范围暴力展开。
    Charset,
    /// 模板模式：占位符展开。
    Pattern,
    /// 高级规则链：基础词经规则变形后再加前后缀。
    Advanced,
}

impl FromStr for GenMode {
    type Err = WsttError;
    fn from_str(value: &str) -> WsttResult<Self> {
        match value.to_ascii_lowercase().as_str() {
            "social" => Ok(Self::Social),
            "combo" => Ok(Self::Combo),
            "charset" => Ok(Self::Charset),
            "pattern" => Ok(Self::Pattern),
            "advanced" => Ok(Self::Advanced),
            other => Err(WsttError::Other(format!("未知生成模式：{other}"))),
        }
    }
}

/// 输出文件格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenFormat {
    /// 每行一个密码（默认，可直接作为 test 密码本）。
    Txt,
    /// JSON 字符串数组。
    Json,
    /// CSV 单列，首行表头 `password`。
    Csv,
}

impl FromStr for GenFormat {
    type Err = WsttError;
    fn from_str(value: &str) -> WsttResult<Self> {
        match value.to_ascii_lowercase().as_str() {
            "txt" => Ok(Self::Txt),
            "json" => Ok(Self::Json),
            "csv" => Ok(Self::Csv),
            other => Err(WsttError::Other(format!("未知输出格式：{other}"))),
        }
    }
}

/// 生成参数：汇总各模式输入（未使用的字段保持为空）。
#[derive(Debug, Clone)]
pub struct GenOpts {
    /// 最短口令长度。
    pub min_len: usize,
    /// 最长口令长度（None 表示不限制）。
    pub max_len: Option<usize>,
    /// 单次生成允许的最大候选数量（charset / pattern 规模上限）。
    pub max_combinations: usize,

    /// 社会工程学个人 / 公司信息。
    pub social: SocialInput,

    /// 基础词列表（combo / pattern / advanced 共用）。
    pub words: Vec<String>,
    /// 前缀列表（combo）。
    pub prefixes: Vec<String>,
    /// 后缀列表（combo）。
    pub suffixes: Vec<String>,

    /// 模板列表（pattern）。
    pub patterns: Vec<String>,
    /// 数字列表（pattern）。
    pub numbers: Vec<String>,
    /// 特殊字符列表（pattern）。
    pub specials: Vec<String>,
    /// 日期列表（pattern）。
    pub dates: Vec<String>,

    /// 日期区间起始年份（pattern `%D`，默认 1960）。
    pub birth_start: Option<usize>,
    /// 日期区间结束年份（pattern `%D`，默认 2014）。
    pub birth_end: Option<usize>,
    /// 数字区间起始值（pattern `%R`，默认 0）。
    pub num_start: Option<usize>,
    /// 数字区间结束值（pattern `%R`，默认 9999）。
    pub num_end: Option<usize>,
    /// 数字区间补零位宽（pattern `%R`，默认 4）。
    pub num_width: Option<usize>,

    /// 字符集（charset）。
    pub charset: String,
    /// 字符集模式下是否要求字符不重复（charset）。
    pub unique_chars: bool,

    /// advanced：追加数字。
    pub append_nums: Vec<String>,
    /// advanced：前置数字。
    pub prepend_nums: Vec<String>,
    /// advanced：追加特殊字符。
    pub append_specials: Vec<String>,
    /// advanced：前置特殊字符。
    pub prepend_specials: Vec<String>,

    // —— social 生成选项开关（默认值对齐参考网页）——
    /// 大写变体：基础词全大写（默认开启）。
    pub social_upper: bool,
    /// 数字后缀：基础词拼接内置数字后缀（默认开启）。
    pub social_num_suffix: bool,
    /// 特殊字符：词前 / 后拼接内置特殊字符（默认开启）。
    pub social_special: bool,
    /// 生日组合：基础词与出生日期格式交叉拼接（默认开启）。
    pub social_birth_combo: bool,
    /// 键盘模式：收录内置键盘滑键序列（默认开启）。
    pub social_keyboard: bool,
    /// 反转变体：字符顺序反转（默认关闭）。
    pub social_reverse: bool,
    /// 重复变体：基础词自身重复一次（默认关闭）。
    pub social_double: bool,
    /// Leet 变体：按 Leet 映射替换（默认关闭）。
    pub social_leet: bool,

    // —— combo 组合选项开关（默认值对齐参考网页）——
    /// 仅基础词（默认开启）。
    pub combo_base: bool,
    /// 前缀 + 基础词（默认开启）。
    pub combo_prefix: bool,
    /// 基础词 + 后缀（默认开启）。
    pub combo_suffix: bool,
    /// 前缀 + 基础词 + 后缀（默认关闭）。
    pub combo_both: bool,
    /// 基础词重复（默认关闭）。
    pub combo_double: bool,
    /// 反转变体（默认关闭）。
    pub combo_reverse: bool,
    /// 大写变体（默认关闭）。
    pub combo_upper: bool,
    /// 首字母大写（默认关闭）。
    pub combo_capitalize: bool,
    /// 两词组合（默认关闭）。
    pub combo_swap: bool,
    /// Leet 变体（默认关闭）。
    pub combo_leet: bool,

    /// charset：按长度排序（默认关闭）。
    pub charset_sort: bool,

    // —— advanced 规则配置开关（默认值对齐参考网页）——
    /// 首字母大写（默认开启）。
    pub adv_capitalize: bool,
    /// 全大写（默认关闭）。
    pub adv_uppercase: bool,
    /// 全小写（默认开启）。
    pub adv_lowercase: bool,
    /// 反转（默认关闭）。
    pub adv_reverse: bool,
    /// 重复（默认关闭）。
    pub adv_double: bool,
    /// Leet 替换（默认关闭）。
    pub adv_leet: bool,
    /// 追加数字（默认关闭）。
    pub adv_append_num: bool,
    /// 追加特殊字符（默认关闭）。
    pub adv_append_special: bool,
    /// 前置数字（默认关闭）。
    pub adv_prepend_num: bool,
    /// 前置特殊字符（默认关闭）。
    pub adv_prepend_special: bool,
    /// 字符轮转（默认关闭）。
    pub adv_rotate: bool,
    /// 键盘移位（默认关闭）。
    pub adv_shift: bool,
}

impl Default for GenOpts {
    fn default() -> Self {
        Self {
            min_len: Default::default(),
            max_len: Default::default(),
            max_combinations: MAX_COMBINATIONS,
            social: Default::default(),
            words: Default::default(),
            prefixes: Default::default(),
            suffixes: Default::default(),
            patterns: Default::default(),
            numbers: Default::default(),
            specials: Default::default(),
            dates: Default::default(),
            birth_start: Default::default(),
            birth_end: Default::default(),
            num_start: Default::default(),
            num_end: Default::default(),
            num_width: Default::default(),
            charset: Default::default(),
            unique_chars: Default::default(),
            append_nums: Default::default(),
            prepend_nums: Default::default(),
            append_specials: Default::default(),
            prepend_specials: Default::default(),
            // 对齐网页默认：大写 / 数字后缀 / 特殊字符 / 生日组合 / 键盘模式开启，其余关闭。
            social_upper: true,
            social_num_suffix: true,
            social_special: true,
            social_birth_combo: true,
            social_keyboard: true,
            social_reverse: false,
            social_double: false,
            social_leet: false,
            // 对齐网页默认：仅基础词 / 前缀+词 / 词+后缀开启，其余关闭。
            combo_base: true,
            combo_prefix: true,
            combo_suffix: true,
            combo_both: false,
            combo_double: false,
            combo_reverse: false,
            combo_upper: false,
            combo_capitalize: false,
            combo_swap: false,
            combo_leet: false,
            charset_sort: false,
            // 对齐网页默认：首字母大写 / 全小写开启，其余关闭。
            adv_capitalize: true,
            adv_uppercase: false,
            adv_lowercase: true,
            adv_reverse: false,
            adv_double: false,
            adv_leet: false,
            adv_append_num: false,
            adv_append_special: false,
            adv_prepend_num: false,
            adv_prepend_special: false,
            adv_rotate: false,
            adv_shift: false,
        }
    }
}

/// 保序去重收集器，最终按长度区间过滤。
pub struct Collector {
    seen: HashSet<String>,
    passwords: Vec<String>,
    min_len: usize,
    max_len: Option<usize>,
}

impl Collector {
    pub fn new(min_len: usize, max_len: Option<usize>) -> Self {
        Self {
            seen: HashSet::new(),
            passwords: Vec::new(),
            min_len,
            max_len,
        }
    }

    /// 加入一个候选口令（自动去重、去空白）。
    pub fn add(&mut self, pwd: &str) {
        let pwd = pwd.trim();
        if pwd.is_empty() || !self.seen.insert(pwd.to_string()) {
            return;
        }
        self.passwords.push(pwd.to_string());
    }

    /// 批量加入。
    pub fn add_many(&mut self, items: &[String]) {
        for item in items {
            self.add(item);
        }
    }

    /// 收尾：按长度区间过滤并返回保序结果。
    pub fn finish(mut self) -> Vec<String> {
        self.passwords.retain(|pwd| {
            pwd.len() >= self.min_len && self.max_len.is_none_or(|max| pwd.len() <= max)
        });
        self.passwords
    }
}

/// 按模式分发生成，返回去重后的候选口令。
pub fn generate(mode: GenMode, opts: &GenOpts) -> WsttResult<Vec<String>> {
    let passwords = match mode {
        GenMode::Social => social::generate(opts),
        GenMode::Combo => combo::generate(opts),
        GenMode::Charset => charset::generate(opts)?,
        GenMode::Pattern => pattern::generate(opts),
        GenMode::Advanced => advanced::generate(opts),
    };
    Ok(passwords)
}

/// 按格式把候选口令渲染为文件内容。
pub fn render(format: GenFormat, passwords: &[String]) -> WsttResult<String> {
    match format {
        GenFormat::Txt => {
            let mut out = String::new();
            for pwd in passwords {
                out.push_str(pwd);
                out.push('\n');
            }
            Ok(out)
        }
        GenFormat::Json => {
            let json = serde_json::to_string(passwords).map_err(WsttError::Serde)?;
            Ok(format!("{json}\n"))
        }
        GenFormat::Csv => {
            let mut out = String::from("password\n");
            for pwd in passwords {
                out.push_str(&csv_escape(pwd));
                out.push('\n');
            }
            Ok(out)
        }
    }
}

/// CSV 字段转义：含逗号、引号、空白或换行时用双引号包裹，内部引号翻倍。
fn csv_escape(value: &str) -> String {
    let need_quote = value
        .chars()
        .any(|c| matches!(c, ',' | '"' | '\n' | '\r' | ' '));
    if need_quote {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// 按指定格式把候选口令写入文件。
pub fn write_passwords(path: &Path, format: GenFormat, passwords: &[String]) -> WsttResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let content = render(format, passwords)?;
    fs::write(path, content).map_err(WsttError::Io)?;
    Ok(())
}

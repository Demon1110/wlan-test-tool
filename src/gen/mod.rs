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
#[derive(Debug, Default, Clone)]
pub struct GenOpts {
    /// 最短口令长度。
    pub min_len: usize,
    /// 最长口令长度（None 表示不限制）。
    pub max_len: Option<usize>,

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn social_empty_input_generates_base_pool() {
        let opts = GenOpts {
            min_len: 6,
            ..Default::default()
        };
        let passwords = generate(GenMode::Social, &opts).unwrap();
        assert!(!passwords.is_empty());
        assert!(passwords.iter().all(|p| p.len() >= 6));
        let unique: HashSet<&String> = passwords.iter().collect();
        assert_eq!(unique.len(), passwords.len());
        assert!(passwords.contains(&"P@ssw0rd".to_string()));
    }

    #[test]
    fn social_personal_info_produces_variants() {
        let opts = GenOpts {
            min_len: 6,
            social: SocialInput {
                xing: "Wang".to_string(),
                tuo_fen_ming: "XiaoMing".to_string(),
                ming_shou_zi_mu: "xm".to_string(),
                gong_si_domain: "baidu.com".to_string(),
                gong_si_quan_chen: "baidu".to_string(),
                gong_si_jian_chen: "bd".to_string(),
                ..Default::default()
            },
            ..Default::default()
        };
        let passwords = generate(GenMode::Social, &opts).unwrap();
        assert!(passwords.contains(&"Wangxm".to_string()));
        assert!(passwords
            .iter()
            .any(|p| p.contains("baidu") && p.contains('@')));
        assert!(passwords.iter().all(|p| p.len() >= 6));
    }

    #[test]
    fn combo_builds_prefix_suffix_combinations() {
        let opts = GenOpts {
            min_len: 4,
            words: vec!["admin".to_string()],
            prefixes: vec!["My".to_string()],
            suffixes: vec!["123".to_string()],
            ..Default::default()
        };
        let passwords = generate(GenMode::Combo, &opts).unwrap();
        assert!(passwords.contains(&"admin".to_string()));
        assert!(passwords.contains(&"Myadmin".to_string()));
        assert!(passwords.contains(&"admin123".to_string()));
        assert!(passwords.contains(&"Myadmin123".to_string()));
    }

    #[test]
    fn charset_enumerates_all_combinations() {
        let opts = GenOpts {
            charset: "ab".to_string(),
            min_len: 1,
            max_len: Some(2),
            unique_chars: false,
            ..Default::default()
        };
        let passwords = generate(GenMode::Charset, &opts).unwrap();
        // 长度 1：a、b；长度 2：aa、ab、ba、bb，共 6 条。
        assert_eq!(passwords.len(), 6);
    }

    #[test]
    fn charset_unique_chars_no_repeat() {
        let opts = GenOpts {
            charset: "ab".to_string(),
            min_len: 2,
            max_len: Some(2),
            unique_chars: true,
            ..Default::default()
        };
        let passwords = generate(GenMode::Charset, &opts).unwrap();
        assert_eq!(passwords, vec!["ab".to_string(), "ba".to_string()]);
    }

    #[test]
    fn pattern_expands_placeholders() {
        let opts = GenOpts {
            min_len: 4,
            words: vec!["admin".to_string()],
            patterns: vec!["%w%n".to_string()],
            numbers: vec!["123".to_string()],
            ..Default::default()
        };
        let passwords = generate(GenMode::Pattern, &opts).unwrap();
        assert!(passwords.contains(&"admin123".to_string()));
    }

    #[test]
    fn advanced_appends_and_prepends() {
        let opts = GenOpts {
            min_len: 4,
            words: vec!["admin".to_string()],
            append_nums: vec!["123".to_string()],
            prepend_nums: vec!["9".to_string()],
            ..Default::default()
        };
        let passwords = generate(GenMode::Advanced, &opts).unwrap();
        assert!(passwords.contains(&"admin".to_string()));
        assert!(passwords.contains(&"admin123".to_string()));
        assert!(passwords.contains(&"9admin".to_string()));
    }

    #[test]
    fn render_txt_json_csv() {
        let passwords = vec!["abc".to_string(), "x,y".to_string()];
        assert_eq!(render(GenFormat::Txt, &passwords).unwrap(), "abc\nx,y\n");
        assert_eq!(
            render(GenFormat::Json, &passwords).unwrap(),
            "[\"abc\",\"x,y\"]\n"
        );
        let csv = render(GenFormat::Csv, &passwords).unwrap();
        assert!(csv.starts_with("password\n"));
        assert!(csv.contains("\"x,y\""));
    }
}

//! 模板模式：按占位符模板展开候选口令。

use super::{Collector, GenOpts};
use crate::gen::transform::{capitalize, list_or};
use std::collections::{HashMap, HashSet};

/// 模板中的词元：字面片段或占位符。
enum Token {
    Lit(String),
    Place(char),
}

const DEFAULT_WORDS: &[&str] = &["admin", "password", "root", "user", "test"];
const DEFAULT_NUMS: &[&str] = &["1", "12", "123", "520", "666", "888", "1314", "2024"];
const DEFAULT_SPECIALS: &[&str] = &["!", "@", "#", "$", "%", "^", "&", "*"];
const DEFAULT_DATES: &[&str] = &["1995", "2000", "0101", "2024"];
/// 模板列表留空时的默认模板（生日八位）。
const DEFAULT_PATTERNS: &[&str] = &["%D"];

/// `%D` 默认年份区间。
const DEFAULT_BIRTH_START: usize = 1960;
const DEFAULT_BIRTH_END: usize = 2014;
/// `%R` 默认数字区间与位宽。
const DEFAULT_NUM_START: usize = 0;
const DEFAULT_NUM_END: usize = 9999;
const DEFAULT_NUM_WIDTH: usize = 4;

/// 模板模式入口。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = if opts.words.is_empty() {
        DEFAULT_WORDS.iter().map(|s| s.to_string()).collect()
    } else {
        opts.words.clone()
    };

    // 模板列表留空时套用默认生日模板，避免向导回车后无任何产出。
    let patterns: Vec<String> = if opts.patterns.is_empty() {
        DEFAULT_PATTERNS.iter().map(|s| s.to_string()).collect()
    } else {
        opts.patterns.clone()
    };

    // 收集模板实际用到的占位符，区间类列表按需构建。
    let mut used: HashSet<char> = HashSet::new();
    for pattern in &patterns {
        for token in parse(pattern) {
            if let Token::Place(p) = token {
                used.insert(p);
            }
        }
    }
    let lists = build_lists(opts, &words, &used);

    let mut collector = Collector::new(opts.min_len, opts.max_len);
    for pattern in &patterns {
        let tokens = parse(pattern);
        if tokens.is_empty() {
            continue;
        }
        // 估算该模板的叉积规模，过大则跳过，防止组合爆炸。
        let mut estimate: usize = 1;
        for token in &tokens {
            if let Token::Place(p) = token {
                let len = lists.get(p).map(Vec::len).unwrap_or(0);
                estimate = estimate.saturating_mul(len.max(1));
            }
        }
        if estimate > opts.max_combinations {
            continue;
        }

        let mut results = Vec::new();
        expand(&tokens, 0, String::new(), &lists, &mut results);
        for result in results {
            collector.add(&result);
        }
    }
    collector.finish()
}

/// 提取模板列表中实际出现的占位符字符，供向导按需裁剪参数提问。
pub fn placeholders(patterns: &[String]) -> HashSet<char> {
    let mut used = HashSet::new();
    for pattern in patterns {
        for token in parse(pattern) {
            if let Token::Place(p) = token {
                used.insert(p);
            }
        }
    }
    used
}

/// 构建各占位符对应的取值列表；区间类列表仅在被使用时构建。
fn build_lists(
    opts: &GenOpts,
    words: &[String],
    used: &HashSet<char>,
) -> HashMap<char, Vec<String>> {
    let mut lists = HashMap::new();
    lists.insert('w', words.to_vec());
    lists.insert('W', words.iter().map(|w| capitalize(w)).collect());
    lists.insert('n', list_or(&opts.numbers, DEFAULT_NUMS));
    lists.insert('d', list_or(&opts.dates, DEFAULT_DATES));
    lists.insert('s', list_or(&opts.specials, DEFAULT_SPECIALS));
    lists.insert('N', (0..=9).map(|d| d.to_string()).collect());
    lists.insert('L', ('a'..='z').map(|c| c.to_string()).collect());
    lists.insert('A', ('A'..='Z').map(|c| c.to_string()).collect());

    if used.contains(&'D') {
        let start = opts.birth_start.unwrap_or(DEFAULT_BIRTH_START);
        let end = opts.birth_end.unwrap_or(DEFAULT_BIRTH_END);
        lists.insert('D', build_date_range(start, end));
    }
    if used.contains(&'R') {
        let start = opts.num_start.unwrap_or(DEFAULT_NUM_START);
        let end = opts.num_end.unwrap_or(DEFAULT_NUM_END);
        let width = opts.num_width.unwrap_or(DEFAULT_NUM_WIDTH);
        lists.insert('R', build_num_range(start, end, width));
    }
    lists
}

/// 是否闰年。
fn is_leap(year: usize) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// 某年某月的天数。
fn days_in_month(year: usize, month: usize) -> usize {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// 生成年份区间内的合法 `YYYYMMDD`，按年月日升序。
fn build_date_range(start: usize, end: usize) -> Vec<String> {
    let mut out = Vec::new();
    for year in start..=end {
        for month in 1..=12 {
            for day in 1..=days_in_month(year, month) {
                out.push(format!("{year:04}{month:02}{day:02}"));
            }
        }
    }
    out
}

/// 生成 `[start, end]` 补零到 `width` 位宽的递增数字序列。
fn build_num_range(start: usize, end: usize, width: usize) -> Vec<String> {
    (start..=end).map(|n| format!("{n:0width$}")).collect()
}

/// 解析模板字符串为词元序列。
fn parse(template: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let mut chars = template.chars().peekable();

    while let Some(c) = chars.next() {
        if c != '%' {
            buf.push(c);
            continue;
        }
        match chars.peek() {
            Some(&p) if matches!(p, 'w' | 'W' | 'n' | 'd' | 's' | 'N' | 'L' | 'A' | 'D' | 'R') => {
                if !buf.is_empty() {
                    tokens.push(Token::Lit(std::mem::take(&mut buf)));
                }
                chars.next();
                tokens.push(Token::Place(p));
            }
            Some('%') => {
                chars.next();
                buf.push('%');
            }
            _ => buf.push('%'),
        }
    }
    if !buf.is_empty() {
        tokens.push(Token::Lit(buf));
    }
    tokens
}

/// 递归展开词元序列的笛卡尔积。
fn expand(
    tokens: &[Token],
    index: usize,
    current: String,
    lists: &HashMap<char, Vec<String>>,
    out: &mut Vec<String>,
) {
    if index == tokens.len() {
        out.push(current);
        return;
    }
    match &tokens[index] {
        Token::Lit(text) => {
            let mut next = current;
            next.push_str(text);
            expand(tokens, index + 1, next, lists, out);
        }
        Token::Place(place) => {
            let Some(options) = lists.get(place) else {
                return;
            };
            if options.is_empty() {
                return;
            }
            for option in options {
                let mut next = current.clone();
                next.push_str(option);
                expand(tokens, index + 1, next, lists, out);
            }
        }
    }
}

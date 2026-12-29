//! 模板模式：按占位符模板展开候选口令。

use super::{Collector, GenOpts, MAX_COMBINATIONS};
use crate::gen::transform::{capitalize, list_or};
use std::collections::HashMap;

/// 模板中的词元：字面片段或占位符。
enum Token {
    Lit(String),
    Place(char),
}

const DEFAULT_WORDS: &[&str] = &["admin", "password", "root", "user", "test"];
const DEFAULT_NUMS: &[&str] = &["1", "12", "123", "520", "666", "888", "1314", "2024"];
const DEFAULT_SPECIALS: &[&str] = &["!", "@", "#", "$", "%", "^", "&", "*"];
const DEFAULT_DATES: &[&str] = &["1995", "2000", "0101", "2024"];

/// 模板模式入口。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = if opts.words.is_empty() {
        DEFAULT_WORDS.iter().map(|s| s.to_string()).collect()
    } else {
        opts.words.clone()
    };
    let lists = build_lists(opts, &words);

    let mut collector = Collector::new(opts.min_len, opts.max_len);
    for pattern in &opts.patterns {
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
        if estimate > MAX_COMBINATIONS {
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

/// 构建各占位符对应的取值列表。
fn build_lists(opts: &GenOpts, words: &[String]) -> HashMap<char, Vec<String>> {
    let mut lists = HashMap::new();
    lists.insert('w', words.to_vec());
    lists.insert('W', words.iter().map(|w| capitalize(w)).collect());
    lists.insert('n', list_or(&opts.numbers, DEFAULT_NUMS));
    lists.insert('d', list_or(&opts.dates, DEFAULT_DATES));
    lists.insert('s', list_or(&opts.specials, DEFAULT_SPECIALS));
    lists.insert('N', (0..=9).map(|d| d.to_string()).collect());
    lists.insert('L', ('a'..='z').map(|c| c.to_string()).collect());
    lists.insert('A', ('A'..='Z').map(|c| c.to_string()).collect());
    lists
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
            Some(&p) if matches!(p, 'w' | 'W' | 'n' | 'd' | 's' | 'N' | 'L' | 'A') => {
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

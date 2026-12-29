//! 单词基础变形工具：大小写、反转、重复、Leet 替换等。

use std::collections::HashSet;

/// 全大写。
pub fn uppercase(word: &str) -> String {
    word.to_uppercase()
}

/// 全小写。
pub fn lowercase(word: &str) -> String {
    word.to_lowercase()
}

/// 首字母大写、其余字母小写。
pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out = first.to_uppercase().collect::<String>();
            out.push_str(&chars.as_str().to_lowercase());
            out
        }
        None => String::new(),
    }
}

/// 字符顺序反转。
pub fn reverse(word: &str) -> String {
    word.chars().rev().collect()
}

/// 自身重复一次（word + word）。
pub fn double(word: &str) -> String {
    format!("{word}{word}")
}

/// Leet 替换映射（对齐参考字典生成器的 leetMap）。
const LEET: &[(char, &[char])] = &[
    ('a', &['4', '@']),
    ('e', &['3']),
    ('i', &['1', '!']),
    ('o', &['0']),
    ('s', &['5', '$']),
    ('t', &['7']),
    ('l', &['1']),
    ('b', &['8']),
    ('g', &['9']),
    ('c', &['(']),
];

/// 生成一个词的 Leet 变体（包含原词本身），保序去重。
pub fn leet(word: &str) -> Vec<String> {
    let mut results: Vec<String> = vec![word.to_string()];

    for (index, ch) in word.chars().enumerate() {
        let lower = ch.to_ascii_lowercase();
        let Some(reps) = LEET.iter().find(|(c, _)| *c == lower).map(|(_, r)| *r) else {
            continue;
        };

        let mut next: Vec<String> = Vec::with_capacity(results.len() * (1 + reps.len()));
        for existing in &results {
            next.push(existing.clone());
            for rep in reps {
                let mut buf = String::with_capacity(existing.len());
                for (j, c) in existing.chars().enumerate() {
                    buf.push(if j == index { *rep } else { c });
                }
                next.push(buf);
            }
        }
        results = next;
    }

    let mut seen = HashSet::new();
    results
        .into_iter()
        .filter(|s| seen.insert(s.clone()))
        .collect()
}

/// 逗号分隔字符串解析为非空列表，逐项去空白，并剥除首尾的 shell 引号残留。
pub fn split_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| {
            s.trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// 输入列表为空时回退到默认片段列表。
pub fn list_or(input: &[String], fallback: &[&str]) -> Vec<String> {
    if input.is_empty() {
        fallback.iter().map(|s| s.to_string()).collect()
    } else {
        input.to_vec()
    }
}

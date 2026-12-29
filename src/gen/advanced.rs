//! 高级规则链模式：基础词经规则变形后，再追加 / 前置数字与特殊字符。

use super::{Collector, GenOpts};
use crate::gen::transform::{capitalize, double, leet, list_or, lowercase, reverse, uppercase};
use std::collections::HashSet;

const DEFAULT_APPEND_NUMS: &[&str] = &[
    "1", "12", "123", "1234", "12345", "520", "1314", "666", "888", "2024",
];
const DEFAULT_PREPEND_NUMS: &[&str] = &["1", "12", "123", "520", "666"];
const DEFAULT_APPEND_SPECIALS: &[&str] = &["!", "@", "#", "$", "%", "@#", "!@"];
const DEFAULT_PREPEND_SPECIALS: &[&str] = &["!", "@", "#"];

/// 高级规则链入口。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = &opts.words;
    if words.is_empty() {
        return Vec::new();
    }

    // 基础词变形变体。
    let mut variants: Vec<String> = Vec::new();
    for word in words {
        variants.push(word.clone());
        variants.push(lowercase(word));
        variants.push(uppercase(word));
        variants.push(capitalize(word));
        variants.push(reverse(word));
        variants.push(double(word));
        for variant in leet(word) {
            variants.push(variant);
        }
    }

    // 保序去重。
    let mut seen = HashSet::new();
    let base: Vec<String> = variants
        .into_iter()
        .filter(|v| seen.insert(v.clone()))
        .collect();

    let append_nums = list_or(&opts.append_nums, DEFAULT_APPEND_NUMS);
    let prepend_nums = list_or(&opts.prepend_nums, DEFAULT_PREPEND_NUMS);
    let append_specials = list_or(&opts.append_specials, DEFAULT_APPEND_SPECIALS);
    let prepend_specials = list_or(&opts.prepend_specials, DEFAULT_PREPEND_SPECIALS);

    let mut collector = Collector::new(opts.min_len, opts.max_len);
    for variant in &base {
        collector.add(variant);
        for num in &append_nums {
            collector.add(&format!("{variant}{num}"));
        }
        for num in &prepend_nums {
            collector.add(&format!("{num}{variant}"));
        }
        for special in &append_specials {
            collector.add(&format!("{variant}{special}"));
        }
        for special in &prepend_specials {
            collector.add(&format!("{special}{variant}"));
        }
    }

    collector.finish()
}

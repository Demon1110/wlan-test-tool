//! 高级规则链模式：基础词按可配置规则链式变形，再追加 / 前置数字与特殊字符。

use super::{Collector, GenOpts};
use crate::gen::transform::{
    capitalize, double, leet, list_or, lowercase, reverse, rotate, shift, uppercase,
};
use std::collections::HashSet;

const DEFAULT_APPEND_NUMS: &[&str] = &[
    "1", "12", "123", "1234", "12345", "520", "1314", "666", "888", "2024",
];
const DEFAULT_PREPEND_NUMS: &[&str] = &["1", "12", "123", "520", "666"];
const DEFAULT_APPEND_SPECIALS: &[&str] = &["!", "@", "#", "$", "%", "@#", "!@"];
const DEFAULT_PREPEND_SPECIALS: &[&str] = &["!", "@", "#"];

/// 高级规则链入口：按 `adv_*` 开关依次应用变形与前后缀规则。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = &opts.words;
    if words.is_empty() {
        return Vec::new();
    }

    // 链式变形：每一步基于当前变体集合追加新变体。
    let mut current: Vec<String> = words.clone();

    if opts.adv_lowercase {
        let new: Vec<String> = current.iter().map(|w| lowercase(w)).collect();
        current.extend(new);
    }
    if opts.adv_uppercase {
        let new: Vec<String> = current.iter().map(|w| uppercase(w)).collect();
        current.extend(new);
    }
    if opts.adv_capitalize {
        let new: Vec<String> = current.iter().map(|w| capitalize(w)).collect();
        current.extend(new);
    }
    if opts.adv_reverse {
        let new: Vec<String> = current.iter().map(|w| reverse(w)).collect();
        current.extend(new);
    }
    if opts.adv_double {
        let new: Vec<String> = current.iter().map(|w| double(w)).collect();
        current.extend(new);
    }
    if opts.adv_leet {
        let mut new: Vec<String> = Vec::new();
        for w in &current {
            new.extend(leet(w));
        }
        current.extend(new);
    }
    if opts.adv_rotate {
        let mut new: Vec<String> = Vec::new();
        for w in &current {
            new.extend(rotate(w));
        }
        current.extend(new);
    }
    if opts.adv_shift {
        let new: Vec<String> = current.iter().map(|w| shift(w)).collect();
        current.extend(new);
    }

    // 保序去重。
    let mut seen = HashSet::new();
    let base: Vec<String> = current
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
        if opts.adv_append_num {
            for num in &append_nums {
                collector.add(&format!("{variant}{num}"));
            }
        }
        if opts.adv_prepend_num {
            for num in &prepend_nums {
                collector.add(&format!("{num}{variant}"));
            }
        }
        if opts.adv_append_special {
            for special in &append_specials {
                collector.add(&format!("{variant}{special}"));
            }
        }
        if opts.adv_prepend_special {
            for special in &prepend_specials {
                collector.add(&format!("{special}{variant}"));
            }
        }
    }

    collector.finish()
}

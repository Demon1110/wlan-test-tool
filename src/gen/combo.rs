//! 组合生成模式：基础词与前缀 / 后缀自由组合。

use super::{Collector, GenOpts};
use crate::gen::transform::{capitalize, double, leet, lowercase, reverse, uppercase};

/// 组合生成：基础词变体 + 前缀 + 后缀 + 两词组合。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = &opts.words;
    if words.is_empty() {
        return Vec::new();
    }
    let prefixes = &opts.prefixes;
    let suffixes = &opts.suffixes;
    let mut collector = Collector::new(opts.min_len, opts.max_len);

    // 基础词及其常见变体。
    for word in words {
        collector.add(word);
        collector.add(&uppercase(word));
        collector.add(&lowercase(word));
        collector.add(&capitalize(word));
        collector.add(&reverse(word));
        collector.add(&double(word));
        for variant in leet(word) {
            collector.add(&variant);
        }
    }

    // 前缀 + 基础词。
    if !prefixes.is_empty() {
        for prefix in prefixes {
            for word in words {
                collector.add(&format!("{prefix}{word}"));
                collector.add(&format!("{prefix}{}", uppercase(word)));
            }
        }
    }

    // 基础词 + 后缀。
    if !suffixes.is_empty() {
        for word in words {
            for suffix in suffixes {
                collector.add(&format!("{word}{suffix}"));
                collector.add(&format!("{}{suffix}", capitalize(word)));
            }
        }
    }

    // 前缀 + 基础词 + 后缀（截断规模防止组合爆炸）。
    if !prefixes.is_empty() && !suffixes.is_empty() {
        for prefix in prefixes.iter().take(10) {
            for word in words.iter().take(20) {
                for suffix in suffixes.iter().take(10) {
                    collector.add(&format!("{prefix}{word}{suffix}"));
                }
            }
        }
    }

    // 两词两两组合。
    let n = words.len().min(20);
    for i in 0..n {
        for j in 0..n {
            if i != j {
                collector.add(&format!("{}{}", words[i], words[j]));
            }
        }
    }

    collector.finish()
}

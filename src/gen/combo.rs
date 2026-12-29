//! 组合生成模式：基础词与前缀 / 后缀按可配置选项自由组合。

use super::{Collector, GenOpts};
use crate::gen::transform::{capitalize, double, leet, reverse, uppercase};

/// 组合生成：按 `combo_*` 开关选择基础词、前后缀组合与两词组合。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let words = &opts.words;
    if words.is_empty() {
        return Vec::new();
    }
    let prefixes = &opts.prefixes;
    let suffixes = &opts.suffixes;
    let mut collector = Collector::new(opts.min_len, opts.max_len);

    // 仅基础词及其变体。
    if opts.combo_base {
        for word in words {
            collector.add(word);
            if opts.combo_upper {
                collector.add(&uppercase(word));
            }
            if opts.combo_capitalize {
                collector.add(&capitalize(word));
            }
            if opts.combo_reverse {
                collector.add(&reverse(word));
            }
            if opts.combo_double {
                collector.add(&double(word));
            }
            if opts.combo_leet {
                for variant in leet(word) {
                    collector.add(&variant);
                }
            }
        }
    }

    // 前缀 + 基础词。
    if opts.combo_prefix && !prefixes.is_empty() {
        for prefix in prefixes {
            for word in words {
                collector.add(&format!("{prefix}{word}"));
                if opts.combo_upper {
                    collector.add(&format!("{prefix}{}", uppercase(word)));
                }
            }
        }
    }

    // 基础词 + 后缀。
    if opts.combo_suffix && !suffixes.is_empty() {
        for word in words {
            for suffix in suffixes {
                collector.add(&format!("{word}{suffix}"));
                if opts.combo_capitalize {
                    collector.add(&format!("{}{suffix}", capitalize(word)));
                }
            }
        }
    }

    // 前缀 + 基础词 + 后缀（截断规模防止组合爆炸）。
    if opts.combo_both && !prefixes.is_empty() && !suffixes.is_empty() {
        for prefix in prefixes.iter().take(5) {
            for word in words.iter().take(20) {
                for suffix in suffixes.iter().take(10) {
                    collector.add(&format!("{prefix}{word}{suffix}"));
                }
            }
        }
    }

    // 两词两两组合。
    if opts.combo_swap {
        let n = words.len().min(20);
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    collector.add(&format!("{}{}", words[i], words[j]));
                }
            }
        }
    }

    collector.finish()
}

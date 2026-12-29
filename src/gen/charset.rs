//! 字符集枚举模式：按字符集与长度范围暴力展开所有组合。

use super::{Collector, GenOpts};
use crate::error::{WsttError, WsttResult};

/// 字符集枚举。`unique_chars` 为 true 时同一字符不重复出现。
pub fn generate(opts: &GenOpts) -> WsttResult<Vec<String>> {
    let chars: Vec<char> = opts.charset.chars().collect();
    let n = chars.len();
    if n == 0 {
        return Ok(Vec::new());
    }

    let min = opts.min_len.max(1);
    let max = opts.max_len.unwrap_or(min).max(min);

    // 先估算组合规模，超出上限直接拒绝，避免枚举爆炸。
    let mut estimate: u128 = 0;
    for len in min..=max {
        estimate = estimate.saturating_add((n as u128).pow(len as u32));
    }
    if estimate > opts.max_combinations as u128 {
        return Err(WsttError::Other(format!(
            "字符集枚举预计 {estimate} 条，超过上限 {}，请缩小字符集或长度范围",
            opts.max_combinations
        )));
    }

    let mut collector = Collector::new(opts.min_len, opts.max_len);
    let mut current = String::new();
    enumerate(
        &chars,
        opts.unique_chars,
        min,
        max,
        0,
        &mut current,
        &mut collector,
    );
    let mut passwords = collector.finish();
    if opts.charset_sort {
        passwords.sort_by_key(|pwd| pwd.len());
    }
    Ok(passwords)
}

/// 递归展开长度区间内的所有组合。
fn enumerate(
    chars: &[char],
    unique: bool,
    min: usize,
    max: usize,
    depth: usize,
    current: &mut String,
    collector: &mut Collector,
) {
    if depth >= min {
        collector.add(current);
    }
    if depth >= max {
        return;
    }
    for &ch in chars {
        if unique && current.contains(ch) {
            continue;
        }
        current.push(ch);
        enumerate(chars, unique, min, max, depth + 1, current, collector);
        current.pop();
    }
}

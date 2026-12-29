//! 分步交互向导：按所选模式逐项引导确认参数与生成选项。
//!
//! 命令行已提供的值作为预填起点，交互提问时回车即保留当前值；
//! 非交互环境（stdin 关闭 / 读取失败）自动回退到当前值或默认值，不中断生成。

use crate::error::WsttResult;
use crate::gen::transform::split_list;
use crate::gen::{GenMode, GenOpts};
use dialoguer::{Confirm, Input, Select};
use std::collections::HashSet;
use std::str::FromStr;

/// 模式列表：(内部标识, 一句说明)。
const MODES: [(&str, &str); 5] = [
    (
        "social",
        "社会工程学：姓名、联系方式、生日等个人信息交叉拼接",
    ),
    ("combo", "组合生成：基础词与前缀、后缀、两词自由组合"),
    ("charset", "字符集枚举：按字符集与长度范围暴力展开"),
    (
        "pattern",
        "模板模式：按占位符模板展开（支持生日 / 数字区间）",
    ),
    ("advanced", "规则链：基础词经大小写、反转、Leet、轮转等变形"),
];

/// 输出格式列表：(内部标识, 说明)。
const FORMATS: [(&str, &str); 3] = [
    ("txt", "每行一个口令，可直接作为 test 密码本"),
    ("json", "JSON 字符串数组"),
    ("csv", "单列，首行表头 password"),
];

/// 进入分步向导，就地补全 `opts` 与模式 / 格式 / 输出路径。
pub fn guide(
    opts: &mut GenOpts,
    mode: &mut String,
    format: &mut String,
    output: &mut String,
) -> WsttResult<()> {
    *mode = select_mode(mode);
    *format = select_format(format);
    *output = ask_text(output, "输出文件路径", "字典写入位置，默认 passwords.txt");
    opts.min_len = ask_usize(opts.min_len, "最短口令长度", "短于该长度的口令不收录");
    opts.max_len = ask_max_len(opts.max_len);
    opts.max_combinations = ask_usize(
        opts.max_combinations,
        "候选数量上限",
        "charset / pattern 预计条数超过该值将拒绝或跳过",
    );

    let mode_enum = GenMode::from_str(mode)?;
    print_mode_hint(mode_enum);
    match mode_enum {
        GenMode::Social => guide_social(opts),
        GenMode::Combo => guide_combo(opts),
        GenMode::Charset => guide_charset(opts),
        GenMode::Pattern => guide_pattern(opts),
        GenMode::Advanced => guide_advanced(opts),
    }
    Ok(())
}

/// 选择生成模式。
fn select_mode(current: &str) -> String {
    let labels: Vec<String> = MODES
        .iter()
        .map(|(key, desc)| format!("{key} — {desc}"))
        .collect();
    let cur = MODES
        .iter()
        .position(|(key, _)| *key == current)
        .unwrap_or(0);
    let idx = Select::new()
        .with_prompt("第 1 步：选择生成模式")
        .items(&labels)
        .default(cur)
        .interact()
        .unwrap_or(cur);
    MODES[idx].0.to_string()
}

/// 进入模式参数提问前，先打印该模式的参考说明、占位符与典型示例。
fn print_mode_hint(mode: GenMode) {
    let (title, body): (&str, &[&str]) = match mode {
        GenMode::Social => (
            "social 社会工程学",
            &[
                "概述：按姓名、花名、拼音、联系方式、生日、伴侣等信息交叉拼接；留空的字段不参与拼接。",
                "可用字段：中文姓名、花名、姓 / 名拼音、姓名简拼 / 全拼、英文名、用户名、手机号、QQ、生日、特殊数字、邮箱前缀、历史密码、伴侣简拼 / 全拼。",
                "生成选项：大写、数字后缀、特殊字符、生日组合、键盘模式默认开启；反转、重复、Leet 默认关闭。",
                "示例：王小明 + 19950101 可组合出 xiaoming1995、XM520、xiaoming@1995 等。",
            ],
        ),
        GenMode::Combo => (
            "combo 组合生成",
            &[
                "概述：基础词与前缀、后缀自由组合，可叠加两词拼接与各类变体。",
                "拼接方式：基础词本身、前缀 + 词、词 + 后缀、前缀 + 词 + 后缀、基础词重复、两词两两拼接。",
                "变体：反转、全大写、首字母大写、Leet 替换。",
                "示例：基础词 admin、前缀 ab、后缀 123 → abadmin、admin123、abadmin123。",
            ],
        ),
        GenMode::Charset => (
            "charset 字符集枚举",
            &[
                "概述：在给定字符集内，按最短到最长长度暴力枚举所有组合。",
                "字符不重复：开启后同一字符在一条口令中只出现一次；可选择按口令长度升序排列。",
                "示例：字符集 abc、长度 2 → aa、ab、ac、ba、bb、bc、ca、cb、cc。",
            ],
        ),
        GenMode::Pattern => (
            "pattern 模板模式",
            &[
                "概述：按占位符模板做笛卡尔积展开；固定字符原样保留，占位符替换为对应取值列表。",
                "占位符：",
                "  %w 基础词原值            例：%w123 → admin123",
                "  %W 基础词首字母大写      例：%W123 → Admin123",
                "  %n 数字列表              例：%w%n → admin520",
                "  %d 日期列表              例：%w%d → admin1995",
                "  %s 特殊字符列表          例：%w%s → admin!",
                "  %N 数字 0-9              例：%w%N%N → admin12",
                "  %L 小写字母 a-z          例：%N%L%N → 1a2",
                "  %A 大写字母 A-Z          例：%A%N → A1",
                "  %D 年份区间合法生日 YYYYMMDD（含闰年 2/29）例：%D → 19600101",
                "  %R 数字区间补零递增      例：ab%Ryz → ab0001yz",
                "  %% 百分号本身            例：100%% → 100%",
                "示例：%D 纯生日；%L%D 字母加生日；ab%Ryz 前后缀加递增数字。",
            ],
        ),
        GenMode::Advanced => (
            "advanced 规则链",
            &[
                "概述：基础词依次经过规则链变形，再追加 / 前置数字与特殊字符。",
                "变形：首字母大写、全大写、全小写、反转、重复、Leet、字符轮转、键盘移位。",
                "前后缀：追加 / 前置数字列表，追加 / 前置特殊字符列表。",
                "示例：admin 经反转并追加 123 → nimda123。",
            ],
        ),
    };
    let bar = "────────────────────────────────────────";
    println!("\n{bar}");
    println!("【{title}】");
    for line in body {
        println!("  {line}");
    }
    println!("{bar}\n");
}

/// 选择输出格式。
fn select_format(current: &str) -> String {
    let labels: Vec<String> = FORMATS
        .iter()
        .map(|(key, desc)| format!("{key} — {desc}"))
        .collect();
    let cur = FORMATS
        .iter()
        .position(|(key, _)| *key == current)
        .unwrap_or(0);
    let idx = Select::new()
        .with_prompt("选择输出格式")
        .items(&labels)
        .default(cur)
        .interact()
        .unwrap_or(cur);
    FORMATS[idx].0.to_string()
}

/// 询问一段文本，回车保留当前值。
fn ask_text(current: &str, prompt: &str, desc: &str) -> String {
    Input::new()
        .with_prompt(format!("{prompt}（{desc}）"))
        .default(current.to_string())
        .allow_empty(true)
        .interact()
        .unwrap_or_else(|_| current.to_string())
}

/// 询问逗号分隔列表，回车保留当前值。
fn ask_list(current: &[String], prompt: &str, desc: &str) -> Vec<String> {
    let raw = ask_text(&current.join(","), prompt, desc);
    split_list(&raw)
}

/// 询问布尔开关，回车保留当前值。
fn ask_bool(current: bool, prompt: &str, desc: &str) -> bool {
    Confirm::new()
        .with_prompt(format!("{prompt}（{desc}）"))
        .default(current)
        .interact()
        .unwrap_or(current)
}

/// 询问正整数，回车保留当前值。
fn ask_usize(current: usize, prompt: &str, desc: &str) -> usize {
    Input::<usize>::new()
        .with_prompt(format!("{prompt}（{desc}）"))
        .default(current)
        .interact()
        .unwrap_or(current)
}

/// 询问可选上限：回车留空表示不限制。
fn ask_max_len(current: Option<usize>) -> Option<usize> {
    let default = current.map(|n| n.to_string()).unwrap_or_default();
    let raw = Input::<String>::new()
        .with_prompt("最长口令长度（回车 = 不限）")
        .default(default)
        .allow_empty(true)
        .interact()
        .unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() {
        None
    } else {
        raw.parse().ok().or(current)
    }
}

/// social 模式：个人 / 公司信息与生成选项。
fn guide_social(opts: &mut GenOpts) {
    let s = &mut opts.social;
    s.chinese_name = ask_text(&s.chinese_name, "中文姓名", "如：王小明，可留空");
    s.hua_ming = ask_text(&s.hua_ming, "公司花名", "如：adai，可留空");
    s.xing = ask_text(&s.xing, "姓（拼音）", "首字母大写，如：Wang");
    s.tuo_fen_ming = ask_text(&s.tuo_fen_ming, "驼峰命名的名", "如：XiaoMing");
    s.tuo_fen_tail_ming = ask_text(&s.tuo_fen_tail_ming, "名首字母大写形式", "如：Xiaoming");
    s.ming_shou_zi_mu = ask_text(&s.ming_shou_zi_mu, "名首字母", "如：xm");
    s.gong_si_quan_chen = ask_text(&s.gong_si_quan_chen, "公司名拼音全称", "如：qiangshengkeji");
    s.gong_si_jian_chen = ask_text(&s.gong_si_jian_chen, "公司名简拼", "如：qs");
    s.gong_si_domain = ask_text(&s.gong_si_domain, "公司主域名", "如：baidu.com");

    s.namejp = ask_list(&s.namejp, "姓名简拼", "逗号分隔，如：zs,zhangsan");
    s.nameqp = ask_list(&s.nameqp, "姓名全拼", "逗号分隔，如：zhangsan,lisi");
    s.ename = ask_list(&s.ename, "英文名", "逗号分隔");
    s.username = ask_list(&s.username, "用户名", "逗号分隔");
    s.tel = ask_list(&s.tel, "手机号", "逗号分隔");
    s.qq = ask_list(&s.qq, "QQ 号", "逗号分隔");
    s.birth = ask_list(&s.birth, "出生日期", "逗号分隔，如：19950101,1995-01-01");
    s.extra_num = ask_list(&s.extra_num, "特殊数字", "逗号分隔，如：520,1314,888");
    s.email = ask_list(&s.email, "邮箱前缀", "逗号分隔");
    s.history_pass = ask_list(&s.history_pass, "历史密码", "逗号分隔");
    s.wifejp = ask_list(&s.wifejp, "伴侣简拼", "逗号分隔");
    s.wifeqp = ask_list(&s.wifeqp, "伴侣全拼", "逗号分隔");

    opts.social_upper = ask_bool(opts.social_upper, "大写变体", "基础词转全大写 / 首字母大写");
    opts.social_num_suffix = ask_bool(opts.social_num_suffix, "数字后缀", "拼接内置数字后缀");
    opts.social_special = ask_bool(opts.social_special, "特殊字符", "词前 / 后拼接特殊字符");
    if !s.birth.is_empty() {
        opts.social_birth_combo = ask_bool(
            opts.social_birth_combo,
            "生日组合",
            "与出生日期格式交叉拼接",
        );
    }
    opts.social_keyboard = ask_bool(opts.social_keyboard, "键盘模式", "收录内置键盘滑键序列");
    opts.social_reverse = ask_bool(opts.social_reverse, "反转变体", "字符顺序反转");
    opts.social_double = ask_bool(opts.social_double, "重复变体", "基础词自身重复一次");
    opts.social_leet = ask_bool(opts.social_leet, "Leet 变体", "按 Leet 映射替换字母");
}

/// combo 模式：基础词 / 前后缀与组合选项。
fn guide_combo(opts: &mut GenOpts) {
    opts.words = ask_list(
        &opts.words,
        "基础词列表",
        "逗号分隔，如：admin,root,password",
    );
    opts.prefixes = ask_list(&opts.prefixes, "前缀列表", "逗号分隔，可留空");
    opts.suffixes = ask_list(&opts.suffixes, "后缀列表", "逗号分隔，可留空");

    let has_prefix = !opts.prefixes.is_empty();
    let has_suffix = !opts.suffixes.is_empty();

    opts.combo_base = ask_bool(opts.combo_base, "仅基础词", "收录基础词本身");
    opts.combo_double = ask_bool(opts.combo_double, "基础词重复", "基础词自身重复一次");
    opts.combo_reverse = ask_bool(opts.combo_reverse, "反转变体", "字符顺序反转");
    opts.combo_upper = ask_bool(opts.combo_upper, "大写变体", "全大写");
    opts.combo_capitalize = ask_bool(opts.combo_capitalize, "首字母大写", "首字母大写其余小写");
    opts.combo_swap = ask_bool(opts.combo_swap, "两词组合", "基础词两两拼接");
    opts.combo_leet = ask_bool(opts.combo_leet, "Leet 变体", "按 Leet 映射替换字母");

    // 前缀 / 后缀列表为空时，对应的组合方式不会产出，跳过对应开关询问。
    if has_prefix {
        opts.combo_prefix = ask_bool(opts.combo_prefix, "前缀 + 基础词", "前缀拼接基础词");
    }
    if has_suffix {
        opts.combo_suffix = ask_bool(opts.combo_suffix, "基础词 + 后缀", "基础词拼接后缀");
    }
    if has_prefix && has_suffix {
        opts.combo_both = ask_bool(opts.combo_both, "前缀 + 词 + 后缀", "三段一起拼接");
    }
}

/// charset 模式：字符集与生成选项。
fn guide_charset(opts: &mut GenOpts) {
    opts.charset = ask_text(
        &opts.charset,
        "字符集",
        "参与枚举的字符集合，如小写字母 + 数字",
    );
    opts.unique_chars = ask_bool(
        opts.unique_chars,
        "字符不重复",
        "同一字符在一条口令中只出现一次",
    );
    opts.charset_sort = ask_bool(opts.charset_sort, "按长度排序", "结果按口令长度升序排列");
}

/// pattern 模式：模板、取值列表与区间参数。
fn guide_pattern(opts: &mut GenOpts) {
    opts.patterns = ask_list(
        &opts.patterns,
        "模板列表",
        "逗号分隔，如：%D（生日）、%R（递增数字）、%L%D（字母加生日）；留空默认 %D",
    );

    // 按模板实际用到的占位符裁剪后续提问：未出现的占位符对应参数不再询问。
    let used: HashSet<char> = if opts.patterns.is_empty() {
        let mut s = HashSet::new();
        s.insert('D');
        s
    } else {
        crate::gen::placeholders(&opts.patterns)
    };

    if used.contains(&'w') || used.contains(&'W') {
        opts.words = ask_list(&opts.words, "基础词（%w）", "逗号分隔");
    }
    if used.contains(&'n') {
        opts.numbers = ask_list(&opts.numbers, "数字列表（%n）", "逗号分隔");
    }
    if used.contains(&'s') {
        opts.specials = ask_list(&opts.specials, "特殊字符（%s）", "逗号分隔");
    }
    if used.contains(&'d') {
        opts.dates = ask_list(&opts.dates, "日期列表（%d）", "逗号分隔");
    }
    if used.contains(&'D') {
        if let Some(v) = opts.birth_start {
            opts.birth_start = Some(ask_usize(v, "生日区间起始年份（%D）", "参与枚举的最早年份"));
        } else {
            opts.birth_start = Some(ask_usize(
                1960,
                "生日区间起始年份（%D）",
                "参与枚举的最早年份",
            ));
        }
        if let Some(v) = opts.birth_end {
            opts.birth_end = Some(ask_usize(v, "生日区间结束年份（%D）", "参与枚举的最晚年份"));
        } else {
            opts.birth_end = Some(ask_usize(
                2014,
                "生日区间结束年份（%D）",
                "参与枚举的最晚年份",
            ));
        }
    }
    if used.contains(&'R') {
        if let Some(v) = opts.num_start {
            opts.num_start = Some(ask_usize(v, "数字区间起始值（%R）", "递增序列起点"));
        } else {
            opts.num_start = Some(ask_usize(0, "数字区间起始值（%R）", "递增序列起点"));
        }
        if let Some(v) = opts.num_end {
            opts.num_end = Some(ask_usize(v, "数字区间结束值（%R）", "递增序列终点"));
        } else {
            opts.num_end = Some(ask_usize(9999, "数字区间结束值（%R）", "递增序列终点"));
        }
        if let Some(v) = opts.num_width {
            opts.num_width = Some(ask_usize(v, "数字区间补零位宽（%R）", "不足该宽度前补 0"));
        } else {
            opts.num_width = Some(ask_usize(4, "数字区间补零位宽（%R）", "不足该宽度前补 0"));
        }
    }
}

/// advanced 模式：基础词、前后缀列表与规则配置。
fn guide_advanced(opts: &mut GenOpts) {
    opts.words = ask_list(&opts.words, "基础词列表", "逗号分隔");

    opts.adv_capitalize = ask_bool(opts.adv_capitalize, "首字母大写", "首字母大写其余小写");
    opts.adv_uppercase = ask_bool(opts.adv_uppercase, "全大写", "整词转大写");
    opts.adv_lowercase = ask_bool(opts.adv_lowercase, "全小写", "整词转小写");
    opts.adv_reverse = ask_bool(opts.adv_reverse, "反转", "字符顺序反转");
    opts.adv_double = ask_bool(opts.adv_double, "重复", "自身重复一次");
    opts.adv_leet = ask_bool(opts.adv_leet, "Leet 替换", "按 Leet 映射替换字母");
    opts.adv_rotate = ask_bool(opts.adv_rotate, "字符轮转", "生成所有左循环移位");
    opts.adv_shift = ask_bool(opts.adv_shift, "键盘移位", "按键盘左邻键映射替换");

    // 前后缀由开关决定是否启用：开关开启后再询问对应列表，关闭则沿用内置默认。
    opts.adv_append_num = ask_bool(opts.adv_append_num, "追加数字", "词尾拼接数字列表");
    if opts.adv_append_num {
        opts.append_nums = ask_list(&opts.append_nums, "追加数字", "逗号分隔，拼到词尾");
    }
    opts.adv_prepend_num = ask_bool(opts.adv_prepend_num, "前置数字", "词首拼接数字列表");
    if opts.adv_prepend_num {
        opts.prepend_nums = ask_list(&opts.prepend_nums, "前置数字", "逗号分隔，拼到词首");
    }
    opts.adv_append_special = ask_bool(opts.adv_append_special, "追加特殊字符", "词尾拼接特殊字符");
    if opts.adv_append_special {
        opts.append_specials =
            ask_list(&opts.append_specials, "追加特殊字符", "逗号分隔，拼到词尾");
    }
    opts.adv_prepend_special =
        ask_bool(opts.adv_prepend_special, "前置特殊字符", "词首拼接特殊字符");
    if opts.adv_prepend_special {
        opts.prepend_specials =
            ask_list(&opts.prepend_specials, "前置特殊字符", "逗号分隔，拼到词首");
    }
}

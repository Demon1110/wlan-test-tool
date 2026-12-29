//! 社会工程学模式：基于个人 / 公司信息，按常见弱口令习惯交叉拼接。

use super::Collector;
use crate::gen::transform::{capitalize, double, leet, reverse, uppercase};
use crate::gen::GenOpts;

/// 数字弱口令片段。
const WEAK_NUM: &[&str] = &[
    "1", "2", "12", "11", "22", "000", "0000", "000000", "123", "1234", "123456", "123123", "111",
    "1111", "111111", "888", "8888", "888888", "520", "1314", "1999", "2000", "2016", "2018",
    "2019", "2020", "2021", "2022", "2023",
];

/// 字母弱口令片段。
const WEAK_STRING: &[&str] = &[
    "abc", "Abc", "ABC", "Aa", "abcd", "Abcd", "admin", "Admin", "pass", "Pass", "passwd",
    "Passwd", "password", "Password", "user", "test", "guest", "love", "super",
];

/// 内置常见弱口令组合。
const BASE_RESULT: &[&str] = &[
    "user",
    "admin",
    "test",
    "guest",
    "AaBbCc",
    "Abc123!@#",
    "@bcd1234",
    "abc123!@#",
    "Abc123!@#",
    "#EDC4rfv",
    "abcABC123",
    "ABCabc123",
    "1qaz!@#$",
    "QAZwsx123",
    "Pa$$w0rd",
    "P@ssw0rd",
    "P@$$word",
    "P@$$word123",
    "!QAZ2wsx",
    "!QAZ3edc",
    "2wsx#EDC",
    "1!qaz2@wsx",
    "1q2w3e4r",
    "1234abcd",
    "1234qwer",
    "1qaz!QAZ",
    "1qaz2wsx",
    "1qaz@WSX",
    "1qaz@WSX#EDC",
    "!q2w3e4r",
    "1234QWER",
    "QWER!@#$",
    "p@ssw0rd",
];

/// 数字后缀（对齐参考网页 numSuffixes）。
const NUM_SUFFIXES: &[&str] = &[
    "123", "1234", "12345", "123456", "1", "12", "21", "520", "1314", "521", "666", "888", "8888",
    "168", "007", "@123", "!123", "2017", "2018", "2019", "2020", "2021", "2022", "2023", "2024",
    "2025", "2026",
];

/// 特殊字符片段（对齐参考网页 specialChars）。
const SPECIAL_CHARS: &[&str] = &[
    "!", "@", "#", "$", "%", "^", "&", "*", "!!", "@@", "#!", "!@#", "!@", "@#",
];

/// 键盘滑键序列（对齐参考网页 keyboardPatterns）。
const KEYBOARD_PATTERNS: &[&str] = &[
    "qwerty", "qwer", "asdf", "asdfgh", "zxcv", "zxcvbn", "qazwsx", "123qwe", "qwe123", "asd123",
];

/// 内置常见弱口令（对齐参考网页 commonPasswords）。
const COMMON_PASSWORDS: &[&str] = &[
    "password", "admin", "root", "login", "pass", "test", "hello", "iloveyou", "love", "qwerty",
    "abc123", "letmein", "welcome", "master", "guest", "user", "123456", "111111", "000000",
    "666666", "888888",
];

/// 社会工程学采集到的个人 / 公司信息（空列表表示跳过该项）。
#[derive(Debug, Default, Clone)]
pub struct SocialInput {
    /// 中文名，如：王小明
    pub chinese_name: String,
    /// 花名小写，如：adai
    pub hua_ming: String,
    /// 姓（首字母大写拼音），如：Wang
    pub xing: String,
    /// 驼峰命名的名，如：XiaoMing
    pub tuo_fen_ming: String,
    /// 名首字母大写，如：Xiaoming
    pub tuo_fen_tail_ming: String,
    /// 名首字母，如：xm
    pub ming_shou_zi_mu: String,
    /// 公司名拼音全称，如：qiangshengkeji
    pub gong_si_quan_chen: String,
    /// 公司名简拼，如：qs
    pub gong_si_jian_chen: String,
    /// 公司主域名，如：baidu.com
    pub gong_si_domain: String,

    // —— 对齐参考网页的个人信息列表（逗号分隔，可填多个）——
    /// 姓名简拼，如：zs、zhangsan
    pub namejp: Vec<String>,
    /// 姓名全拼，如：zhangsan、lisi
    pub nameqp: Vec<String>,
    /// 英文名，如：jack、mike
    pub ename: Vec<String>,
    /// 用户名，如：admin、user123
    pub username: Vec<String>,
    /// 手机号，如：13812345678
    pub tel: Vec<String>,
    /// QQ 号，如：123456789
    pub qq: Vec<String>,
    /// 出生日期，如：19950101、1995-01-01
    pub birth: Vec<String>,
    /// 特殊数字，如：520、1314、888
    pub extra_num: Vec<String>,
    /// 邮箱前缀，如：zhangsan
    pub email: Vec<String>,
    /// 历史密码，如：oldpassword123
    pub history_pass: Vec<String>,
    /// 伴侣姓名简拼，如：lw、xiaohong
    pub wifejp: Vec<String>,
    /// 伴侣姓名全拼，如：lili、xiaoming
    pub wifeqp: Vec<String>,
}

/// 社会工程学生成器。
struct SocialGen {
    collector: Collector,
    /// 不带特殊字符的基础弱口令池（参与后续交叉拼接）。
    weak: Vec<String>,
    min_len: usize,
}

impl SocialGen {
    fn new(min_len: usize, max_len: Option<usize>) -> Self {
        Self {
            collector: Collector::new(min_len, max_len),
            weak: Vec::new(),
            min_len,
        }
    }

    fn add(&mut self, pwd: &str) {
        self.collector.add(pwd);
    }

    fn add_many(&mut self, items: &[String]) {
        self.collector.add_many(items);
    }
}

/// 社会工程学模式入口。
pub fn generate(opts: &GenOpts) -> Vec<String> {
    let input = &opts.social;
    let mut gen = SocialGen::new(opts.min_len, opts.max_len);

    // 1. 基础弱口令池：数字、字母片段及其常见后缀组合。
    let mut without_char: Vec<String> = Vec::new();
    for num in WEAK_NUM {
        without_char.push((*num).to_string());
    }
    for word in WEAK_STRING {
        without_char.push((*word).to_string());
    }

    for raw in &without_char {
        gen.weak.push(raw.clone());
        for suffix in ["!", ".", "#"] {
            gen.weak.push(format!("{raw}{suffix}"));
        }
    }

    // 2. 内置常见组合 + 长度达标的基础片段。
    for item in BASE_RESULT {
        gen.add(item);
    }
    for num in WEAK_NUM {
        if num.len() >= gen.min_len {
            gen.add(num);
        }
    }
    for word in WEAK_STRING {
        if word.len() >= gen.min_len {
            gen.add(word);
        }
    }
    // 字母 + 数字，中间用 @ / # 连接。
    for word in WEAK_STRING {
        for num in WEAK_NUM {
            gen.add(&format!("{word}@{num}"));
            gen.add(&format!("{word}#{num}"));
        }
    }
    // 叠加后缀后的弱口令，长度达标后收录。
    for raw in gen.weak.clone() {
        if raw.len() >= gen.min_len {
            gen.add(&raw);
        }
    }

    // 3. 派生用户名变体并逐一参与交叉拼接。
    for username in derive_usernames(input) {
        username_compare(&mut gen, &username, input);
    }

    // 4. 中文名与弱口令池组合。
    let weak_snapshot = gen.weak.clone();
    if !input.chinese_name.is_empty() {
        for w in &weak_snapshot {
            gen.add(&format!("{}{w}", input.chinese_name));
            gen.add(&format!("{}@{w}", input.chinese_name));
            gen.add(&format!("{}#{w}", input.chinese_name));
        }
    }

    // 5. 域名 / 公司全称 / 简拼与弱口令池组合。
    for w in &weak_snapshot {
        if !input.gong_si_domain.is_empty() {
            gen.add(&format!("{}{w}", input.gong_si_domain));
            gen.add(&format!("{}@{w}", input.gong_si_domain));
            gen.add(&format!("{}#{w}", input.gong_si_domain));
        }
        if !input.gong_si_quan_chen.is_empty() {
            let qc = input.gong_si_quan_chen.to_lowercase();
            gen.add(&format!("{qc}{w}"));
            gen.add(&format!("{qc}@{w}"));
            gen.add(&format!("{qc}#{w}"));
        }
        if !input.gong_si_jian_chen.is_empty() {
            let jc = input.gong_si_jian_chen.to_lowercase();
            let jc_upper = input.gong_si_jian_chen.to_uppercase();
            gen.add(&format!("{jc}{w}"));
            gen.add(&format!("{jc}@{w}"));
            gen.add(&format!("{jc}#{w}"));
            gen.add(&format!("{jc_upper}{w}"));
            gen.add(&format!("{jc_upper}@{w}"));
            gen.add(&format!("{jc_upper}#{w}"));
        }
    }

    // 6. 对齐参考网页的 SocialGen 流程（按生成选项开关控制）。
    run_web_social(&mut gen, opts, input);

    gen.collector.finish()
}

/// 追加去重后的非空片段。
fn push_unique(list: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if !value.is_empty() && !list.iter().any(|x| x == value) {
        list.push(value.to_string());
    }
}

/// 参考网页 SocialGen：按个人信息与生成选项开关拼接候选口令。
fn run_web_social(gen: &mut SocialGen, opts: &GenOpts, input: &SocialInput) {
    // 基础词集合：简拼 / 全拼 / 英文名 / 用户名 / 邮箱前缀 / 伴侣姓名。
    let mut names: Vec<String> = Vec::new();
    for list in [
        &input.namejp,
        &input.nameqp,
        &input.ename,
        &input.username,
        &input.email,
        &input.wifejp,
        &input.wifeqp,
    ] {
        for v in list {
            push_unique(&mut names, v);
        }
    }

    // 数字集合：特殊数字、QQ、手机号（含尾 4/6 位）、出生日期格式。
    let mut numbers: Vec<String> = Vec::new();
    for v in &input.extra_num {
        push_unique(&mut numbers, v);
    }
    for v in &input.qq {
        push_unique(&mut numbers, v);
    }
    for phone in &input.tel {
        push_unique(&mut numbers, phone);
        if phone.len() >= 11 {
            push_unique(&mut numbers, &phone[phone.len() - 4..]);
            push_unique(&mut numbers, &phone[phone.len() - 6..]);
        }
    }
    for date in &input.birth {
        for df in parse_date_formats(date) {
            push_unique(&mut numbers, &df);
        }
    }

    // 基础词变体。
    for word in &names {
        gen.add(word);
        if opts.social_upper {
            gen.add(&uppercase(word));
            gen.add(&capitalize(word));
        }
        if opts.social_reverse {
            gen.add(&reverse(word));
        }
        if opts.social_double {
            gen.add(&double(word));
        }
        if opts.social_leet {
            for variant in leet(word) {
                gen.add(&variant);
            }
        }
    }

    // 历史密码。
    for p in &input.history_pass {
        gen.add(p);
        if opts.social_upper {
            gen.add(&uppercase(p));
        }
    }

    // 常用弱口令。
    for common in COMMON_PASSWORDS {
        gen.add(common);
        if opts.social_upper {
            gen.add(&uppercase(common));
        }
    }

    // 键盘模式。
    if opts.social_keyboard {
        for pattern in KEYBOARD_PATTERNS {
            gen.add(pattern);
            if opts.social_upper {
                gen.add(&uppercase(pattern));
            }
        }
    }

    // 数字后缀。
    if opts.social_num_suffix {
        for word in &names {
            for suffix in NUM_SUFFIXES {
                gen.add(&format!("{word}{suffix}"));
                if opts.social_upper {
                    gen.add(&format!("{}{suffix}", capitalize(word)));
                }
            }
        }
    }

    // 特殊字符前后缀。
    if opts.social_special {
        for word in &names {
            for ch in SPECIAL_CHARS {
                gen.add(&format!("{word}{ch}"));
                gen.add(&format!("{ch}{word}"));
            }
        }
    }

    // 基础词 + 数字组合。
    for word in &names {
        for number in &numbers {
            gen.add(&format!("{word}{number}"));
            gen.add(&format!("{number}{word}"));
            gen.add(&format!("{word}@{number}"));
            gen.add(&format!("{word}_{number}"));
        }
    }

    // 生日组合。
    if opts.social_birth_combo {
        for date in &input.birth {
            for df in parse_date_formats(date) {
                for word in &names {
                    gen.add(&format!("{word}{df}"));
                    gen.add(&format!("{df}{word}"));
                }
            }
        }
    }

    // 伴侣组合。
    let husbands: Vec<&String> = input.namejp.iter().chain(&input.nameqp).collect();
    let wives: Vec<&String> = input.wifejp.iter().chain(&input.wifeqp).collect();
    for h in &husbands {
        for w in &wives {
            gen.add(&format!("{h}{w}"));
            gen.add(&format!("{w}{h}"));
            gen.add(&format!("{h}1314{w}"));
            gen.add(&format!("{h}520{w}"));
        }
    }
}

/// 解析出生日期为多种数字格式（对齐参考网页 parseDateFormats）。
fn parse_date_formats(date: &str) -> Vec<String> {
    let cleaned: String = date
        .chars()
        .filter(|c| !matches!(c, '-' | '/' | '.'))
        .collect();
    let mut formats: Vec<String> = Vec::new();
    let mut push = |f: String| {
        if !f.is_empty() && !formats.iter().any(|x| x == &f) {
            formats.push(f);
        }
    };

    push(cleaned.clone());
    if cleaned.len() == 8 {
        let y = &cleaned[0..4];
        let m = &cleaned[4..6];
        let d = &cleaned[6..8];
        let y2 = &y[2..4];
        push(y.to_string());
        push(format!("{y}{m}"));
        push(format!("{m}{d}"));
        push(format!("{d}{m}"));
        push(format!("{y2}{m}{d}"));
        push(format!("{m}{d}{y2}"));
    } else if cleaned.len() == 6 {
        push(cleaned[2..].to_string());
    }
    formats
}

/// 用户名与域名 / 公司名 / 简拼 / 数字 / 弱口令的交叉拼接。
fn username_compare(gen: &mut SocialGen, username: &str, input: &SocialInput) {
    if username.is_empty() {
        return;
    }

    // 域名分支。
    if !input.gong_si_domain.is_empty() {
        let domain = &input.gong_si_domain;
        if domain.len() >= gen.min_len {
            gen.add(domain);
        }
        let domain_pairs = [
            format!("{domain}@{username}"),
            format!("{domain}#{username}"),
            format!("{domain}#{username}!"),
            format!("{domain}@{username}!"),
            format!("{domain}@{username}#"),
            format!("{username}@{domain}"),
            format!("{username}#{domain}"),
            format!("{username}@{domain}!"),
            format!("{username}@{domain}#"),
            format!("{username}#{domain}!"),
        ];
        gen.add_many(&domain_pairs);

        let domain_str = domain.split('.').next().unwrap_or(domain);
        let domain_str_pairs = [
            format!("{domain_str}@{username}"),
            format!("{domain_str}@{username}!"),
            format!("{domain_str}@{username}."),
            format!("{domain_str}@{username}#"),
            format!("{domain_str}#{username}"),
            format!("{domain_str}#{username}!"),
            format!("{domain_str}#{username}."),
            format!("{username}#{domain_str}"),
            format!("{username}#{domain_str}!"),
            format!("{username}#{domain_str}."),
            format!("{username}@{domain_str}"),
            format!("{username}@{domain_str}!"),
            format!("{username}@{domain_str}."),
            format!("{username}@{domain_str}#"),
        ];
        gen.add_many(&domain_str_pairs);

        for num in WEAK_NUM {
            let num_pairs = [
                format!("{domain_str}@{username}{num}"),
                format!("{domain_str}@{username}{num}!"),
                format!("{domain_str}@{username}{num}."),
                format!("{domain_str}@{username}{num}#"),
                format!("{domain_str}#{username}{num}"),
                format!("{domain_str}#{username}{num}!"),
                format!("{domain_str}#{username}{num}."),
                format!("{username}@{domain_str}{num}"),
                format!("{username}@{domain_str}{num}!"),
                format!("{username}@{domain_str}{num}."),
                format!("{username}@{domain_str}{num}#"),
                format!("{username}#{domain_str}{num}"),
                format!("{username}#{domain_str}{num}!"),
                format!("{username}#{domain_str}{num}."),
            ];
            gen.add_many(&num_pairs);
        }
    }

    // 公司拼音全称分支。
    if !input.gong_si_quan_chen.is_empty() {
        let qc = &input.gong_si_quan_chen;
        if qc.len() >= gen.min_len {
            gen.add(qc);
        }
        let qc_pairs = [
            format!("{qc}@{username}"),
            format!("{qc}#{username}"),
            format!("{qc}#{username}!"),
            format!("{qc}@{username}!"),
            format!("{qc}@{username}#"),
            format!("{username}@{qc}"),
            format!("{username}#{qc}"),
            format!("{username}@{qc}!"),
            format!("{username}@{qc}#"),
            format!("{username}#{qc}!"),
        ];
        gen.add_many(&qc_pairs);

        for num in WEAK_NUM {
            let num_pairs = [
                format!("{qc}@{username}{num}"),
                format!("{qc}@{username}{num}!"),
                format!("{qc}@{username}{num}."),
                format!("{qc}@{username}{num}#"),
                format!("{qc}#{username}{num}"),
                format!("{qc}#{username}{num}!"),
                format!("{qc}#{username}{num}."),
                format!("{username}@{qc}{num}"),
                format!("{username}@{qc}{num}!"),
                format!("{username}@{qc}{num}."),
                format!("{username}@{qc}{num}#"),
                format!("{username}#{qc}{num}"),
                format!("{username}#{qc}{num}!"),
                format!("{username}#{qc}{num}."),
            ];
            gen.add_many(&num_pairs);
        }
    }

    // 公司简拼分支。
    if !input.gong_si_jian_chen.is_empty() {
        let jc = &input.gong_si_jian_chen;
        if jc.len() >= gen.min_len {
            gen.add(jc);
        }
        let jc_pairs = [
            format!("{jc}@{username}"),
            format!("{jc}#{username}"),
            format!("{jc}#{username}!"),
            format!("{jc}@{username}!"),
            format!("{jc}@{username}#"),
        ];
        gen.add_many(&jc_pairs);

        if !input.gong_si_quan_chen.is_empty() {
            let qc = &input.gong_si_quan_chen;
            let jc_qc_pairs = [
                format!("{jc}@{qc}"),
                format!("{jc}#{qc}"),
                format!("{jc}@{qc}!"),
                format!("{jc}@{qc}#"),
                format!("{jc}#{qc}!"),
            ];
            gen.add_many(&jc_qc_pairs);
        }

        for num in WEAK_NUM {
            let num_pairs = [
                format!("{jc}@{username}{num}"),
                format!("{jc}@{username}{num}!"),
                format!("{jc}@{username}{num}."),
                format!("{jc}@{username}{num}#"),
                format!("{jc}#{username}{num}"),
                format!("{jc}#{username}{num}!"),
                format!("{jc}#{username}{num}."),
                format!("{username}@{jc}{num}"),
                format!("{username}@{jc}{num}!"),
                format!("{username}@{jc}{num}."),
                format!("{username}@{jc}{num}#"),
                format!("{username}#{jc}{num}"),
                format!("{username}#{jc}{num}!"),
                format!("{username}#{jc}{num}."),
            ];
            gen.add_many(&num_pairs);
        }
    }

    // 名字 + 数字及其后缀。
    for num in WEAK_NUM {
        gen.add(&format!("{username}{num}"));
        gen.add(&format!("{username}{num}."));
        gen.add(&format!("{username}{num}!"));
        gen.add(&format!("{username}{num}#"));
    }

    // 名字 + @/# + 弱口令。
    if username.len() >= gen.min_len {
        gen.add(username);
    }
    for w in &gen.weak.clone() {
        gen.add(&format!("{username}@{w}"));
        gen.add(&format!("{username}#{w}"));
    }
}

/// 由采集信息派生用户名变体（对齐 Go 版 main 中的各拼接变量）。
fn derive_usernames(input: &SocialInput) -> Vec<String> {
    let mut usernames: Vec<String> = Vec::new();
    if input.xing.is_empty() {
        return usernames;
    }

    let xing_first = input.xing.chars().next().unwrap_or_default();
    let xing_first_lower = xing_first.to_lowercase().to_string();
    let xing_first_upper = xing_first.to_uppercase().to_string();

    if !input.ming_shou_zi_mu.is_empty() {
        usernames.push(format!("{}{}", input.xing, input.ming_shou_zi_mu));
        usernames.push(format!("{}{}", input.xing, input.ming_shou_zi_mu).to_lowercase());
        let jian_pin = format!("{}{}", xing_first_lower, input.ming_shou_zi_mu);
        usernames.push(jian_pin.clone());
        usernames.push(jian_pin.to_uppercase());
    }

    if !input.tuo_fen_ming.is_empty() {
        usernames.push(format!("{}{}", input.xing, input.tuo_fen_ming).to_lowercase());
        usernames.push(format!("{}{}", input.xing, input.tuo_fen_ming));
        usernames.push(format!(
            "{}{}",
            xing_first_upper,
            input.tuo_fen_ming.to_lowercase()
        ));
        usernames.push(format!(
            "{}{}",
            xing_first_lower,
            input.tuo_fen_ming.to_lowercase()
        ));
    }

    if !input.tuo_fen_tail_ming.is_empty() {
        usernames.push(format!("{}{}", input.xing, input.tuo_fen_tail_ming).to_lowercase());
        usernames.push(format!("{}{}", input.xing, input.tuo_fen_tail_ming));
        usernames.push(format!(
            "{}{}",
            xing_first_upper,
            input.tuo_fen_tail_ming.to_lowercase()
        ));
        usernames.push(format!(
            "{}{}",
            xing_first_lower,
            input.tuo_fen_tail_ming.to_lowercase()
        ));
    }

    if !input.hua_ming.is_empty() {
        usernames.push(input.hua_ming.to_lowercase());
    }

    usernames
}

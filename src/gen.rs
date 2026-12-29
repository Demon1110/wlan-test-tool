//! 弱口令字典生成器。
//!
//! 拼接规则参考 Go 版字典生成器：基础数字/字母弱口令片段两两组合，
//! 叠加 @ # ! . 等后缀，再结合用户名变体、公司名/域名做交叉拼接，
//! 最终去重并按最短长度过滤。

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::error::{WsttError, WsttResult};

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

/// 交互采集到的个人 / 公司信息（空字符串表示跳过该项）。
#[derive(Debug, Default, Clone)]
pub struct GenInput {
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
}

/// 字典生成器：保序去重收集候选口令。
pub struct Generator {
    seen: HashSet<String>,
    passwords: Vec<String>,
    /// 不带特殊字符的基础弱口令池（参与后续交叉拼接）。
    weak: Vec<String>,
    min_len: usize,
}

impl Generator {
    fn new(min_len: usize) -> Self {
        Self {
            seen: HashSet::new(),
            passwords: Vec::new(),
            weak: Vec::new(),
            min_len,
        }
    }

    /// 加入一个候选口令（自动去重）。
    fn add(&mut self, pwd: &str) {
        let pwd = pwd.trim();
        if pwd.is_empty() || !self.seen.insert(pwd.to_string()) {
            return;
        }
        self.passwords.push(pwd.to_string());
    }

    /// 批量加入。
    fn add_many(&mut self, items: &[String]) {
        for item in items {
            self.add(item);
        }
    }

    /// 生成全部候选口令，按最短长度过滤。
    pub fn build(input: &GenInput, min_len: usize) -> Vec<String> {
        let mut gen = Self::new(min_len);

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
            if num.len() >= min_len {
                gen.add(num);
            }
        }
        for word in WEAK_STRING {
            if word.len() >= min_len {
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
            if raw.len() >= min_len {
                gen.add(&raw);
            }
        }

        // 3. 派生用户名变体并逐一参与交叉拼接。
        for username in derive_usernames(input) {
            gen.username_compare(&username, input);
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

        gen.passwords.retain(|pwd| pwd.len() >= min_len);
        gen.passwords
    }

    /// 用户名与域名 / 公司名 / 简拼 / 数字 / 弱口令的交叉拼接。
    fn username_compare(&mut self, username: &str, input: &GenInput) {
        if username.is_empty() {
            return;
        }

        // 域名分支。
        if !input.gong_si_domain.is_empty() {
            let domain = &input.gong_si_domain;
            if domain.len() >= self.min_len {
                self.add(domain);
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
            self.add_many(&domain_pairs);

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
            self.add_many(&domain_str_pairs);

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
                self.add_many(&num_pairs);
            }
        }

        // 公司拼音全称分支。
        if !input.gong_si_quan_chen.is_empty() {
            let qc = &input.gong_si_quan_chen;
            if qc.len() >= self.min_len {
                self.add(qc);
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
            self.add_many(&qc_pairs);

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
                self.add_many(&num_pairs);
            }
        }

        // 公司简拼分支。
        if !input.gong_si_jian_chen.is_empty() {
            let jc = &input.gong_si_jian_chen;
            if jc.len() >= self.min_len {
                self.add(jc);
            }
            let jc_pairs = [
                format!("{jc}@{username}"),
                format!("{jc}#{username}"),
                format!("{jc}#{username}!"),
                format!("{jc}@{username}!"),
                format!("{jc}@{username}#"),
            ];
            self.add_many(&jc_pairs);

            if !input.gong_si_quan_chen.is_empty() {
                let qc = &input.gong_si_quan_chen;
                let jc_qc_pairs = [
                    format!("{jc}@{qc}"),
                    format!("{jc}#{qc}"),
                    format!("{jc}@{qc}!"),
                    format!("{jc}@{qc}#"),
                    format!("{jc}#{qc}!"),
                ];
                self.add_many(&jc_qc_pairs);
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
                self.add_many(&num_pairs);
            }
        }

        // 名字 + 数字及其后缀。
        for num in WEAK_NUM {
            self.add(&format!("{username}{num}"));
            self.add(&format!("{username}{num}."));
            self.add(&format!("{username}{num}!"));
            self.add(&format!("{username}{num}#"));
        }

        // 名字 + @/# + 弱口令。
        if username.len() >= self.min_len {
            self.add(username);
        }
        for w in &self.weak.clone() {
            self.add(&format!("{username}@{w}"));
            self.add(&format!("{username}#{w}"));
        }
    }
}

/// 由采集信息派生用户名变体（对齐 Go 版 main 中的各拼接变量）。
fn derive_usernames(input: &GenInput) -> Vec<String> {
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

/// 将生成的口令写入文本文件，每行一个。
pub fn write_passwords(path: &Path, passwords: &[String]) -> WsttResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut content = String::new();
    for pwd in passwords {
        content.push_str(pwd);
        content.push('\n');
    }
    fs::write(path, content).map_err(WsttError::Io)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_generates_base_pool() {
        let passwords = Generator::build(&GenInput::default(), 6);
        assert!(!passwords.is_empty());
        // 全部满足最短长度且无重复。
        assert!(passwords.iter().all(|p| p.len() >= 6));
        let unique: HashSet<&String> = passwords.iter().collect();
        assert_eq!(unique.len(), passwords.len());
        // 内置常见组合应被收录。
        assert!(passwords.contains(&"P@ssw0rd".to_string()));
    }

    #[test]
    fn personal_info_produces_variants() {
        let input = GenInput {
            xing: "Wang".to_string(),
            tuo_fen_ming: "XiaoMing".to_string(),
            ming_shou_zi_mu: "xm".to_string(),
            gong_si_domain: "baidu.com".to_string(),
            gong_si_quan_chen: "baidu".to_string(),
            gong_si_jian_chen: "bd".to_string(),
            ..Default::default()
        };
        let passwords = Generator::build(&input, 6);
        // 姓全拼 + 名首字母（Wangxm）。
        assert!(passwords.contains(&"Wangxm".to_string()));
        // 派生用户名与域名的 @ 拼接产物。
        assert!(passwords
            .iter()
            .any(|p| p.contains("baidu") && p.contains('@')));
        assert!(passwords.iter().all(|p| p.len() >= 6));
        let unique: HashSet<&String> = passwords.iter().collect();
        assert_eq!(unique.len(), passwords.len());
    }

    #[test]
    fn write_passwords_one_per_line() {
        let dir = std::env::temp_dir().join("wstt-gen-test");
        let path = dir.join("passwords.txt");
        let passwords = vec!["abc123".to_string(), "P@ssw0rd".to_string()];
        write_passwords(&path, &passwords).unwrap();
        let content = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines, vec!["abc123", "P@ssw0rd"]);
        let _ = fs::remove_dir_all(&dir);
    }
}

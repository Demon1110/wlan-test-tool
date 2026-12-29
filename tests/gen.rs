//! 集成测试：字典生成器各模式与输出格式。

use std::collections::HashSet;

use wlan_test_tool::gen::{generate, render, GenFormat, GenMode, GenOpts, SocialInput};

#[test]
fn social_empty_input_generates_base_pool() {
    let opts = GenOpts {
        min_len: 6,
        ..Default::default()
    };
    let passwords = generate(GenMode::Social, &opts).unwrap();
    assert!(!passwords.is_empty());
    assert!(passwords.iter().all(|p| p.len() >= 6));
    let unique: HashSet<&String> = passwords.iter().collect();
    assert_eq!(unique.len(), passwords.len());
    assert!(passwords.contains(&"P@ssw0rd".to_string()));
}

#[test]
fn social_personal_info_produces_variants() {
    let opts = GenOpts {
        min_len: 6,
        social: SocialInput {
            xing: "Wang".to_string(),
            tuo_fen_ming: "XiaoMing".to_string(),
            ming_shou_zi_mu: "xm".to_string(),
            gong_si_domain: "baidu.com".to_string(),
            gong_si_quan_chen: "baidu".to_string(),
            gong_si_jian_chen: "bd".to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    let passwords = generate(GenMode::Social, &opts).unwrap();
    assert!(passwords.contains(&"Wangxm".to_string()));
    assert!(passwords
        .iter()
        .any(|p| p.contains("baidu") && p.contains('@')));
    assert!(passwords.iter().all(|p| p.len() >= 6));
}

#[test]
fn social_web_basic_combinations() {
    let opts = GenOpts {
        min_len: 3,
        social: SocialInput {
            nameqp: vec!["admin".to_string()],
            username: vec!["root".to_string()],
            ..Default::default()
        },
        ..Default::default()
    };
    let passwords = generate(GenMode::Social, &opts).unwrap();
    // 基础词
    assert!(passwords.contains(&"admin".to_string()));
    assert!(passwords.contains(&"root".to_string()));
    // 大写变体（默认开启）
    assert!(passwords.contains(&"ADMIN".to_string()));
    // 数字后缀（默认开启）
    assert!(passwords.iter().any(|p| p == "admin123"));
    // 特殊字符（默认开启）
    assert!(passwords.iter().any(|p| p == "admin!"));
    // 键盘模式（默认开启）
    assert!(passwords.contains(&"qwerty".to_string()));
}

#[test]
fn social_web_birth_and_partner() {
    let opts = GenOpts {
        min_len: 3,
        social: SocialInput {
            namejp: vec!["zs".to_string()],
            wifejp: vec!["lw".to_string()],
            birth: vec!["19950101".to_string()],
            ..Default::default()
        },
        ..Default::default()
    };
    let passwords = generate(GenMode::Social, &opts).unwrap();
    // 伴侣组合
    assert!(passwords.contains(&"zslw".to_string()));
    assert!(passwords.contains(&"lwzs".to_string()));
    assert!(passwords.contains(&"zs1314lw".to_string()));
    // 生日组合
    assert!(passwords.contains(&"zs19950101".to_string()));
    assert!(passwords.contains(&"19950101zs".to_string()));
}

#[test]
fn social_leet_switch_controlled() {
    let off = GenOpts {
        min_len: 3,
        social: SocialInput {
            ename: vec!["admin".to_string()],
            ..Default::default()
        },
        ..Default::default()
    };
    let p_off = generate(GenMode::Social, &off).unwrap();
    // Leet 默认关闭，不应出现替换变体。
    assert!(!p_off.iter().any(|p| p == "@dm1n" || p == "4dm1n"));

    let mut on = off.clone();
    on.social_leet = true;
    let p_on = generate(GenMode::Social, &on).unwrap();
    assert!(p_on.iter().any(|p| p == "@dm1n" || p == "4dm1n"));
}

#[test]
fn combo_builds_prefix_suffix_combinations() {
    let opts = GenOpts {
        min_len: 4,
        words: vec!["admin".to_string()],
        prefixes: vec!["My".to_string()],
        suffixes: vec!["123".to_string()],
        ..Default::default()
    };
    let passwords = generate(GenMode::Combo, &opts).unwrap();
    assert!(passwords.contains(&"admin".to_string()));
    assert!(passwords.contains(&"Myadmin".to_string()));
    assert!(passwords.contains(&"admin123".to_string()));
    assert!(passwords.contains(&"Myadmin123".to_string()));
}

#[test]
fn charset_enumerates_all_combinations() {
    let opts = GenOpts {
        charset: "ab".to_string(),
        min_len: 1,
        max_len: Some(2),
        unique_chars: false,
        ..Default::default()
    };
    let passwords = generate(GenMode::Charset, &opts).unwrap();
    // 长度 1：a、b；长度 2：aa、ab、ba、bb，共 6 条。
    assert_eq!(passwords.len(), 6);
}

#[test]
fn charset_unique_chars_no_repeat() {
    let opts = GenOpts {
        charset: "ab".to_string(),
        min_len: 2,
        max_len: Some(2),
        unique_chars: true,
        ..Default::default()
    };
    let passwords = generate(GenMode::Charset, &opts).unwrap();
    assert_eq!(passwords, vec!["ab".to_string(), "ba".to_string()]);
}

#[test]
fn pattern_expands_placeholders() {
    let opts = GenOpts {
        min_len: 4,
        words: vec!["admin".to_string()],
        patterns: vec!["%w%n".to_string()],
        numbers: vec!["123".to_string()],
        ..Default::default()
    };
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(passwords.contains(&"admin123".to_string()));
}

#[test]
fn advanced_appends_and_prepends() {
    let opts = GenOpts {
        min_len: 4,
        words: vec!["admin".to_string()],
        append_nums: vec!["123".to_string()],
        prepend_nums: vec!["9".to_string()],
        ..Default::default()
    };
    let passwords = generate(GenMode::Advanced, &opts).unwrap();
    assert!(passwords.contains(&"admin".to_string()));
    assert!(passwords.contains(&"admin123".to_string()));
    assert!(passwords.contains(&"9admin".to_string()));
}

#[test]
fn render_txt_json_csv() {
    let passwords = vec!["abc".to_string(), "x,y".to_string()];
    assert_eq!(render(GenFormat::Txt, &passwords).unwrap(), "abc\nx,y\n");
    assert_eq!(
        render(GenFormat::Json, &passwords).unwrap(),
        "[\"abc\",\"x,y\"]\n"
    );
    let csv = render(GenFormat::Csv, &passwords).unwrap();
    assert!(csv.starts_with("password\n"));
    assert!(csv.contains("\"x,y\""));
}

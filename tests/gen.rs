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

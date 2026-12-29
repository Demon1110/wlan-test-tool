//! 集成测试：字典生成器各模式与输出格式。

use std::collections::HashSet;

use wlan_test_tool::gen::{
    generate, placeholders, render, GenFormat, GenMode, GenOpts, SocialInput,
};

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
        combo_both: true,
        ..Default::default()
    };
    let passwords = generate(GenMode::Combo, &opts).unwrap();
    assert!(passwords.contains(&"admin".to_string()));
    assert!(passwords.contains(&"Myadmin".to_string()));
    assert!(passwords.contains(&"admin123".to_string()));
    assert!(passwords.contains(&"Myadmin123".to_string()));
}

#[test]
fn combo_switches_controlled() {
    let words = vec!["admin".to_string(), "root".to_string()];

    // 默认关闭：不产生大写 / 首字母大写 / 反转 / Leet / 两词组合。
    let off = GenOpts {
        min_len: 3,
        words: words.clone(),
        ..Default::default()
    };
    let p_off = generate(GenMode::Combo, &off).unwrap();
    assert!(!p_off.contains(&"ADMIN".to_string()));
    assert!(!p_off.contains(&"Admin".to_string()));
    assert!(!p_off.contains(&"nimda".to_string()));
    assert!(!p_off.contains(&"adminroot".to_string()));

    // 开启对应开关后变体出现。
    let on = GenOpts {
        min_len: 3,
        words,
        combo_upper: true,
        combo_capitalize: true,
        combo_reverse: true,
        combo_leet: true,
        combo_swap: true,
        ..Default::default()
    };
    let p_on = generate(GenMode::Combo, &on).unwrap();
    assert!(p_on.contains(&"ADMIN".to_string()));
    assert!(p_on.contains(&"Admin".to_string()));
    assert!(p_on.contains(&"nimda".to_string()));
    assert!(p_on.contains(&"adminroot".to_string()));
    assert!(p_on.iter().any(|p| p == "@dm1n" || p == "4dm1n"));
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
fn charset_sort_by_length() {
    let opts = GenOpts {
        charset: "ab".to_string(),
        min_len: 1,
        max_len: Some(2),
        unique_chars: false,
        charset_sort: true,
        ..Default::default()
    };
    let passwords = generate(GenMode::Charset, &opts).unwrap();
    // 排序后长度 1 的两条在前，长度 2 的四条在后。
    assert_eq!(passwords[0].len(), 1);
    assert_eq!(passwords[1].len(), 1);
    assert!(passwords[2..].iter().all(|p| p.len() == 2));
}

#[test]
fn charset_respects_custom_limit() {
    let opts = GenOpts {
        charset: "abc".to_string(),
        min_len: 1,
        max_len: Some(1),
        max_combinations: 2,
        ..Default::default()
    };
    // 估算 3 条 > 自定义上限 2，应报错。
    assert!(generate(GenMode::Charset, &opts).is_err());
}

#[test]
fn placeholders_extract_used_tokens() {
    let set: HashSet<char> = placeholders(&["%D".to_string()]);
    assert_eq!(set, HashSet::from(['D']));

    let set: HashSet<char> = placeholders(&["%L%D".to_string()]);
    assert_eq!(set, HashSet::from(['L', 'D']));

    let set: HashSet<char> = placeholders(&["%w%n".to_string(), "%R".to_string()]);
    assert_eq!(set, HashSet::from(['w', 'n', 'R']));

    // %% 是百分号转义，不视为占位符。
    let set: HashSet<char> = placeholders(&["100%%".to_string()]);
    assert!(set.is_empty());
}

#[test]
fn pattern_default_template_is_date_range() {
    // 模板列表留空时套用默认 %D 生日模板，仍应产出八位生日口令。
    let opts = GenOpts::default();
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(!passwords.is_empty());
    assert!(passwords
        .iter()
        .all(|p| p.len() == 8 && p.chars().all(|c| c.is_ascii_digit())));
}

#[test]
fn pattern_respects_custom_limit() {
    let opts = GenOpts {
        min_len: 2,
        patterns: vec!["%N%N".to_string()],
        max_combinations: 10,
        ..Default::default()
    };
    // 估算 100 条 > 自定义上限 10，模板被跳过，结果为空。
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(passwords.is_empty());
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
fn pattern_date_range_includes_leap_day() {
    let opts = GenOpts {
        min_len: 8,
        patterns: vec!["%D".to_string()],
        birth_start: Some(1960),
        birth_end: Some(1961),
        ..Default::default()
    };
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(passwords.contains(&"19600101".to_string()));
    assert!(passwords.contains(&"19600229".to_string())); // 闰年 2/29
    assert!(passwords.contains(&"19601231".to_string()));
    assert!(!passwords.contains(&"19600230".to_string()));
    assert!(!passwords.contains(&"19610229".to_string())); // 平年无 2/29
}

#[test]
fn pattern_num_range_padded_increasing() {
    let opts = GenOpts {
        min_len: 1,
        patterns: vec!["%R".to_string()],
        num_start: Some(0),
        num_end: Some(5),
        num_width: Some(2),
        ..Default::default()
    };
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert_eq!(passwords[0], "00");
    assert_eq!(passwords[1], "01");
    assert!(passwords.contains(&"05".to_string()));
}

#[test]
fn pattern_letter_plus_date() {
    let opts = GenOpts {
        min_len: 9,
        patterns: vec!["%L%D".to_string()],
        birth_start: Some(1960),
        birth_end: Some(1960),
        ..Default::default()
    };
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(passwords.contains(&"a19600101".to_string()));
}

#[test]
fn pattern_num_range_with_literal_prefix_suffix() {
    let opts = GenOpts {
        min_len: 5,
        patterns: vec!["ab%Ryz".to_string()],
        num_start: Some(1),
        num_end: Some(3),
        num_width: Some(2),
        ..Default::default()
    };
    let passwords = generate(GenMode::Pattern, &opts).unwrap();
    assert!(passwords.contains(&"ab01yz".to_string()));
    assert!(passwords.contains(&"ab03yz".to_string()));
}

#[test]
fn advanced_appends_and_prepends() {
    let opts = GenOpts {
        min_len: 4,
        words: vec!["admin".to_string()],
        append_nums: vec!["123".to_string()],
        prepend_nums: vec!["9".to_string()],
        adv_append_num: true,
        adv_prepend_num: true,
        ..Default::default()
    };
    let passwords = generate(GenMode::Advanced, &opts).unwrap();
    assert!(passwords.contains(&"admin".to_string()));
    assert!(passwords.contains(&"admin123".to_string()));
    assert!(passwords.contains(&"9admin".to_string()));
}

#[test]
fn advanced_rotate_and_shift() {
    let opts = GenOpts {
        min_len: 1,
        words: vec!["abc".to_string()],
        adv_rotate: true,
        adv_shift: true,
        ..Default::default()
    };
    let passwords = generate(GenMode::Advanced, &opts).unwrap();
    // 字符轮转：bca、cab。
    assert!(passwords.contains(&"bca".to_string()));
    assert!(passwords.contains(&"cab".to_string()));
    // 键盘移位：a→q、b→g、c→d。
    assert!(passwords.contains(&"qgd".to_string()));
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

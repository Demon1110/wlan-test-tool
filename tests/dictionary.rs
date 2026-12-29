//! 集成测试：密码本与 JSON 字典加载。

use std::path::PathBuf;

use wlan_test_tool::dictionary::{load_json_dict, load_text_passwords};

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(name);
    path
}

#[test]
fn text_passwords_skip_blank_and_comments() {
    let path = temp_path("wstt-pwd-example.txt");
    std::fs::write(
        &path,
        "# 注释行\n\n12345678\n  \npassword\n# 另一行注释\nabc12345\n",
    )
    .unwrap();
    let passwords = load_text_passwords(&path).unwrap();
    assert_eq!(passwords, vec!["12345678", "password", "abc12345"]);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn text_passwords_prune_length_and_dedup() {
    let path = temp_path("wstt-pwd-prune.txt");
    // 短于 8 位、长于 63 位、重复项均被过滤。
    let long = "a".repeat(64);
    std::fs::write(
        &path,
        format!("123456\npassword1\npassword1\n{long}\nabcdefgh\n"),
    )
    .unwrap();
    let passwords = load_text_passwords(&path).unwrap();
    assert_eq!(passwords, vec!["password1", "abcdefgh"]);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn json_dict_filters_by_ssid() {
    let path = temp_path("wstt-docs/dict-example.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"[
          { "ssid": "Foo", "pwd": "foo123456" },
          { "ssid": "Bar", "pwd": "bar456789" }
        ]"#,
    )
    .unwrap();
    let passwords = load_json_dict(&path, "Foo").unwrap();
    assert_eq!(passwords, vec!["foo123456"]);
    let _ = std::fs::remove_file(&path);
}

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
fn json_dict_filters_by_ssid() {
    let path = temp_path("wstt-docs/dict-example.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"[
          { "ssid": "Foo", "pwd": "foo123" },
          { "ssid": "Bar", "pwd": "bar456" }
        ]"#,
    )
    .unwrap();
    let passwords = load_json_dict(&path, "Foo").unwrap();
    assert_eq!(passwords, vec!["foo123"]);
    let _ = std::fs::remove_file(&path);
}

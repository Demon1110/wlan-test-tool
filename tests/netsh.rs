//! 集成测试：Windows netsh 输出解析与配置文件 XML 生成。

use wlan_test_tool::backend::netsh::{build_profile_xml, parse_interfaces, parse_networks};
use wlan_test_tool::model::{IfaceStatus, SecurityType};

#[test]
fn parse_interfaces_sample() {
    let output = "There is 1 interface on the system:\n\n    Name                   : WLAN\n    Description            : Intel(R) Wi-Fi 6 AX201\n    GUID                   : df867a2b-6cc4-4604-a796-a8d4bd803f60\n    State                  : disconnected\n";
    let ifaces = parse_interfaces(output);
    assert_eq!(ifaces.len(), 1);
    assert_eq!(ifaces[0].name, "WLAN");
    assert_eq!(ifaces[0].description, "Intel(R) Wi-Fi 6 AX201");
    assert_eq!(ifaces[0].state, IfaceStatus::Disconnected);
}

#[test]
fn parse_interfaces_chinese_keys() {
    let output = "There is 1 interface on the system:\n\n    名称                   : WLAN\n    描述            : Intel AX201\n    GUID                   : df867a2b\n    状态                  : 已连接\n";
    let ifaces = parse_interfaces(output);
    assert_eq!(ifaces.len(), 1);
    assert_eq!(ifaces[0].name, "WLAN");
    assert_eq!(ifaces[0].description, "Intel AX201");
    assert_eq!(ifaces[0].state, IfaceStatus::Connected);
}

#[test]
fn parse_networks_sample() {
    let output = "Interface name : WLAN\nThere are 2 networks currently visible.\n\nSSID 1 : Foo\n    Network type            : Infrastructure\n    Authentication          : WPA2-Personal\n    Encryption              : CCMP\n    BSSID 1                 : aa:bb:cc:dd:ee:ff\n         Signal             : 89%\n         Channel            : 11\n\nSSID 2 : \n    Network type            : Infrastructure\n    Authentication          : Open\n    Encryption              : None\n";
    let networks = parse_networks(output);
    assert_eq!(networks.len(), 1);
    let net = &networks[0];
    assert_eq!(net.ssid, "Foo");
    assert_eq!(net.bssid, "aa:bb:cc:dd:ee:ff");
    assert_eq!(net.security, Some(SecurityType::Wpa2Psk));
    assert_eq!(net.signal, 89);
    assert_eq!(net.channel, 11);
}

#[test]
fn profile_xml_escapes_special_chars() {
    let xml = build_profile_xml("Foo&Bar", SecurityType::Wpa2Psk, "p@ss\"w<rd>");
    assert!(xml.contains("<name>Foo&amp;Bar</name>"));
    assert!(xml.contains("p@ss&quot;w&lt;rd&gt;"));
    assert!(xml.contains("<authentication>WPA2PSK</authentication>"));
    assert!(xml.contains("<encryption>AES</encryption>"));
    assert!(xml.contains("<connectionMode>manual</connectionMode>"));
}

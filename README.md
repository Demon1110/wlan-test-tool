# 无线网络安全测试工具（Rust 版）

## 免责声明以及使用忠告

> **本项目所涉及的技术、思路和工具仅供学习交流以及合法合规的安全技术研究，任何人不得将其用于非法用途和盈利，不得将其用于非授权渗透测试，否则后果自行承担，与本项目无关。使用本项目前请先阅读相关法律法规。**

### 何为合法、合规的使用场景

本工具代码、工具及思想，**仅限于以下合规场景**：

- **学术研究与安全教学**：在受控的实验室或课堂环境中，学习无线网络安全原理。
- **已授权的渗透测试**：在已获得目标系统所有者明确书面授权的前提下，用于安全评估与漏洞验证。
- **个人设备安全测试**：仅限用于测试你个人完全拥有并控制的网络设备（如自家路由器）。

任何超出上述范围的用途，均可构成违法行为。

## 项目介绍

本项目是参考 Python 版 [wlan-sec-test-tool](https://github.com/baihengaead/wlan-sec-test-tool) 用 Rust 重写的命令行版本，通过自定义密码本对目标 Wi-Fi 进行连接测试，判断其是否存在弱口令或其它安全风险。

支持测试 WPA、WPAPSK、WPA2、WPA2PSK、WPA3、WPA3SAE、OPEN 安全协议。

> **再次强调，本工具仅限用于已授权的渗透测试，或无线网络安全技术学习使用，任何人不得将其用于非法用途！**

## 功能对照

| 功能 | 说明 |
| ---- | ---- |
| `interfaces` | 列出本机无线网卡 |
| `scan` | 扫描附近 Wi-Fi，展示 SSID / BSSID / 安全类型 |
| `test` | 依次用 JSON 字典与文本密码本尝试连接目标 Wi-Fi |
| `shell` | 长驻 CLI 会话，支持逐条输入命令 |
| `gen` | 字典生成：social / combo / charset / pattern / advanced 五种模式，支持 txt / json / csv 输出 |
| 密码本 | 纯文本 txt，每行一个密码 |
| 密码字典 | `docs/dict/pwdict.json`，按 SSID 匹配密码 |
| 日志 | 自动写入 `log/wifi_test_log_YYYYMMDD.txt` |

## 开发环境

- Rust stable（项目内通过 [mise](https://mise.jdx.dev/) 锁定工具链版本，见 `mise.toml`）
- 首次进入项目后执行：

```powershell
mise install
```

之后可使用 mise 运行任务：

```powershell
mise run build      # cargo build
mise run test       # cargo test --locked
mise run check      # cargo fmt --check + clippy（-D warnings）
mise run release    # cargo build --release（先跑测试）
mise run package    # 打包完整发布包到 dist/（release 二进制 + README + LICENSE + docs）
```

也可以直接使用 `mise exec -- cargo build`。

## 测试流程

按以下四步完成一次授权测试（以下命令均在项目根目录执行）：

### 1. 准备密码本与字典

复制示例文件为正式文件名，再编辑填入待测口令：

```powershell
Copy-Item docs/passwords.example.txt passwords.txt
Copy-Item docs/dict\pwdict.example.json docs/dict\pwdict.json
```

### 2. 列出无线网卡，记下网卡序号

```powershell
wstt interfaces
```

输出形如 `[0] WLAN`，记录目标网卡前面的序号（`--iface-index` 用）。

### 3. 扫描附近 Wi-Fi，确认目标 SSID 与安全类型

```powershell
wstt scan --iface-index 0 --scan-time 8
```

从列表中确认目标 SSID 名称，以及它的认证方式（如 `WPA2-Personal / CCMP`、`WPA3-Personal / CCMP`）。

### 4. 执行授权测试

> `--i-am-authorized` 为必填授权确认参数，未提供时拒绝运行；`--security` 默认 `auto`，优先读取本机已保存 profile 的真实认证类型，其次按扫描结果推断，无需手动判断。

```powershell
wstt test `
  --ssid "你的WiFi名称" `
  --iface-index 0 `
  --password-file passwords.txt `
  --dict-file docs/dict\pwdict.json `
  --security auto `
  --connect-time 3 `
  --i-am-authorized
```

- 每次尝试会打印当前候选密码与次序（形如 `第 1/3 次尝试（来源：文本密码本），候选密码：test123456`），候选密码同时会写入本地日志文件。
- 某个候选密码连接成功：返回退出码 `0`，并提示该 Wi-Fi 存在弱口令风险，建议修改密码。
- 全部候选密码均未命中：返回退出码 `1`。
- 运行中按 `Ctrl+C` 可中断测试。

## 命令使用

### 列出网卡

```powershell
wstt interfaces
```

### 扫描附近 Wi-Fi

```powershell
wstt scan --iface-index 0 --scan-time 8
```

### 测试目标 Wi-Fi

> `--i-am-authorized` 为必填授权确认参数，未提供时拒绝运行。

```powershell
wstt test --ssid "你的WiFi名称" --password-file passwords.txt --security WPA2PSK --i-am-authorized
```

常用参数：

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--ssid` | （必填） | 目标 Wi-Fi 的 SSID |
| `--password-file` | `passwords.txt` | 文本密码本路径 |
| `--dict-file` | `docs/dict/pwdict.json` | SSID JSON 字典路径 |
| `--iface-index` | `0` | 无线网卡序号 |
| `--security` | `auto` | 安全类型：auto（自动识别）/ WPA / WPAPSK / WPA2 / WPA2PSK / WPA3 / WPA3SAE / OPEN |
| `--scan-time` | `8` | 扫描等待秒数 |
| `--connect-time` | `3` | 每次连接尝试等待秒数 |
| `--max-attempts` | 无 | 最多尝试的候选密码数量 |
| `--i-am-authorized` | 关闭 | 授权确认开关 |

### 长驻会话

```powershell
wstt shell
# 或直接运行 wstt 进入会话
```

会话内输入 `help` 查看命令，`exit` 退出。

### 生成弱口令字典（gen）

`gen` 支持 5 种生成模式与 3 种输出格式，候选口令统一保序去重、按长度区间过滤后写入文件。运行 `wstt gen` 进入分步向导：先选模式，进入该模式参数前会先打印一段概述与示例（pattern 列出全部占位符含义），再逐项确认通用参数与该模式特有参数 / 开关，命令行已传入的值作为预填、回车保留默认。字典为空时 CLI 会区分提示是缺少必要输入（基础词 / 字符集 / 模板），还是候选被长度区间或数量上限过滤；pattern 模板留空时套用默认生日模板 `%D`。完整参数、默认值、占位符与示例见 [docs/gen-dictionary.md](docs/gen-dictionary.md)。

#### 通用参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--mode` | `social` | 生成模式：`social` / `combo` / `charset` / `pattern` / `advanced` |
| `--format` | `txt` | 输出格式：`txt` / `json` / `csv` |
| `--output` | `passwords.txt` | 字典写入路径 |
| `--min-length` | `6` | 收录口令最短长度 |
| `--max-length` | 不限制 | 收录口令最长长度 |
| `--max-combinations` | `1000000` | 候选数量上限；charset 超上限报错，pattern 超上限跳过模板 |

#### 模式速览

| 模式 | 用途 | 主要参数 |
| ---- | ---- | ---- |
| `social`（默认） | 姓名 / 花名 / 公司 / 域名交叉拼接 | 姓名、花名、姓、名、公司全称 / 简拼 / 域名 |
| `combo` | 基础词 + 前缀 + 后缀组合，含大小写 / 反转 / 重复 / Leet 变体 | `--words`、`--prefixes`、`--suffixes` |
| `charset` | 字符集按长度区间枚举，超上限拒绝生成 | `--charset`、`--unique-chars` |
| `pattern` | 占位符模板笛卡尔积展开 | `--patterns`、`--words`、`--numbers`、`--specials`、`--dates` |
| `advanced` | 规则链变形后追加 / 前置数字与特殊字符 | `--words`、`--append-nums`、`--prepend-nums`、`--append-specials`、`--prepend-specials` |

生成的字典可直接作为 `test` 命令的 `--password-file` 使用；`json` / `csv` 格式便于其它工具导入。

## 文件格式

仓库内提供两份示例文件，实际使用时复制为正式文件名后填写：

| 示例文件 | 正式文件名 | 说明 |
| ---- | ---- | ---- |
| `docs/passwords.example.txt` | `passwords.txt` | 文本密码本，每行一个密码，`#` 开头为注释行 |
| `docs/dict/pwdict.example.json` | `docs/dict/pwdict.json` | SSID JSON 字典，按 SSID 匹配密码 |

```powershell
Copy-Item docs/passwords.example.txt passwords.txt
Copy-Item docs/dict\pwdict.example.json docs/dict\pwdict.json
```

### 密码本 `passwords.txt`

```txt
password1
password2
password3
```

### SSID 字典 `docs/dict/pwdict.json`

```json
[
  { "ssid": "wifi_1", "pwd": "password1" },
  { "ssid": "wifi_2", "pwd": "password2" }
]
```

## 平台支持

| 平台 | 后端 | 状态 |
| ---- | ---- | ---- |
| Windows | `netsh wlan`（配置文件 + 连接命令） | 已实现 |
| macOS | `networksetup` / `system_profiler` | 已实现（对齐 Python 版 `wifi_macos.py`） |
| Linux | NetworkManager/nmcli | 待接入 |

## 系统要求

- Windows 10 及以上
- macOS 12 及以上（实验性）
- 其它系统（实验性）

## 协议

MIT License，详见 [LICENSE](LICENSE)。

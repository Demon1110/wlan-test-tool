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
| 密码字典 | `dict/pwdict.json`，按 SSID 匹配密码 |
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
```

也可以直接使用 `mise exec -- cargo build`。

## 测试流程

按以下四步完成一次授权测试（以下命令均在项目根目录执行）：

### 1. 准备密码本与字典

复制示例文件为正式文件名，再编辑填入待测口令：

```powershell
Copy-Item passwords.example.txt passwords.txt
Copy-Item dict\pwdict.example.json dict\pwdict.json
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

> `--i-am-authorized` 为必填授权确认参数，未提供时拒绝运行；`--security` 填 `auto` 时自动沿用扫描识别出的安全类型。

```powershell
wstt test `
  --ssid "你的WiFi名称" `
  --iface-index 0 `
  --password-file passwords.txt `
  --dict-file dict\pwdict.json `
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
| `--dict-file` | `dict/pwdict.json` | SSID JSON 字典路径 |
| `--iface-index` | `0` | 无线网卡序号 |
| `--security` | `auto` | 安全类型：auto / WPA / WPAPSK / WPA2 / WPA2PSK / WPA3 / WPA3SAE / OPEN |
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

`gen` 支持多种生成模式与输出格式，候选口令统一去重、按长度区间过滤后写入文件。未通过命令行传入的 social 字段会交互式提问，直接回车可跳过该项。

#### 通用参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--mode` | `social` | 生成模式：`social` / `combo` / `charset` / `pattern` / `advanced` |
| `--format` | `txt` | 输出格式：`txt`（每行一个）/ `json`（字符串数组）/ `csv`（单列，表头 `password`） |
| `--output` | `passwords.txt` | 生成字典写入路径 |
| `--min-length` | `6` | 收录口令的最短长度 |
| `--max-length` | 不限制 | 收录口令的最长长度 |

#### 1. social 社会工程学（默认）

基于姓名、花名、公司名 / 域名等信息，按常见弱口令习惯交叉拼接（数字池、字母池、`@` / `#` 连接、`!` / `.` / `#` 后缀、姓名与公司 / 域名组合等）。

```powershell
wstt gen `
  --mode social `
  --xing Wang `
  --tuo-fen-ming XiaoMing `
  --ming-shou-zi-mu xm `
  --gong-si-domain baidu.com `
  --gong-si-quan-chen baidu `
  --gong-si-jian-chen bd `
  --output passwords.txt
```

| 参数 | 说明 |
| ---- | ---- |
| `--chinese-name` | 中文姓名，如 `王小明` |
| `--hua-ming` | 花名，如 `adai` |
| `--xing` | 姓（首字母大写），如 `Wang` |
| `--tuo-fen-ming` | 驼峰命名的名，如 `XiaoMing` |
| `--tuo-fen-tail-ming` | 名首字母大写，如 `Xiaoming` |
| `--ming-shou-zi-mu` | 名首字母，如 `xm` |
| `--gong-si-quan-chen` | 公司名拼音全称，如 `qiangshengkeji` |
| `--gong-si-jian-chen` | 公司名简拼，如 `qs` |
| `--gong-si-domain` | 公司主域名，如 `baidu.com` |

#### 2. combo 组合生成

基础词与前缀 / 后缀自由组合，并生成大小写、反转、重复、Leet 等变体。列表项用逗号分隔。

```powershell
wstt gen --mode combo --words admin,root --prefixes My --suffixes 123,2024 --min-length 4
```

| 参数 | 说明 |
| ---- | ---- |
| `--words` | 基础词列表（逗号分隔） |
| `--prefixes` | 前缀列表（逗号分隔） |
| `--suffixes` | 后缀列表（逗号分隔） |

#### 3. charset 字符集枚举

按字符集与长度范围暴力展开所有组合。**数量可能爆炸**，工具在预计条数超上限时会拒绝生成，请缩小字符集或长度范围。

```powershell
wstt gen --mode charset --charset abcdef0123456789 --min-length 4 --max-length 6 --format csv
```

| 参数 | 说明 |
| ---- | ---- |
| `--charset` | 字符集，默认小写字母 + 数字 |
| `--unique-chars` | 同一字符是否不重复（默认开启） |

#### 4. pattern 模板模式

按占位符模板展开候选口令。

| 占位符 | 说明 | 示例 |
| ------ | ---- | ---- |
| `%w` | 基础词 | `%w123` → `admin123` |
| `%W` | 基础词首字母大写 | `%W123` → `Admin123` |
| `%n` | 数字列表 | `%w%n` → `admin520` |
| `%d` | 日期列表 | `%w%d` → `admin1995` |
| `%s` | 特殊字符列表 | `%w%s` → `admin!` |
| `%N` | 数字 0-9 | `%w%N%N` → `admin12` |
| `%L` | 小写字母 a-z | `%N%L%N` → `1a2` |
| `%A` | 大写字母 A-Z | `%A%N` → `A1` |
| `%%` | 百分号本身 | `100%%` → `100%` |

```powershell
wstt gen --mode pattern --patterns "%w%n,%W%n" --words admin --numbers 520,1314 --format json
```

| 参数 | 说明 |
| ---- | ---- |
| `--patterns` | 模板列表（逗号分隔） |
| `--words` | 基础词列表（逗号分隔） |
| `--numbers` | 数字列表（逗号分隔） |
| `--specials` | 特殊字符列表（逗号分隔） |
| `--dates` | 日期列表（逗号分隔） |

#### 5. advanced 高级规则链

基础词经大小写、反转、重复、Leet 等规则变形后，再追加 / 前置数字与特殊字符。

```powershell
wstt gen --mode advanced --words admin,root --append-nums 1,123,520 --prepend-specials !,@
```

| 参数 | 说明 |
| ---- | ---- |
| `--words` | 基础词列表（逗号分隔） |
| `--append-nums` | 追加数字（逗号分隔） |
| `--prepend-nums` | 前置数字（逗号分隔） |
| `--append-specials` | 追加特殊字符（逗号分隔） |
| `--prepend-specials` | 前置特殊字符（逗号分隔） |

生成的字典可直接作为 `test` 命令的 `--password-file` 使用；`json` / `csv` 格式便于其它工具导入。

## 文件格式

仓库内提供两份示例文件，实际使用时复制为正式文件名后填写：

| 示例文件 | 正式文件名 | 说明 |
| ---- | ---- | ---- |
| `passwords.example.txt` | `passwords.txt` | 文本密码本，每行一个密码，`#` 开头为注释行 |
| `dict/pwdict.example.json` | `dict/pwdict.json` | SSID JSON 字典，按 SSID 匹配密码 |

```powershell
Copy-Item passwords.example.txt passwords.txt
Copy-Item dict\pwdict.example.json dict\pwdict.json
```

### 密码本 `passwords.txt`

```txt
password1
password2
password3
```

### SSID 字典 `dict/pwdict.json`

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

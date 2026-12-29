# 密码字典生成（gen）

`wstt gen` 用于生成弱口令候选字典，支持 **5 种生成模式** 与 **3 种输出格式**。生成结果统一保序去重、按长度区间过滤后写入文件，可直接作为 `test` 命令的 `--password-file` 使用。

> 仅限授权安全测试或本人拥有并控制的无线网络，使用前请确认已获得网络所有者明确授权。

## 快速开始

```powershell
# 直接进入分步向导：先选模式，再按提示逐项确认参数与选项
wstt gen

# 也可在命令行直接给定参数；已提供的值会作为向导预填，回车即保留
wstt gen --mode combo --words admin,root --format json --output docs/dict/combo.json
```

## 交互向导

运行 `wstt gen` 后进入分步引导：

1. **选择模式**：先用菜单选择 `social` / `combo` / `charset` / `pattern` / `advanced`。
2. **通用参数**：依次确认输出格式、文件路径、最短 / 最长长度、候选数量上限。
3. **模式特有参数**：按所选模式逐项列出该模式的基础词、列表、开关选项；每项都附一句中文说明，回车保留当前值（命令行已传入的值作为预填起点）。
4. **开始生成**：所有参数确认完毕后一次性生成并写入文件。

非交互环境（标准输入不可用）下，向导自动回退到命令行值或默认值，不阻塞流程。

## 通用参数

以下参数对所有模式生效。

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--mode` | `social` | 生成模式：`social` / `combo` / `charset` / `pattern` / `advanced` |
| `--format` | `txt` | 输出格式：`txt` / `json` / `csv` |
| `--output` | `passwords.txt` | 字典写入路径；父目录不存在时自动创建 |
| `--min-length` | `6` | 收录口令的最短长度 |
| `--max-length` | 不限制 | 收录口令的最长长度；不填则不设上限 |
| `--max-combinations` | `1000000` | 候选数量上限；charset 枚举超上限报错，pattern 模板超上限跳过该模板 |

## 输出格式

| 格式 | 说明 | 示例 |
| ---- | ---- | ---- |
| `txt` | 每行一个口令，文件末尾带换行 | `admin123` |
| `json` | JSON 字符串数组 | `["admin123","root520"]` |
| `csv` | 单列，首行表头 `password`；字段含逗号、引号、空白或换行时用双引号包裹，内部引号翻倍 | `password` / `"x,y"` |

## 列表参数写法

除 `charset`、`min-length` 等单值参数外，多数模式接收逗号分隔的列表：

- 多个值用英文逗号分隔，如 `--words admin,root,test`。
- 逐项去除首尾空白，并剥离首尾的 shell 引号残留。
- 空列表（不填）按各模式规则回退到内置默认片段；个别模式（combo / advanced）在基础词为空时直接返回空字典。

---

## 1. social 社会工程学（默认）

基于采集到的个人姓名、花名、公司名 / 域名、联系方式、生日等信息，按常见弱口令习惯交叉拼接。未通过命令行传入的交互式字段会进入提问，直接回车可跳过该项；网页个人信息字段与开关均为逗号分隔列表 / 布尔选项，不填即取默认值。

### 1.1 原有姓名 / 公司字段（交互提问）

| 参数 | 说明 | 示例 |
| ---- | ---- | ---- |
| `--chinese-name` | 中文姓名 | `王小明` |
| `--hua-ming` | 公司花名（小写参与拼接） | `adai` |
| `--xing` | 姓（首字母大写拼音） | `Wang` |
| `--tuo-fen-ming` | 驼峰命名的名 | `XiaoMing` |
| `--tuo-fen-tail-ming` | 名首字母大写形式 | `Xiaoming` |
| `--ming-shou-zi-mu` | 名首字母 | `xm` |
| `--gong-si-quan-chen` | 公司名拼音全称 | `qiangshengkeji` |
| `--gong-si-jian-chen` | 公司名简拼 | `qs` |
| `--gong-si-domain` | 公司主域名 | `baidu.com` |

### 1.2 网页个人信息字段（逗号分隔）

| 参数 | 说明 | 示例 |
| ---- | ---- | ---- |
| `--name-jp` | 姓名简拼 | `zs` |
| `--name-qp` | 姓名全拼 | `zhangsan` |
| `--ename` | 英文名 | `tom` |
| `--username` | 用户名 | `admin` |
| `--tel` | 手机号 | `13800000000` |
| `--qq` | QQ 号 | `10001` |
| `--birth` | 出生日期，兼容 `-` `/` `.` 分隔 | `19950101`、`1995-01-01` |
| `--extra-num` | 特殊数字 | `520`、`1314` |
| `--email` | 邮箱前缀 | `zhangsan` |
| `--history-pass` | 历史密码 | `OldPass123` |
| `--wife-jp` | 伴侣姓名简拼 | `lw` |
| `--wife-qp` | 伴侣姓名全拼 | `lina` |

### 1.3 生成选项开关

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--upper` | 开 | 大写变体：原词全大写、首字母大写 |
| `--num-suffix` | 开 | 数字后缀：词 + 数字、数字 + 词、词 `@` 数字、词 `_` 数字 |
| `--special` | 开 | 特殊字符前后缀：词首 / 词尾追加 `!` `@` `#` `$` `%` `&` 等 |
| `--birth-combo` | 开 | 生日组合：出生日期解析为多种数字格式后与基础词前后拼接 |
| `--keyboard` | 开 | 键盘模式：内置键盘序列（`qwerty`、`123456`、`1qaz2wsx` 等）作为候选 |
| `--reverse` | 关 | 反转变体：词序反转 |
| `--double` | 关 | 重复变体：词自身重复一次 |
| `--leet` | 关 | Leet 变体：按 Leet 映射替换字母（见 combo 章节映射表） |

布尔开关可显式关闭，如 `--reverse=false`、`--leet=false`；省略即取表中默认值。

### 1.4 生成规则

原有流程（保留）：

- **基础弱口令池**：内置数字片段（`1`、`12`、`123`、`520`、`1314`、`888`、`2024` 等）与字母片段（`admin`、`pass`、`password`、`user`、`test` 等），并叠加 `!`、`.`、`#` 后缀。
- **内置常见组合**：`P@ssw0rd`、`1qaz2wsx`、`abc123!@#` 等一批高频弱口令直接收录。
- **字母 + 数字**：字母片段与数字片段用 `@` / `#` 连接。
- **用户名变体**：由姓 + 名首字母 / 驼峰名 / 简拼 / 花名派生多种大小写组合，再与域名、公司全称、简拼交叉拼接，连接符包含 `@`、`#`，并叠加 `!`、`.`、`#` 后缀与数字片段。
- **中文名组合**：中文名与弱口令池直接拼接，或用 `@` / `#` 连接。
- **域名 / 公司名组合**：域名、公司全称（转小写）、简拼（含大小写）分别与弱口令池拼接，连接符包含 `@`、`#`。

网页流程（对齐参考网页）：

- **基础词来源**：姓名简拼 / 全拼、英文名、用户名、手机号、QQ、邮箱前缀、特殊数字、历史密码。
- **词变体**：按对应开关生成全大写、首字母大写、反转、重复一次、Leet 变体。
- **历史密码与弱口令**：历史密码直接收录；内置常用弱口令池直接收录。
- **键盘序列**：`--keyboard` 开启时内置键盘模式候选一并收录。
- **数字后缀**：`--num-suffix` 开启时，基础词与内置数字片段前后拼接，连接符含 `@`、`_`。
- **特殊字符前后缀**：`--special` 开启时，基础词前后追加特殊字符。
- **生日组合**：`--birth-combo` 开启时，日期去除 `-` `/` `.` 后解析出完整年月日、年、年月、月日、年后两位 + 月日等多种格式，与基础词前后拼接。
- **伴侣组合**：本人词与伴侣词前后拼接，并叠加 `1314` 连接（如 `zs1314lw`）。

只填部分信息也可运行，留空的字段不参与拼接；不传任何信息时仍会生成内置基础弱口令池。

### 示例

```powershell
# 原有姓名 / 公司字段
wstt gen --mode social `
  --xing Wang `
  --tuo-fen-ming XiaoMing `
  --ming-shou-zi-mu xm `
  --gong-si-domain baidu.com `
  --gong-si-quan-chen baidu `
  --gong-si-jian-chen bd `
  --output passwords.txt

# 网页个人信息字段 + 开关，关闭反转 / 重复 / Leet 以外的默认项保持不变
wstt gen --mode social `
  --name-qp zhangsan --username admin --tel 13800000000 `
  --birth 1995-01-01 --wife-jp lw --leet `
  --min-length 6 --output passwords.txt
```

---

## 2. combo 组合生成

输入多个基础词，按可配置的组合选项与前缀、后缀自由组合，并可做两词两两组合。

### 参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--words` | 空（为空则返回空字典） | 基础词列表，逗号分隔 |
| `--prefixes` | 空 | 前缀列表，逗号分隔 |
| `--suffixes` | 空 | 后缀列表，逗号分隔 |

### 组合选项开关

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--combo-base` | 开 | 收录基础词本身 |
| `--combo-prefix` | 开 | 前缀 + 基础词 |
| `--combo-suffix` | 开 | 基础词 + 后缀 |
| `--combo-both` | 关 | 前缀 + 基础词 + 后缀 |
| `--combo-double` | 关 | 基础词自身重复一次 |
| `--combo-reverse` | 关 | 反转变体 |
| `--combo-upper` | 关 | 全大写变体 |
| `--combo-capitalize` | 关 | 首字母大写 |
| `--combo-swap` | 关 | 两词两两组合 |
| `--combo-leet` | 关 | Leet 变体 |

布尔开关可显式关闭，如 `--combo-swap=false`；省略即取表中默认值。

### 组合规则

- **仅基础词**：`--combo-base` 开启时收录基础词；按对应开关叠加全大写、首字母大写、反转、重复、Leet 变体。
- **前缀 + 基础词**：`--combo-prefix` 开启时拼接前缀与基础词；`--combo-upper` 开启时再追加前缀 + 全大写基础词。
- **基础词 + 后缀**：`--combo-suffix` 开启时拼接基础词与后缀；`--combo-capitalize` 开启时再追加首字母大写基础词 + 后缀。
- **前缀 + 基础词 + 后缀**：`--combo-both` 开启时三段拼接；为控制规模，前缀取 5 个、基础词取 20 个、后缀取 10 个。
- **两词组合**：`--combo-swap` 开启时基础词两两拼接（最多 20 个，不与自身组合）。

### Leet 映射

| 字母 | Leet 替换 |
| ---- | --------- |
| `a` | `4`、`@` |
| `e` | `3` |
| `i` | `1`、`!` |
| `o` | `0` |
| `s` | `5`、`$` |
| `t` | `7` |
| `l` | `1` |
| `b` | `8` |
| `g` | `9` |
| `c` | `(` |

### 示例

```powershell
wstt gen --mode combo --words admin,root --prefixes My --suffixes 123,2024 --combo-both --combo-swap --min-length 4
```

---

## 3. charset 字符集枚举

按字符集与长度范围暴力展开所有组合。候选数量可能爆炸，工具在预计条数超过上限（1,000,000）时直接拒绝生成，请缩小字符集或长度范围。

### 参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--charset` | `abcdefghijklmnopqrstuvwxyz0123456789` | 参与枚举的字符集合 |
| `--unique-chars` | `true` | 同一字符是否不重复出现 |
| `--charset-sort` | `false` | 结果按口令长度排序（等长保持枚举顺序） |

### 规则说明

- 长度区间由 `--min-length` 与 `--max-length` 决定；`--max-length` 不填时退化为等于最短长度。
- `--unique-chars` 开启后，同一字符在一条口令中只出现一次；关闭后允许重复（如 `aa`、`bb`）。
- `--charset-sort` 开启后，最终结果按长度升序排列；关闭时保持枚举顺序。
- 枚举前先估算各长度下的组合总数（`n^len` 累加），超上限直接报错，不进入实际枚举。

### 示例

```powershell
# 字符集 abc，长度 1~2，允许重复
wstt gen --mode charset --charset abc --min-length 1 --max-length 2 --unique-chars=false --format csv
```

> charset 模式务必显式给定 `--max-length`，否则默认字符集 + 长度区间可能触发规模上限报错。

---

## 4. pattern 模板模式

按占位符模板做笛卡尔积展开。模板中的固定字符原样保留，占位符替换为对应取值列表中的元素。

### 参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--patterns` | 空 | 模板列表，逗号分隔 |
| `--words` | `admin,password,root,user,test` | 基础词列表（对应 `%w`） |
| `--numbers` | `1,12,123,520,666,888,1314,2024` | 数字列表（对应 `%n`） |
| `--specials` | `!,@,#,$,%,^,&,*` | 特殊字符列表（对应 `%s`） |
| `--dates` | `1995,2000,0101,2024` | 日期列表（对应 `%d`） |
| `--birth-start` | `1960` | 日期区间起始年份（`%D`） |
| `--birth-end` | `2014` | 日期区间结束年份（`%D`） |
| `--num-start` | `0` | 数字区间起始值（`%R`） |
| `--num-end` | `9999` | 数字区间结束值（`%R`） |
| `--num-width` | `4` | 数字区间补零位宽（`%R`） |

### 占位符

| 占位符 | 含义 | 示例 |
| ------ | ---- | ---- |
| `%w` | 基础词原值 | `%w123` → `admin123` |
| `%W` | 基础词首字母大写 | `%W123` → `Admin123` |
| `%n` | 数字列表 | `%w%n` → `admin520` |
| `%d` | 日期列表 | `%w%d` → `admin1995` |
| `%s` | 特殊字符列表 | `%w%s` → `admin!` |
| `%N` | 数字 0-9 | `%w%N%N` → `admin12` |
| `%L` | 小写字母 a-z | `%N%L%N` → `1a2` |
| `%A` | 大写字母 A-Z | `%A%N` → `A1` |
| `%D` | 年份区间内合法生日 `YYYYMMDD`（含闰年 2/29） | `%D` → `19600101` |
| `%R` | 数字区间补零递增序列 | `ab%Ryz` → `ab0001yz` |
| `%%` | 百分号本身 | `100%%` → `100%` |

### 规则说明

- 每个模板独立展开，叉积规模超上限（1,000,000）时跳过该模板，不影响其它模板。
- 列表参数留空时回退到上方默认值；`%N` / `%L` / `%A` 固定取全量数字 / 字母，不接收外部列表。
- `%D` 按 `--birth-start` / `--birth-end` 枚举每年合法月日，闰年保留 2/29、剔除 2/30 等非法日期，结果按年月日升序。
- `%R` 按 `--num-start` / `--num-end` 生成递增序列，按 `--num-width` 补零到固定位宽；区间列表仅在模板用到 `%D` / `%R` 时才生成。

### 示例

```powershell
# 基础模板：词 + 数字
wstt gen --mode pattern `
  --patterns "%w%n,%W%n" `
  --words admin `
  --numbers 520,1314 `
  --format json

# 1960-2014 八位生日纯数字
wstt gen --mode pattern --patterns "%D" --birth-start 1960 --birth-end 2014 --min-length 8

# 一位小写字母开头 + 生日数字
wstt gen --mode pattern --patterns "%L%D" --birth-start 1960 --birth-end 2014 --min-length 9

# 指定前后缀 + 中间递增数字（补零到 3 位）
wstt gen --mode pattern --patterns "ab%Ryz" --num-start 1 --num-end 999 --num-width 3
```

---

## 5. advanced 高级规则链

基础词按可配置规则链依次变形，再按需追加 / 前置数字与特殊字符。

### 参数

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--words` | 空（为空则返回空字典） | 基础词列表，逗号分隔 |
| `--append-nums` | `1,12,123,1234,12345,520,1314,666,888,2024` | 追加到词尾的数字 |
| `--prepend-nums` | `1,12,123,520,666` | 前置到词首的数字 |
| `--append-specials` | `!,@,#,$,%,@#,!@` | 追加到词尾的特殊字符 |
| `--prepend-specials` | `!,@,#` | 前置到词首的特殊字符 |

### 规则配置开关

| 参数 | 默认值 | 说明 |
| ---- | ------ | ---- |
| `--adv-capitalize` | 开 | 首字母大写 |
| `--adv-uppercase` | 关 | 全大写 |
| `--adv-lowercase` | 开 | 全小写 |
| `--adv-reverse` | 关 | 反转 |
| `--adv-double` | 关 | 自身重复一次 |
| `--adv-leet` | 关 | Leet 替换（映射见 combo 章节） |
| `--adv-append-num` | 关 | 追加数字 |
| `--adv-append-special` | 关 | 追加特殊字符 |
| `--adv-prepend-num` | 关 | 前置数字 |
| `--adv-prepend-special` | 关 | 前置特殊字符 |
| `--adv-rotate` | 关 | 字符轮转：生成所有左循环移位（如 `abc` → `bca`、`cab`） |
| `--adv-shift` | 关 | 键盘移位：按键盘左邻键映射逐字符替换 |

布尔开关可显式关闭，如 `--adv-rotate=false`；省略即取表中默认值。

### 规则说明

- **链式变形**：每一步基于当前变体集合追加新变体，顺序为 全小写 → 全大写 → 首字母大写 → 反转 → 重复 → Leet → 轮转 → 键盘移位，仅对应开关开启时执行。
- **前后缀**：`--adv-append-num` / `--adv-prepend-num` / `--adv-append-special` / `--adv-prepend-special` 开启时，对当前变体集合分别追加 / 前置对应列表；对应列表留空时回退到上方默认值。
- 基础词为空时直接返回空字典。

### 示例

```powershell
wstt gen --mode advanced --words admin,root --adv-uppercase --adv-append-num --append-nums 1,123,520
```

---

## 与测试命令衔接

生成的字典可直接传给 `test` 命令：

```powershell
wstt test --ssid "目标WiFi" --password-file passwords.txt --i-am-authorized
```

- `txt` 格式可直接作为文本密码本使用。
- `json` / `csv` 格式便于导入其它工具或做后续处理。
- `test` 命令另有按 SSID 匹配的 JSON 字典（`docs/dict/pwdict.json`），与本生成器产出的密码本相互独立。

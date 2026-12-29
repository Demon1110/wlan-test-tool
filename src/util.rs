//! 跨模块通用小工具函数。

/// 去除单行文本中的换行 / 回车，避免终端输出错乱。
pub fn clean_line(value: &str) -> String {
    value.replace('\r', "\\r").replace('\n', "\\n")
}

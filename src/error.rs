//! 统一错误类型。

use thiserror::Error;

/// 工具运行期错误。
#[derive(Debug, Error)]
pub enum WsttError {
    #[error("未找到无线网卡")]
    NoInterface,

    #[error("无线网卡序号无效：{0}（可用范围 0..{1}）")]
    InvalidInterfaceIndex(usize, usize),

    #[allow(dead_code)]
    #[error("后端不支持当前平台：{0}")]
    UnsupportedPlatform(String),

    #[error("命令执行失败：{0}")]
    Command(String),

    #[error("命令 `{0}` 退出码 {1}：{2}")]
    CommandExit(String, i32, String),

    #[error("密码本不存在：{0}")]
    PasswordFileMissing(String),

    #[error("密码本路径不是文件：{0}")]
    PasswordFileNotFile(String),

    #[error("密码字典路径不是文件：{0}")]
    DictNotFile(String),

    #[error("密码字典 JSON 格式无效：{0}")]
    InvalidDictJson(String),

    #[allow(dead_code)]
    #[error("密码字典顶层必须是列表：{0}")]
    DictNotList(String),

    #[error("安全类型无效：{0}")]
    InvalidSecurity(String),

    #[error(
        "拒绝运行：执行安全测试前必须传入 --i-am-authorized，表示你已获得目标网络所有者明确授权"
    )]
    NotAuthorized,

    #[error("IO 错误：{0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误：{0}")]
    Serde(#[from] serde_json::Error),

    #[error("{0}")]
    Other(String),
}

impl WsttError {
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}

/// 便捷结果类型。
pub type WsttResult<T> = Result<T, WsttError>;

//! `bl` と `bl-cli` が使う共通 library。

pub mod api;
pub mod attachment;
pub mod config;
pub mod resolve;
pub mod sanitize;
pub mod search;
pub mod state_file;
pub mod tui;

use serde_json::Value;

/// 失敗の種類。JSON の `kind` と終了コードを決める。
#[derive(Debug, Clone, Copy)]
pub enum ErrorKind {
    Input,
    Config,
    Api,
    Network,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::Input => "input",
            ErrorKind::Config => "config",
            ErrorKind::Api => "api",
            ErrorKind::Network => "network",
        }
    }

    pub fn exit_code(self) -> u8 {
        match self {
            ErrorKind::Input => 2,
            ErrorKind::Config | ErrorKind::Api | ErrorKind::Network => 1,
        }
    }
}

#[derive(Debug)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
    /// Backlog が応答したときの HTTP status。
    pub status: Option<u16>,
    /// Backlog の応答の `errors` 配列。
    pub errors: Option<Value>,
    /// 書込みコマンドの失敗で、書込みが行われたか。読取りでは `None`。
    pub write: Option<Write>,
}

/// 書込みの結果。JSON の `write` に出す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Write {
    /// 送信していないか、Backlog が拒否した。
    NotPerformed,
    /// 送信した可能性があり、成功も拒否も確認できない。
    Unknown,
    /// 成功の応答を受けたが、本文を読めなかった。
    Performed,
}

impl Write {
    pub fn as_str(self) -> &'static str {
        match self {
            Write::NotPerformed => "not_performed",
            Write::Unknown => "unknown",
            Write::Performed => "performed",
        }
    }

    /// 日本語の文に添える書込みの結果。実施済みと結果不明では Backlog での確認を促し、同じ操作の再実行は勧めない（二重の作成を防ぐ）。
    pub fn sentence(self) -> &'static str {
        match self {
            Write::NotPerformed => "（書込み: 未実施）",
            Write::Unknown => "（書込み: 結果不明。Backlog で課題の状態を確認してください）",
            Write::Performed => {
                "（書込み: 実施済み。応答を読めなかったため、Backlog で課題の状態を確認してください）"
            }
        }
    }
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Error {
            kind,
            message: message.into(),
            status: None,
            errors: None,
            write: None,
        }
    }

    pub fn input(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::Input, message)
    }

    pub fn config(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::Config, message)
    }

    pub fn network(message: impl Into<String>) -> Self {
        Error::new(ErrorKind::Network, message)
    }
}

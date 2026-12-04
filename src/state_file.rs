//! TUI `bl` の状態ファイル `$XDG_STATE_HOME/backlog/state.json`。最後にポップアップで選んだプロジェクトを
//! profile ごとに覚える（`{"lastProject": {"<profile 名>": "<プロジェクトキー>"}}`）。`bl-cli` は読まない。

use std::ffi::OsString;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// 状態ファイルの場所。`XDG_STATE_HOME`（未設定か空なら `$HOME/.local/state`）の下の `backlog/state.json`。
pub fn state_path_from(
    xdg_state_home: Option<OsString>,
    home: Option<OsString>,
) -> Result<PathBuf, String> {
    let base = match xdg_state_home {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => match home {
            Some(home) if !home.is_empty() => PathBuf::from(home).join(".local").join("state"),
            _ => {
                return Err(
                    "XDG_STATE_HOME と HOME がないため、状態ファイルの場所が分かりません"
                        .to_string(),
                );
            }
        },
    };
    Ok(base.join("backlog").join("state.json"))
}

/// 環境変数 `XDG_STATE_HOME` と `HOME` から決めた状態ファイルの場所。
pub fn state_path() -> Result<PathBuf, String> {
    state_path_from(std::env::var_os("XDG_STATE_HOME"), std::env::var_os("HOME"))
}

/// `profile` の最後のプロジェクトのキー。ファイルがないか、その profile の値がなければ `Ok(None)`。
/// 読めないか壊れていれば、最下行に出す文の `Err`。
pub fn read_last_project(path: &Path, profile: &str) -> Result<Option<String>, String> {
    let Some(root) = load(path)? else {
        return Ok(None);
    };
    Ok(root
        .get(LAST_PROJECT)
        .and_then(|last| last.get(profile))
        .and_then(Value::as_str)
        .map(str::to_string))
}

/// `profile` の最後のプロジェクトを `key` にする。ディレクトリがなければ作り、同じディレクトリの一時ファイルに
/// 書いてから置き換える。他の profile の値と未知のキーは残す。既存のファイルが壊れていれば上書きせず `Err`。
pub fn write_last_project(path: &Path, profile: &str, key: &str) -> Result<(), String> {
    let mut root = load(path)?.unwrap_or_default();
    let last = root
        .entry(LAST_PROJECT)
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(last) = last {
        last.insert(profile.to_string(), Value::String(key.to_string()));
    }
    let failed = |e: std::io::Error| format!("状態ファイルに書けません（{e}）: {}", path.display());
    let dir = path
        .parent()
        .ok_or_else(|| format!("状態ファイルの場所が正しくありません: {}", path.display()))?;
    std::fs::create_dir_all(dir).map_err(failed)?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(failed)?;
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| failed(e.into()))?;
    file.write_all(format!("{text}\n").as_bytes())
        .map_err(failed)?;
    file.persist(path).map_err(|e| failed(e.error))?;
    Ok(())
}

const LAST_PROJECT: &str = "lastProject";

/// 状態ファイルの中身。未知のキーを保存で消さないように、型ではなく `Value` のまま扱う。
/// ファイルがなければ `Ok(None)`。object でないか、`lastProject` が object でないか、その値に文字列でないものが
/// あれば壊れている。
fn load(path: &Path) -> Result<Option<Map<String, Value>>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(format!(
                "状態ファイルを読めません（{e}）: {}",
                path.display()
            ));
        }
    };
    let Value::Object(root) = serde_json::from_str(&text).map_err(|e| broken(path, e))? else {
        return Err(broken(path, "object ではありません"));
    };
    match root.get(LAST_PROJECT) {
        None => {}
        Some(Value::Object(last)) => {
            if !last.values().all(Value::is_string) {
                return Err(broken(path, "lastProject の値が文字列ではありません"));
            }
        }
        Some(_) => return Err(broken(path, "lastProject が object ではありません")),
    }
    Ok(Some(root))
}

/// 最下行は1行で切れるので、長くなりうるパスを最後に置く。
fn broken(path: &Path, reason: impl std::fmt::Display) -> String {
    format!("状態ファイルが壊れています（{reason}）: {}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn read_last_project_by_profile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("backlog").join("state.json");
        // ファイルがなければ None（知らせない）。
        assert_eq!(read_last_project(&path, "default"), Ok(None));
        write(
            &path,
            r#"{"lastProject": {"default": "AAA", "work": "BBB"}}"#,
        );
        assert_eq!(
            read_last_project(&path, "default"),
            Ok(Some("AAA".to_string()))
        );
        assert_eq!(
            read_last_project(&path, "work"),
            Ok(Some("BBB".to_string()))
        );
        // 他の profile の値しかなければ None。
        assert_eq!(read_last_project(&path, "other"), Ok(None));
    }

    #[test]
    fn write_last_project_creates_directory_and_keeps_other_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state").join("backlog").join("state.json");
        write_last_project(&path, "default", "AAA").unwrap();
        assert_eq!(
            read_last_project(&path, "default"),
            Ok(Some("AAA".to_string()))
        );

        write_last_project(&path, "work", "BBB").unwrap();
        write_last_project(&path, "default", "CCC").unwrap();
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            saved,
            serde_json::json!({"lastProject": {"default": "CCC", "work": "BBB"}})
        );
        // 一時ファイルを残さない。
        let names: Vec<_> = std::fs::read_dir(path.parent().unwrap()).unwrap().collect();
        assert_eq!(names.len(), 1);
    }

    #[test]
    fn write_last_project_does_not_overwrite_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        for broken in [
            "{",
            r#"{"lastProject": "AAA"}"#,
            r#"{"lastProject": {"default": 1}}"#,
            r#"{"lastProject": {"other": 1}}"#,
        ] {
            write(&path, broken);
            let message = write_last_project(&path, "default", "BBB").unwrap_err();
            assert!(
                message.starts_with("状態ファイルが壊れています")
                    && message.ends_with("state.json"),
                "{broken}: {message}"
            );
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
        }
    }

    #[test]
    fn read_last_project_reports_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        for broken in [
            "{",
            "[]",
            r#"{"lastProject": []}"#,
            r#"{"lastProject": {"default": 1}}"#,
            r#"{"lastProject": {"other": 1}}"#,
        ] {
            write(&path, broken);
            let message = read_last_project(&path, "default").unwrap_err();
            assert!(
                message.starts_with("状態ファイルが壊れています")
                    && message.ends_with("state.json"),
                "{broken}: {message}"
            );
        }
    }

    #[test]
    fn state_path_uses_xdg_state_home_then_home() {
        assert_eq!(
            state_path_from(Some("/x/state".into()), Some("/home/u".into())),
            Ok(PathBuf::from("/x/state/backlog/state.json"))
        );
        assert_eq!(
            state_path_from(Some("".into()), Some("/home/u".into())),
            Ok(PathBuf::from("/home/u/.local/state/backlog/state.json"))
        );
        assert_eq!(
            state_path_from(None, Some("/home/u".into())),
            Ok(PathBuf::from("/home/u/.local/state/backlog/state.json"))
        );
        assert!(state_path_from(None, None).is_err());
        assert!(state_path_from(Some("".into()), Some("".into())).is_err());
    }
}

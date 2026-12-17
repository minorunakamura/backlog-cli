//! 共通設定と作業ディレクトリの設定の読込み、profile と API key の解決。

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Error;
use crate::sanitize::sanitize;

/// 共通設定 `$XDG_CONFIG_HOME/backlog/config.json`。
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub editor: Option<Vec<String>>,
    /// `bl` の本文の中の画像。省略時は `auto`。
    #[serde(default)]
    pub images: ImagesSetting,
    pub profiles: BTreeMap<String, ProfileConfig>,
}

/// 共通設定の `images`。`auto` は端末に問い合わせて画像のプロトコルが分かったときだけ、`kitty` は問い合わせの結果に
/// よらず kitty graphics で、本文の中に画像を出す。`off` は問い合わせず、画像を取得しない。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImagesSetting {
    #[default]
    Auto,
    Kitty,
    Off,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProfileConfig {
    pub space_url: String,
    pub api_key_env: String,
}

/// 作業ディレクトリの設定 `.backlog/settings.json`。
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkdirSettings {
    pub project: Option<String>,
    pub issue: Option<IssueSettings>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueSettings {
    pub create: Option<IssueCreateSettings>,
    pub list: Option<IssueListSettings>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct IssueCreateSettings {
    pub issue_type: Option<String>,
    pub priority: Option<String>,
    pub assignee: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueListSettings {
    pub status: Option<Vec<String>>,
}

/// 接続に使う profile。`api_key` は表示しない。
pub struct Profile {
    pub space_url: String,
    pub api_key: String,
    /// 共通設定の `editor`（profile ではなく共通設定の項目）。先頭が実行ファイル、残りが引数。
    pub editor: Option<Vec<String>>,
    /// 共通設定の `images`（共通設定の項目）。`bl` だけが使う。
    pub images: ImagesSetting,
}

pub fn config_path() -> Result<PathBuf, Error> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => PathBuf::from(home).join(".config"),
            _ => {
                return Err(Error::config(
                    "XDG_CONFIG_HOME と HOME がないため、共通設定の場所が分かりません",
                ));
            }
        },
    };
    Ok(base.join("backlog").join("config.json"))
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, Error> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::config(format!("設定ファイル {} を読めません: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| {
        Error::config(format!(
            "設定ファイル {} が正しくありません: {e}",
            path.display()
        ))
    })
}

/// 共通設定から profile を選び、API key を得る。`apiKeyEnv` が `op://` で始まれば 1Password のシークレット参照として
/// `op read` の出力を、それ以外は `apiKeyEnv` が名前の環境変数の値を使う。起動ごとに 1 回読み、保存しない。
/// 指定の profile がない、または key を得られなければ設定エラーにし、別の profile や取得元へ切り替えない。
pub fn load_profile(name: &str) -> Result<Profile, Error> {
    let path = config_path()?;
    let config: Config = read_json(&path)?;
    let Some(profile) = config.profiles.get(name) else {
        return Err(Error::config(format!(
            "profile \"{name}\" が共通設定 {} にありません",
            path.display()
        )));
    };
    if !profile.space_url.starts_with("https://") {
        return Err(Error::config(format!(
            "profile \"{name}\" の spaceUrl が https:// で始まっていません"
        )));
    }
    let api_key = if is_op_reference(&profile.api_key_env) {
        read_op(OsStr::new("op"), name, &profile.api_key_env)?
    } else {
        let api_key = std::env::var(&profile.api_key_env).unwrap_or_default();
        if api_key.is_empty() {
            return Err(Error::config(format!(
                "profile \"{name}\" の apiKeyEnv が指す環境変数 {} が設定されていません",
                profile.api_key_env
            )));
        }
        api_key
    };
    Ok(Profile {
        space_url: profile.space_url.trim_end_matches('/').to_string(),
        api_key,
        editor: config.editor,
        images: config.images,
    })
}

/// `apiKeyEnv` の値が 1Password のシークレット参照か（`op://` で始まるか。大文字と小文字を区別する）。
fn is_op_reference(api_key_env: &str) -> bool {
    api_key_env.starts_with("op://")
}

/// `program read --no-newline <reference>` を shell を介さずに実行し、標準出力をそのまま API key にする。
/// 標準出力は key が入りうるので、どのエラー文にも含めない。
fn read_op(program: &OsStr, profile_name: &str, reference: &str) -> Result<String, Error> {
    let output = Command::new(program)
        .args(["read", "--no-newline", reference])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            Error::config(format!(
                "profile \"{profile_name}\" の apiKeyEnv の参照 {reference} を読むための 1Password CLI（op）を起動できません: {e}"
            ))
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::config(format!(
            "profile \"{profile_name}\" の apiKeyEnv の参照 {reference} を op read で読めませんでした: {}",
            sanitize(stderr.trim())
        )));
    }
    match String::from_utf8(output.stdout) {
        Ok(api_key) if !api_key.is_empty() => Ok(api_key),
        _ => Err(Error::config(format!(
            "profile \"{profile_name}\" の apiKeyEnv の参照 {reference} について、op read の出力が空か UTF-8 ではありません"
        ))),
    }
}

/// 現在のディレクトリの `.backlog/settings.json` を読む。親ディレクトリは探さない。ファイルがなければ既定値。
pub fn load_workdir_settings() -> Result<WorkdirSettings, Error> {
    let path = Path::new(".backlog").join("settings.json");
    if !path.exists() {
        return Ok(WorkdirSettings::default());
    }
    read_json(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn images_of(json: &str) -> Result<ImagesSetting, serde_json::Error> {
        serde_json::from_str::<Config>(json).map(|c| c.images)
    }

    #[test]
    fn images_defaults_to_auto_and_takes_the_three_values() {
        assert_eq!(
            images_of(r#"{"profiles":{}}"#).unwrap(),
            ImagesSetting::Auto
        );
        for (value, expected) in [
            ("auto", ImagesSetting::Auto),
            ("kitty", ImagesSetting::Kitty),
            ("off", ImagesSetting::Off),
        ] {
            let json = format!(r#"{{"images":"{value}","profiles":{{}}}}"#);
            assert_eq!(images_of(&json).unwrap(), expected);
        }
    }

    #[test]
    fn is_op_reference_takes_only_lowercase_op_scheme_prefix() {
        assert!(is_op_reference("op://vault/item/field"));
        for value in [
            "OP://vault/item/field",
            "xop://vault/item/field",
            "BACKLOG_API_KEY",
        ] {
            assert!(!is_op_reference(value), "{value}");
        }
    }

    /// 一時ディレクトリに実行権限つきの偽の `op` を置く。書込みのファイルを閉じてから返す。
    #[cfg(unix)]
    fn fake_op(dir: &tempfile::TempDir, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.path().join("op");
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn read_op_passes_three_arguments_and_returns_stdout_as_is() {
        let dir = tempfile::tempdir().unwrap();
        let op = fake_op(
            &dir,
            r#"[ "$#" -eq 3 ] && [ "$1" = read ] && [ "$2" = --no-newline ] && [ "$3" = "op://v/i t/f" ] || exit 9
printf ' key value\n'
"#,
        );
        let key = read_op(op.as_os_str(), "p", "op://v/i t/f").unwrap();
        assert_eq!(key, " key value\n");
    }

    #[cfg(unix)]
    #[test]
    fn read_op_nonzero_exit_is_config_error_with_stderr_and_without_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let op = fake_op(
            &dir,
            "echo STDOUT-MARK\necho '[ERROR] not signed in' >&2\nexit 1\n",
        );
        let err = read_op(op.as_os_str(), "p", "op://v/i/f").unwrap_err();
        assert!(matches!(err.kind, crate::ErrorKind::Config));
        assert!(
            err.message.contains("[ERROR] not signed in"),
            "{}",
            err.message
        );
        assert!(err.message.contains("op://v/i/f"), "{}", err.message);
        assert!(!err.message.contains("STDOUT-MARK"), "{}", err.message);
    }

    #[cfg(unix)]
    #[test]
    fn read_op_empty_stdout_is_config_error() {
        let dir = tempfile::tempdir().unwrap();
        let op = fake_op(&dir, "exit 0\n");
        let err = read_op(op.as_os_str(), "p", "op://v/i/f").unwrap_err();
        assert!(matches!(err.kind, crate::ErrorKind::Config));
    }

    #[cfg(unix)]
    #[test]
    fn read_op_non_utf8_stdout_is_config_error() {
        let dir = tempfile::tempdir().unwrap();
        let op = fake_op(&dir, "printf '\\377'\nexit 0\n");
        let err = read_op(op.as_os_str(), "p", "op://v/i/f").unwrap_err();
        assert!(matches!(err.kind, crate::ErrorKind::Config));
    }

    #[cfg(unix)]
    #[test]
    fn read_op_missing_program_is_config_error() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("op");
        let err = read_op(missing.as_os_str(), "p", "op://v/i/f").unwrap_err();
        assert!(matches!(err.kind, crate::ErrorKind::Config));
        assert!(err.message.contains("op://v/i/f"), "{}", err.message);
    }

    #[test]
    fn images_rejects_other_values() {
        for value in [r#""Kitty""#, r#""sixel""#, r#""""#, "true", "null"] {
            let json = format!(r#"{{"images":{value},"profiles":{{}}}}"#);
            assert!(images_of(&json).is_err(), "{value}");
        }
    }
}

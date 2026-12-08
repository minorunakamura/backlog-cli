//! 共通設定と作業ディレクトリの設定の読込み、profile と API key の解決。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Error;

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

/// 共通設定から profile を選び、`apiKeyEnv` の環境変数から API key を得る。
/// 指定の profile がなければエラーにし、別の profile へ切り替えない。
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
    let api_key = std::env::var(&profile.api_key_env).unwrap_or_default();
    if api_key.is_empty() {
        return Err(Error::config(format!(
            "profile \"{name}\" の apiKeyEnv が指す環境変数 {} が設定されていません",
            profile.api_key_env
        )));
    }
    Ok(Profile {
        space_url: profile.space_url.trim_end_matches('/').to_string(),
        api_key,
        editor: config.editor,
        images: config.images,
    })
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
    fn images_rejects_other_values() {
        for value in [r#""Kitty""#, r#""sixel""#, r#""""#, "true", "null"] {
            let json = format!(r#"{{"images":{value},"profiles":{{}}}}"#);
            assert!(images_of(&json).is_err(), "{value}");
        }
    }
}

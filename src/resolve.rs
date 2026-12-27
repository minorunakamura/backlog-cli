//! 名前の解決: API の一覧から、名前が完全一致する要素の ID を得る。

use serde_json::Value;

use crate::Error;

/// 課題の作成で、優先度の指定がないときに使う優先度「中」の ID。Backlog の優先度の ID は全スペースで共通の固定値。
pub const DEFAULT_PRIORITY_ID: u64 = 3;

/// `candidates`（API の一覧の配列）から、`name` キーが `name` と完全一致する要素の `id` を返す。
/// 候補なしと複数一致は入力エラー。`source` は値の出どころ（`--status` など）、`item` は項目名（`状態` など）で、
/// どの値が誤りかを文で示すために使う。
pub fn resolve_id(candidates: &Value, name: &str, source: &str, item: &str) -> Result<u64, Error> {
    let Some(list) = candidates.as_array() else {
        return Err(Error::network(format!(
            "Backlog の{item}の応答が一覧の形ではありません"
        )));
    };
    let matched: Vec<&Value> = list
        .iter()
        .filter(|c| c.get("name").and_then(Value::as_str) == Some(name))
        .collect();
    let ids = matched
        .iter()
        .map(|c| c.get("id").and_then(Value::as_u64))
        .collect::<Option<Vec<u64>>>()
        .ok_or_else(|| Error::network(format!("Backlog の{item}の応答に数値の id がありません")))?;
    match ids.as_slice() {
        [id] => Ok(*id),
        [] => Err(Error::input(format!(
            "{source} の \"{name}\" に完全一致する{item}がありません"
        ))),
        _ => {
            let list = ids
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            Err(Error::input(format!(
                "{source} の \"{name}\" に完全一致する{item}が複数あります（ID: {list}）。ID で指定してください"
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_id;
    use crate::ErrorKind;
    use serde_json::json;

    fn statuses() -> serde_json::Value {
        json!([
            { "id": 1, "name": "未対応" },
            { "id": 2, "name": "処理中" },
            { "id": 3, "name": "処理済み" },
            { "id": 7, "name": "重複" },
            { "id": 8, "name": "重複" }
        ])
    }

    #[test]
    fn returns_id_of_single_exact_match() {
        assert_eq!(
            resolve_id(&statuses(), "処理中", "--status", "状態").unwrap(),
            2
        );
    }

    #[test]
    fn no_candidate_is_input_error_naming_the_value() {
        // 前方一致や部分一致では解決しない。
        let err = resolve_id(&statuses(), "処理", "--status", "状態").unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Input));
        assert!(err.message.contains("--status"));
        assert!(err.message.contains("\"処理\""));
    }

    #[test]
    fn multiple_matches_are_input_error_listing_ids() {
        let err = resolve_id(&statuses(), "重複", "--status", "状態").unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Input));
        assert!(err.message.contains("\"重複\""));
        assert!(err.message.contains("7, 8"));
    }
}

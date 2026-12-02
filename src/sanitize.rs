//! 表示の安全化: 制御文字の無害化と、ユーザー情報の絞り込み。

use serde_json::Value;

/// 改行とタブ以外の制御文字を `\u{1b}` の形の見える表記に置き換える。
/// 他人が書いた文字列を端末に出す前に通す。
pub fn sanitize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() && c != '\n' && c != '\t' {
            out.push_str(&format!("\\u{{{:x}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// ユーザー情報に残すキー。
const USER_FIELDS: [&str; 3] = ["id", "userId", "name"];

/// 応答を入れ子の奥までたどり、キー `userId` を持つ object（ユーザー情報）を `id`、`userId`、`name` だけにする。
/// 実 Backlog でユーザー情報の object だけが `userId` を持つことを確かめてある（基本設計の「確認済みの事実」）。
pub fn narrow_users(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if map.contains_key("userId") {
                map.retain(|key, _| USER_FIELDS.contains(&key.as_str()));
            } else {
                map.values_mut().for_each(narrow_users);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(narrow_users),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{narrow_users, sanitize};
    use serde_json::json;

    #[test]
    fn replaces_escape_and_other_control_characters() {
        assert_eq!(sanitize("a\u{1b}[31mb"), "a\\u{1b}[31mb");
        assert_eq!(
            sanitize("\r\u{7}\u{7f}\u{9b}"),
            "\\u{d}\\u{7}\\u{7f}\\u{9b}"
        );
    }

    #[test]
    fn keeps_newline_tab_japanese_and_emoji() {
        let text = "行1\n\t日本語 👍 👨‍👩‍👧 🇯🇵";
        assert_eq!(sanitize(text), text);
    }

    fn user(id: u64) -> serde_json::Value {
        json!({
            "id": id,
            "userId": format!("u{id}"),
            "name": "名前",
            "mailAddress": "someone@example.com",
            "roleType": 1,
            "lang": "ja",
            "keyword": "k",
            "lastLoginTime": "2026-12-01T00:00:00Z",
            "nulabAccount": { "nulabId": "n", "name": "名前", "uniqueId": "x", "iconUrl": "i" }
        })
    }

    fn narrowed(id: u64) -> serde_json::Value {
        json!({ "id": id, "userId": format!("u{id}"), "name": "名前" })
    }

    #[test]
    fn narrows_user_objects_at_any_depth() {
        let mut value = json!({
            "createdUser": user(1),
            "stars": [{ "id": 9, "presenter": user(2) }],
            "items": [[{ "deep": { "user": user(3) } }]],
            "assignee": null
        });
        narrow_users(&mut value);
        assert_eq!(
            value,
            json!({
                "createdUser": narrowed(1),
                "stars": [{ "id": 9, "presenter": narrowed(2) }],
                "items": [[{ "deep": { "user": narrowed(3) } }]],
                "assignee": null
            })
        );
        let mut list = json!([user(4), user(5)]);
        narrow_users(&mut list);
        assert_eq!(list, json!([narrowed(4), narrowed(5)]));
    }

    #[test]
    fn keeps_objects_without_user_id() {
        let original = json!({
            "status": { "id": 1, "projectId": 2, "name": "未対応", "color": "#ed8077", "displayOrder": 1000 },
            "nulabAccount": { "nulabId": "n", "name": "名前", "uniqueId": "x", "iconUrl": "i" },
            "space": { "spaceKey": "s", "name": "n", "lang": "ja", "ownerId": 1 },
            "changeLog": [{ "field": "status", "originalValue": "未対応", "newValue": "処理中" }],
            "mail": "plain@example.com"
        });
        let mut value = original.clone();
        narrow_users(&mut value);
        assert_eq!(value, original);
    }
}

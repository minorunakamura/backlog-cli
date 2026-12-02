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

#[cfg(test)]
mod tests {
    use super::sanitize;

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
}

//! 添付ファイルの、通信をしない処理（`bl` と `bl-cli` に共通）: 送る名前の決定、本文への画像の記述の追加、ファイルの検査、保存。

use std::collections::HashSet;
use std::fs::File;
use std::path::{Path, PathBuf};

use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use crate::Error;
use crate::tui::markdown::body_links;
use crate::tui::state::{Attachment, LinkTarget};

/// Backlog が本文の中に画像として出す形式の名前か（拡張子は大文字と小文字を区別しない）。
pub fn is_image(name: &str) -> bool {
    let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    matches!(extension.as_deref(), Some("png" | "jpg" | "jpeg" | "gif"))
}

/// 送れるファイルの大きさの上限（Backlog の上限。50 MiB）。
const MAX_FILE_SIZE: u64 = 50 * 1024 * 1024;

/// 送信の前に確かめた、付けるファイル。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFile {
    pub path: PathBuf,
    /// 手元の名前。
    pub name: String,
    /// 大きさ（バイト）。
    pub size: u64,
}

/// 付けるファイルを送信の前に確かめる。通常のファイルでない、読めない、空、上限より大きいときは入力エラー。
pub fn check_file(path: &Path) -> Result<LocalFile, Error> {
    let error =
        |reason: String| Error::input(format!("添付するファイル {} {reason}", path.display()));
    let unreadable = |e: std::io::Error| error(format!("を読めません: {e}"));
    let metadata = path.metadata().map_err(unreadable)?;
    // 名前付きパイプは開くと止まるので、開く前に確かめる。
    let Some(name) = path.file_name().filter(|_| metadata.is_file()) else {
        return Err(error("は通常のファイルではありません".into()));
    };
    File::open(path).map_err(unreadable)?;
    match metadata.len() {
        0 => Err(error("は空です".into())),
        size if size > MAX_FILE_SIZE => Err(error(format!(
            "は大きすぎます（{size} バイト。上限は {MAX_FILE_SIZE} バイト）"
        ))),
        size => Ok(LocalFile {
            path: path.to_path_buf(),
            name: name.to_string_lossy().into_owned(),
            size,
        }),
    }
}

/// 添付の入力欄の `input`（手入力か、端末へのドロップの貼付け）が指すファイルのパス。`home` は先頭の `~/` の行き先。
/// 全体がそのままファイルとしてあれば 1 件。なければ、シェルと同じ書き方（空白区切り、`'…'`、`"…"`、`\`）を解いて分ける。
pub fn read_paths(input: &str, home: Option<&Path>) -> Vec<PathBuf> {
    let expanded = |path: &str| match (path.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    };
    let whole = expanded(input);
    if whole.is_file() {
        return vec![whole];
    }
    let mut paths = Vec::new();
    let mut path: Option<String> = None;
    let mut quote = None;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '\'' | '"') => {
                quote = Some(c);
                path.get_or_insert_default();
            }
            (None, c) if c.is_ascii_whitespace() => paths.extend(path.take()),
            // シェルと同じく、`'…'` の中の `\` はただの文字、`"…"` の中では `"` と `\` の前だけで効く。
            (None, '\\') | (Some('"'), '\\')
                if quote.is_none() || matches!(chars.peek(), Some('"' | '\\')) =>
            {
                path.get_or_insert_default().extend(chars.next());
            }
            (_, c) => path.get_or_insert_default().push(c),
        }
    }
    paths.extend(path);
    paths.iter().map(|path| expanded(path)).collect()
}

/// 課題の応答 `issue` の添付の名前。
pub fn names_in_issue(issue: &Value) -> Vec<String> {
    issue
        .get("attachments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| Some(a.get("name")?.as_str()?.to_string()))
        .collect()
}

/// Backlog に送る名前。`files` は 1 回の送信で付けるファイルの名前、`existing` は課題の添付の名前。
/// 同じ送信の中で画像の名前が重なれば入力エラー（本文の記述は名前だけで画像を指すため）。
pub fn send_names(files: &[String], existing: &[String]) -> Result<Vec<String>, Error> {
    let files: Vec<String> = files.iter().map(|name| clean_name(name)).collect();
    let mut images = HashSet::new();
    if let Some(name) = files
        .iter()
        .find(|name| is_image(name) && !images.insert(name.to_lowercase()))
    {
        return Err(Error::input(format!(
            "同じ名前の画像（{name}）は 1 回の送信で 1 つだけ付けられます。ファイルの名前を変えてください"
        )));
    }
    let mut taken: HashSet<String> = existing.iter().map(|name| name.to_lowercase()).collect();
    let mut free_name = |name: String| {
        (0..)
            .map(|n| numbered_file_name(&name, n))
            .find(|name| taken.insert(name.to_lowercase()))
            .expect("番号は重なりうる名前の数より多い")
    };
    Ok(files.into_iter().map(&mut free_name).collect())
}

/// 合成形（NFC）にそろえ、送信のヘッダーを壊す文字と、画像の記述を壊す `[` `]` を `_` にした名前。
fn clean_name(name: &str) -> String {
    let image = is_image(name);
    name.nfc()
        .map(|c| match c {
            '\\' => '_',
            '[' | ']' if image => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect()
}

/// Markdown の本文に添付の画像 `name` を出す記述。
pub fn image_reference(name: &str) -> String {
    format!("![image][{name}]")
}

/// `body` に、送る名前 `names` の画像の記述を足した本文。足すものがなければ `body` のまま。Markdown のプロジェクトだけで使う。
pub fn with_image_references(body: &str, names: &[String]) -> String {
    // pulldown-cmark は `![..][名前]` の名前の空白を 1 つにまとめ、前後を削って返す。
    let collapsed = |name: &str| name.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let images: Vec<Attachment> = names
        .iter()
        .filter(|name| is_image(name))
        .flat_map(|name| [name.clone(), collapsed(name)])
        .map(|name| Attachment {
            name,
            ..Attachment::default()
        })
        .collect();
    // macOS から貼った名前は分解形のことがある。
    let composed: String = body.nfc().collect();
    let links = body_links(&composed, true, &[], "", "", &images);
    let is_referenced = |image: &str| {
        let collapsed = collapsed(image);
        links.iter().any(|l| {
            matches!(&l.target, LinkTarget::Attachment { name, .. } if name == image || *name == collapsed)
        })
    };
    let references: Vec<String> = names
        .iter()
        .filter(|name| is_image(name) && !is_referenced(name))
        .map(|name| image_reference(name))
        .collect();
    if references.is_empty() {
        return body.to_string();
    }
    let gap = if body.is_empty() || body.ends_with("\n\n") || body.ends_with("\n\r\n") {
        ""
    } else if body.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    format!("{body}{gap}{}", references.join("\n"))
}

/// 同じ名前があるときの `n` 番目の名前（`a.png` → `a (1).png`）。番号は拡張子の前に入れる。
pub fn numbered_file_name(name: &str, n: u32) -> String {
    match name.rsplit_once('.') {
        _ if n == 0 => name.to_string(),
        // 先頭のドットだけの名前（`.bashrc`）は拡張子なしとして扱う。
        Some((stem, extension)) if !stem.is_empty() => format!("{stem} ({n}).{extension}"),
        _ => format!("{name} ({n})"),
    }
}

/// `dir` に添付の名前のファイルを新しく作り、`write` で書く。`dir` は作らない。
/// 同じ名前があれば番号を付ける（`create_new` で開くので、競合しても上書きしない）。失敗したら書きかけを消す。
/// 手元の理由の失敗は入力エラー、`write` の失敗はそのまま返す。
pub fn save_new_file(
    dir: &Path,
    name: &str,
    write: impl FnOnce(&mut File) -> Result<(), Error>,
) -> Result<PathBuf, Error> {
    let name = download_file_name(name)?;
    if !dir.is_dir() {
        return Err(Error::input(format!(
            "保存先がありません（{}）",
            dir.display()
        )));
    }
    for n in 0..u32::MAX {
        let path = dir.join(numbered_file_name(name, n));
        let mut file = match File::create_new(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(Error::input(format!(
                    "{} を作れません（{e}）",
                    path.display()
                )));
            }
        };
        let result = write(&mut file).and_then(|_| {
            file.sync_all()
                .map_err(|e| Error::input(format!("書込みに失敗しました（{e}）")))
        });
        return match result {
            Ok(()) => Ok(path),
            Err(err) => {
                drop(file);
                let _ = std::fs::remove_file(&path);
                Err(err)
            }
        };
    }
    Err(Error::input(format!(
        "{name} の番号付きの名前が空いていません"
    )))
}

/// 添付の名前から、保存するファイル名（`/` より後ろの最後の部分）を決める。空、`.`、`..` はエラー。
fn download_file_name(name: &str) -> Result<&str, Error> {
    let last = name.rsplit('/').next().unwrap_or_default();
    if matches!(last, "" | "." | "..") {
        return Err(Error::input(format!(
            "添付の名前（{name}）からファイル名を決められません"
        )));
    }
    Ok(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    fn sent(files: &[&str], existing: &[&str]) -> Vec<String> {
        send_names(&strings(files), &strings(existing)).unwrap()
    }

    #[test]
    fn numbered_file_name_puts_the_number_before_the_extension() {
        assert_eq!(numbered_file_name("c.png", 0), "c.png");
        assert_eq!(numbered_file_name("c.png", 1), "c (1).png");
        assert_eq!(numbered_file_name("a.tar.gz", 1), "a.tar (1).gz");
        assert_eq!(numbered_file_name("README", 2), "README (2)");
        assert_eq!(numbered_file_name(".bashrc", 1), ".bashrc (1)");
    }

    #[test]
    fn send_names_are_composed() {
        assert_eq!(sent(&["か\u{3099}.txt"], &[]), ["\u{304c}.txt"]);
    }

    #[test]
    fn send_names_replace_control_characters_and_backslashes() {
        assert_eq!(sent(&["a\n\u{7f}\\b\".txt"], &[]), ["a___b\".txt"]);
    }

    #[test]
    fn send_names_replace_brackets_only_in_images() {
        assert_eq!(
            sent(&["a[1].PNG", "a[1].txt"], &[]),
            ["a_1_.PNG", "a[1].txt"]
        );
    }

    #[test]
    fn send_names_take_a_free_number_when_the_issue_has_the_name_in_any_case() {
        assert_eq!(
            sent(
                &["same.png", "log.txt"],
                &["SAME.png", "Same (1).PNG", "log.TXT"]
            ),
            ["same (2).png", "log (1).txt"]
        );
        // 重なりは `[` `]` を変えた後の名前で見る。
        assert_eq!(sent(&["a[1].png"], &["a_1_.png"]), ["a_1_ (1).png"]);
    }

    #[test]
    fn send_names_number_files_that_overlap_in_the_same_send() {
        assert_eq!(
            sent(&["log.txt", "LOG.txt", "log.txt"], &[]),
            ["log.txt", "LOG (1).txt", "log (2).txt"]
        );
        // 番号を付けた名前が、後のファイルの名前と重なるとき。
        assert_eq!(
            sent(&["a.png", "a (1).png"], &["a.png"]),
            ["a (1).png", "a (1) (1).png"]
        );
    }

    #[test]
    fn send_names_reject_images_that_overlap_in_the_same_send() {
        for files in [["a.png", "A.PNG"], ["a[.png", "a].png"]] {
            let err = send_names(&strings(&files), &[]).unwrap_err();
            assert!(matches!(err.kind, ErrorKind::Input), "{files:?}");
        }
    }

    fn referenced(body: &str, names: &[&str]) -> String {
        with_image_references(body, &strings(names))
    }

    #[test]
    fn image_references_are_added_after_a_blank_line_one_per_line() {
        assert_eq!(
            referenced("本文", &["a b.png", "log.txt", "c.JPG"]),
            "本文\n\n![image][a b.png]\n![image][c.JPG]"
        );
        assert_eq!(referenced("本文", &["log.txt"]), "本文");
    }

    #[test]
    fn image_references_keep_a_single_blank_line_after_the_body() {
        let added = "![image][a.png]";
        for (body, gap) in [
            ("", ""),
            ("本文\n", "\n"),
            ("本文\n\n", ""),
            ("本文\r\n\r\n", ""),
        ] {
            assert_eq!(referenced(body, &["a.png"]), format!("{body}{gap}{added}"));
        }
    }

    #[test]
    fn image_references_are_not_added_for_images_the_body_already_refers_to() {
        let body = "前 ![図][a b.png] 後\n\n![](c.png)\n\n`![image][d.png]`";
        assert_eq!(referenced(body, &["a b.png", "c.png"]), body);
        // コードの中と、リンクだけの参照は数えない。
        assert_eq!(
            referenced(body, &["c.png", "d.png"]),
            format!("{body}\n\n![image][d.png]")
        );
        assert_eq!(
            referenced("[図][e.png]", &["e.png"]),
            "[図][e.png]\n\n![image][e.png]"
        );
    }

    #[test]
    fn image_references_match_a_decomposed_name_in_the_body_without_changing_it() {
        let body = "![image][か\u{3099}.png]";
        assert_eq!(referenced(body, &["\u{304c}.png"]), body);
    }

    #[test]
    fn image_references_match_a_name_with_consecutive_spaces() {
        for body in ["![image][a  b.png]", "![](<a  b.png>)"] {
            assert_eq!(referenced(body, &["a  b.png"]), body);
        }
    }

    #[test]
    fn read_paths_keeps_an_existing_file_as_one_path_even_with_spaces_and_quotes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("it's a \\ \"b\".txt");
        std::fs::write(&path, "x").unwrap();
        assert_eq!(read_paths(path.to_str().unwrap(), None), [path]);
    }

    fn paths(input: &str) -> Vec<String> {
        read_paths(input, Some(Path::new("/home/me")))
            .iter()
            .map(|p| p.to_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn read_paths_splits_unquoted_input_at_ascii_spaces() {
        assert_eq!(paths(" /no/a.txt  /no/b.png\n"), ["/no/a.txt", "/no/b.png"]);
        assert_eq!(paths("  "), [""; 0]);
        // macOS のスクリーンショットの名前の狭い空白と、全角の空白では分けない。
        assert_eq!(
            paths("/no/1\u{202f}PM.png /no/a\u{3000}b.png"),
            ["/no/1\u{202f}PM.png", "/no/a\u{3000}b.png"]
        );
    }

    #[test]
    fn read_paths_resolves_quotes_and_escapes() {
        for (input, expected) in [
            (
                r"'/no/a b.png' '/no/c.txt'",
                vec!["/no/a b.png", "/no/c.txt"],
            ),
            (r"'/no/it'\''s \ x.png'", vec![r"/no/it's \ x.png"]),
            (r#""/no/a b.png""#, vec!["/no/a b.png"]),
            (r#""/no/\"q\" \\ \n.png""#, vec![r#"/no/"q" \ \n.png"#]),
            (
                r"/no/a\ b\'\(1\).png /no/c.txt",
                vec!["/no/a b'(1).png", "/no/c.txt"],
            ),
            // 閉じていない引用符は、入力の終わりまで。
            (r"'/no/a b.png", vec!["/no/a b.png"]),
        ] {
            assert_eq!(paths(input), expected, "{input}");
        }
    }

    #[test]
    fn read_paths_expands_a_leading_home() {
        assert_eq!(
            paths("~/a.txt '~/b c.txt' /no/~/d.txt ~x/e.txt"),
            [
                "/home/me/a.txt",
                "/home/me/b c.txt",
                "/no/~/d.txt",
                "~x/e.txt"
            ]
        );
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("a b.txt");
        std::fs::write(&path, "x").unwrap();
        assert_eq!(read_paths("~/a b.txt", Some(home.path())), [path]);
        assert_eq!(read_paths("~/a.txt", None), [Path::new("~/a.txt")]);
    }

    #[test]
    fn check_file_accepts_regular_files_up_to_the_limit() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str, size: u64| {
            let path = dir.path().join(name);
            File::create(&path).unwrap().set_len(size).unwrap();
            path
        };
        let max = file("max.bin", 52_428_800);
        assert_eq!(
            check_file(&max).unwrap(),
            LocalFile {
                path: max,
                name: "max.bin".to_string(),
                size: 52_428_800,
            }
        );
        let locked = file("locked.txt", 1);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        for (path, reason) in [
            (dir.path().join("missing.txt"), "を読めません"),
            (dir.path().to_path_buf(), "通常のファイルではありません"),
            (locked, "を読めません"),
            (file("empty.txt", 0), "空です"),
            (file("over.bin", 52_428_801), "大きすぎます"),
        ] {
            let err = check_file(&path).unwrap_err();
            assert!(matches!(err.kind, ErrorKind::Input));
            assert!(err.message.contains(reason), "{}", err.message);
        }
    }

    #[test]
    fn download_file_name_uses_only_the_last_part() {
        assert_eq!(download_file_name("a/b/c.png").unwrap(), "c.png");
        assert_eq!(download_file_name("../x.png").unwrap(), "x.png");
        assert_eq!(download_file_name("c.png").unwrap(), "c.png");
        // `\` は区切りとして扱わない（`/` を含まないので保存先の外は指さない）。
        assert_eq!(download_file_name("a\\b.png").unwrap(), "a\\b.png");
    }

    #[test]
    fn download_file_name_rejects_empty_dot_and_dot_dot() {
        for name in ["dir/", "..", ".", "", "a/..", "a/."] {
            let err = download_file_name(name).unwrap_err();
            assert!(matches!(err.kind, ErrorKind::Input), "{name}");
        }
    }

    #[test]
    fn save_new_file_writes_the_content_and_numbers_instead_of_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let write = |data: &'static [u8]| {
            move |file: &mut File| {
                use std::io::Write as _;
                file.write_all(data).unwrap();
                Ok(())
            }
        };
        let first = save_new_file(dir.path(), "a/../b/c.png", write(b"one")).unwrap();
        assert_eq!(first, dir.path().join("c.png"));
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        let second = save_new_file(dir.path(), "c.png", write(b"two")).unwrap();
        assert_eq!(second, dir.path().join("c (1).png"));
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        assert_eq!(std::fs::read(&second).unwrap(), b"two");
        let third = save_new_file(dir.path(), "c.png", write(b"3")).unwrap();
        assert_eq!(third, dir.path().join("c (2).png"));
    }

    #[test]
    fn save_new_file_does_not_create_a_missing_directory() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("Downloads");
        let err = save_new_file(&missing, "c.png", |_| Ok(())).unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Input));
        assert!(
            err.message.starts_with("保存先がありません"),
            "{}",
            err.message
        );
        assert!(!missing.exists());
    }

    #[test]
    fn save_new_file_removes_the_partial_file_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let err = save_new_file(dir.path(), "c.png", |file| {
            use std::io::Write as _;
            file.write_all(b"partial").unwrap();
            Err(Error::network("途中で切れました"))
        })
        .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.message, "途中で切れました");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn save_new_file_rejects_a_name_outside_the_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert!(save_new_file(dir.path(), "a/..", |_| Ok(())).is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

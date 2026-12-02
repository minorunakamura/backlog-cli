# backlog-cli

Nulab Backlog を端末から操作する道具。人が使う TUI `bl` と、コーディングエージェントが使う非対話 CLI `bl-cli` の2つの実行ファイルからなる。

現在の状態: `bl-cli` の一覧コマンドだけがある。`bl` は起動するだけで、まだ何もしない。

## 導入

Rust（`rust-toolchain.toml` の版）が必要。

```sh
cargo install --path .
```

`bl` と `bl-cli` が `~/.cargo/bin` に入る。

## 設定

### 共通設定

`$XDG_CONFIG_HOME/backlog/config.json`（`XDG_CONFIG_HOME` が未設定なら `~/.config/backlog/config.json`）。自動では作らないので、手で置く。

```json
{
  "profiles": {
    "default": { "spaceUrl": "https://example.backlog.com", "apiKeyEnv": "BACKLOG_API_KEY" }
  }
}
```

- `profiles` のキーが profile 名。`--profile <name>` で選び、省略時は `default`。
- `spaceUrl` は `https://` で始める。
- API key は設定に書かない。`apiKeyEnv` に書いた名前の環境変数に入れておく（例: `export BACKLOG_API_KEY=...`）。
- 次は設定エラーになる: 指定した profile がない、環境変数が未設定か空、JSON が壊れている、知らないキーがある、`spaceUrl` が `https://` で始まらない。別の profile へは切り替えない。

### 作業ディレクトリの設定

コマンドを実行したディレクトリの `.backlog/settings.json`（省略可。親ディレクトリは探さない）。

```json
{
  "project": "MYAPP",
  "issue": {
    "create": { "issueType": "タスク", "priority": "中", "assignee": "self" },
    "list": { "status": ["未対応", "処理中"] }
  }
}
```

- `project`: `-p/--project` を省略したときのプロジェクト。
- `issue.create`、`issue.list.status` は、課題の操作を足す版で使う。現在は読み込むだけ。
- 知らないキーは設定エラーになる。

## bl-cli

TTY でも対話はしない。共通オプション `--profile <name>` と `--json` は、どの位置にも置ける。値が空文字のフラグ（`--profile ""` など）は入力エラーで、送信しない。

| コマンド | 内容 | 入力 |
| --- | --- | --- |
| `bl-cli project list` | 参加プロジェクト | なし |
| `bl-cli priority list` | 優先度 | なし |
| `bl-cli resolution list` | 完了理由 | なし |
| `bl-cli issue-type list` | 種別 | `-p/--project <キーか ID>` |
| `bl-cli status list` | 状態 | `-p/--project <キーか ID>` |
| `bl-cli milestone list` | マイルストーン | `-p/--project <キーか ID>` |

`-p` がなければ作業ディレクトリの設定の `project` を使う。どちらもなければ入力エラー。

### 固定表示

1行に1件、タブ区切りで出す。`project list` は `ID  キー  名前`、他は `ID  名前`。制御文字（改行とタブを除く）は `\u{1b}` の形に置き換えて出す。

### JSON

成功は標準出力に1文書。一覧は API の配列をそのまま `items` に入れる。

```json
{"items":[...]}
```

失敗は標準エラーに1文書。`status` と `errors` は Backlog が応答したときだけ付く。

```json
{"error":{"kind":"api","message":"...","status":404,"errors":[{"code":6,"message":"...","moreInfo":""}]}}
```

| `kind` | 意味 |
| --- | --- |
| `input` | 引数の誤り |
| `config` | 設定、profile、環境変数 |
| `api` | Backlog が拒否した |
| `network` | 通信、時間切れ、読めない応答 |

引数の文法エラー（知らないコマンドやフラグなど）は、`--json` があっても通常の文面で標準エラーに出る。`--json` がないときの失敗は、標準エラーに日本語の文で出る。

### 終了コード

| 値 | 意味 |
| --- | --- |
| `0` | 成功 |
| `1` | 設定、API、通信の失敗 |
| `2` | 入力エラー（引数の文法エラーを含む） |

## 開発

正式なチェックは次の3つ。CI（`.github/workflows/ci.yml`）も同じものを実行する。

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

実動作の確認手順は `.pi/skills/verify-project/`（Pi の project Skill）にある。

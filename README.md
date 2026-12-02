# backlog-cli

Nulab Backlog を端末から操作する道具。人が使う TUI `bl` と、コーディングエージェントが使う非対話 CLI `bl-cli` の2つの実行ファイルからなる。

現在の状態: `bl-cli` の一覧コマンド、課題の検索、課題とコメントの閲覧がある。書込みはまだない。`bl` は起動するだけで、まだ何もしない。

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
- `issue.list.status`: `bl-cli issue list` と `issue mine` で、状態の指定がないときの状態（名前）。値は状態の名前で、`all` は特別扱いしない（`--status all` だけが解除）。`--project all` では使わない。
- `issue.create`: 課題の作成を足す版で使う。現在は読み込むだけ。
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
| `bl-cli user list` | プロジェクトのユーザー | `-p/--project <キーか ID>` |
| `bl-cli milestone list` | マイルストーン | `-p/--project <キーか ID>` |
| `bl-cli issue list [keyword]` | 課題の検索（1ページ） | 後述の「課題の検索」 |
| `bl-cli issue mine [keyword]` | 自分が担当の課題の検索 | `issue list` から `--assignee`、`--assignee-id` を除いたもの |
| `bl-cli issue view <課題>` | 課題の詳細 | 課題のキーか ID |
| `bl-cli issue comment list <課題>` | コメントの一覧（変更履歴を含む） | 課題のキーか ID、`--limit <1〜100>`（既定20）、`--min-id <ID>`、`--max-id <ID>`、`--order asc\|desc`（既定 `desc`） |
| `bl-cli issue comment view <課題> <コメントID>` | コメントの詳細 | 課題のキーか ID、コメントの ID |

`-p` がなければ作業ディレクトリの設定の `project` を使う。どちらもなければ入力エラー。課題が空文字のときも入力エラー。`--min-id` と `--max-id` は境界の ID 自体を含まない。`--limit` の範囲外や `--order` の誤りは引数の文法エラー。

### 課題の検索

`issue list [keyword]` は、条件に合う課題を更新日時の降順で1ページだけ返す。`issue mine [keyword]` は担当者を `self` に固定したもの。

| フラグ | 内容 |
| --- | --- |
| `-p/--project <キーか ID>` | 対象のプロジェクト。`all` で全参加プロジェクトの横断検索。省略時は作業ディレクトリの設定の `project` |
| `--status <名前>`、`--status-id <ID>` | 状態。反復可。`--status all` で状態の条件を外す |
| `--assignee <名前>`、`--assignee-id <ID>` | 担当者（`issue list` だけ）。反復可。`--assignee self` は profile の API key のユーザー |
| `--milestone <名前>`、`--milestone-id <ID>` | マイルストーン。反復可 |
| `--limit <1〜100>` | 件数（既定20）。範囲外は引数の文法エラー |
| `--offset <n>` | 開始位置（既定0） |

- 同じ項目の指定は OR、項目どうしは AND。名前と ID は混在できる（例 `--status 未対応 --status-id 2`）。
- 名前は、プロジェクトの一覧（状態、ユーザー、マイルストーン）の `name` との完全一致で ID にする。候補がないときと複数あるときは、どのフラグのどの値かを示して入力エラー（終了コード 2）。名前の解決に要る一覧だけを取得し、ID だけの指定では一覧を取得しない。
- 状態の指定がないときは、作業ディレクトリの設定の `issue.list.status` を使う（名前の誤りは `issue.list.status` の値として入力エラー）。`--status all` で解除する。`--status all` と他の状態の指定は同時に使えない。
- `--project all` では、キーワードか `self`（`--assignee self` か `issue mine`）が必須。状態（`--status all` を含む）、マイルストーン、`self` 以外の担当者（`--assignee-id` を含む）は指定できない。作業ディレクトリの設定（`project`、`issue.list.status`）は使わない。
- キーワードや各フラグの値が空文字なら入力エラー。

### ユーザー情報の絞り込み

固定表示と JSON のどちらでも、応答の中のユーザー情報（キー `userId` を持つ object）を、入れ子の奥まで探して `id`、`userId`、`name` の3項目だけにする。メールアドレスなどは出さない。課題の本文やコメントの本文に書かれた文字列は、そのまま出す。

### 固定表示

制御文字（改行とタブを除く）は `\u{1b}` の形に置き換えて出す。本文は整形しない。

一覧は1行に1件、タブ区切りで出す。`project list` は `ID  キー  名前`、`user list` は `ID  userId  名前`、他は `ID  名前`。

`issue list` と `issue mine` は1行に1課題、`キー  状態  担当者  更新日時  件名` をタブ区切りで出す。状態と担当者は名前、担当者がなければ空。日時は API の値のまま。全体の件数は出さない（`--json` の `total` で得る）。

`issue view` は、`見出し: 値` の行（キー、件名、種別、状態、優先度、完了理由、担当者、マイルストーン、開始日、期限日、作成者、作成日時、更新者、更新日時）、空行、本文の原文の順に出す。値がない項目は空になる。名前を持つ項目（状態、担当者など）は名前を出す。日時は API の値のまま。

```text
キー: PROJ-1
件名: 件名
状態: 処理中
担当者: 名前
...

本文
```

`issue comment list` と `issue comment view` は、コメントごとに次を出す。一覧ではコメントの間に空行を入れ、`--order` の順に並べる。

```text
--- コメント <ID> / <作成者の名前> / <作成日時>
<項目名>: <変更前> -> <変更後>
本文
```

変更履歴（`changeLog`）は1件1行。項目名は API の値のまま（期限日は `limitDate`、担当者は `assigner` など）。本文が null で変更履歴だけのコメントも、見出し行と変更履歴の行を出す。

### JSON

成功は標準出力に1文書。一覧（`issue comment list` を含む）は API の配列を `items` に入れる。`issue view` と `issue comment view` は API の応答 object を出す。どちらもユーザー情報は絞ってあり、他はそのまま。

```json
{"items":[...]}
```

`issue list` と `issue mine` は、課題の配列に、指定の `offset`、`limit` と、同じ条件の全体の件数 `total` を添える。

```json
{"items":[...],"offset":0,"limit":20,"total":123}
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

# backlog-cli

Nulab Backlog を端末から操作する道具。人が使う TUI `bl` と、コーディングエージェントが使う非対話 CLI `bl-cli` の2つの実行ファイルからなる。

現在の状態: `bl-cli` の全コマンド（一覧、課題の検索、課題とコメントの閲覧、課題の作成と更新、コメントの追加と更新）がある。`bl` はスペース名とプロジェクト一覧、課題一覧（ページ移動、再取得）と課題の詳細（本文、ブラウザで開く）を表示する。コメント、検索、書込みはまだない。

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

- `project`: `-p/--project` を省略したときのプロジェクト。`bl` では起動時に選択済みにして課題一覧を取得する。
- `issue.list.status`: `bl-cli issue list` と `issue mine` で、状態の指定がないときの状態（名前）。`bl` の課題一覧の状態の条件にもなる。値は状態の名前で、`all` は特別扱いしない（`--status all` だけが解除）。`--project all` では使わない。
- `issue.create`: `bl-cli issue create` の既定値。`issueType`（種別の名前）、`priority`（優先度の名前）、`assignee`（担当者の名前か `self`）。同じ項目のフラグ（名前か ID）があれば、その項目の設定は使わない。`issue update` には使わない。
- 知らないキーは設定エラーになる。

## bl

```sh
bl [--profile <name>]
```

スペース名とプロジェクト一覧を出す。プロジェクトを選ぶと、その課題一覧を更新日時の降順で1ページ20件ずつ出す。列は `キー  状態  担当者  更新日時  件名`（日時は API の値のまま）。

課題一覧の下に、選択中の課題の詳細を出す。選択を動かすと、その課題の詳細を取得して切り替える。

- 詳細は件名、種別、状態、優先度、担当者、作成者、作成日時と更新日時（JST、`2026-12-01 09:00` の形）と本文。
- 本文は、プロジェクトの文字の書式（`textFormattingRule`）が Markdown なら整形して出す（見出し、リスト、表、コードブロックなど。画像や参照先は取得せず文字で出す）。Backlog 記法のプロジェクトでは、変換せず原文のまま出す。
- 長い本文は、詳細のパネルにフォーカスを移してスクロールする。
- 詳細の取得は選択の移動ごとに行う。取得中に別の課題へ移ったときは、前の課題の応答を捨てる。
- `o` で、選択中の課題を既定のブラウザで開く（macOS の `open` に `<spaceUrl>/view/<課題キー>` を渡す）。

- profile は `bl-cli` と同じ共通設定から選ぶ（省略時は `default`）。設定の誤り（profile がない、API key の環境変数がないなど）は、画面を切り替える前に標準エラーに日本語の文で出して終了する（終了コードは `bl-cli` と同じ）。
- 作業ディレクトリの設定（起動したディレクトリの `.backlog/settings.json`）:
  - `project` があれば、起動時にそのプロジェクトを選択済みにして課題一覧を取得する。
  - `issue.list.status` があれば、課題一覧をその状態（名前の完全一致。`all` も状態の名前として扱う）に絞る。名前の誤りは画面の下の行にエラーとして出る。
- 訪問済みのページは選択位置ごと覚えていて、戻ったときに取得し直さない。再取得（`r`）とプロジェクトの切替で捨てる。
- 再取得や取得が失敗したときは、表示中の内容を残し、画面の下の行にエラーを出す。自動では再送しない（Backlog の課題一覧には1分あたりの回数の制限があり、超えると HTTP 429 のエラーになる。少し待って `r` で取り直す）。
- 他人が書いた名前、件名、本文の制御文字は、`\u{1b}` の形に置き換えて出す（本文の改行とタブは保つ。タブは空白4つで出す）。
- 環境変数 `NO_COLOR` に空でない値があれば、色を使わない（選択行は反転、フォーカスは太字で示す）。
- 端末が 60 桁 x 12 行より小さいときは、広げるよう促す案内だけを出す。広げると元の画面に戻る。

### キー

| キー | 操作 |
| --- | --- |
| `↑` `↓`（`k` `j`） | 選択を動かす（フォーカスのあるパネル）。詳細のパネルでは本文を1行ずつスクロールする |
| `PageUp`、`PageDown` | 詳細のパネルで、本文を10行ずつスクロールする |
| `Enter` | プロジェクト一覧で、選んだプロジェクトの課題一覧を出す（表示中のプロジェクトなら課題一覧へ移るだけ） |
| `Tab`、`Shift+Tab` | フォーカスを プロジェクト一覧 → 課題一覧 → 詳細 の順（`Shift+Tab` は逆順）に切り替える |
| `Esc` | プロジェクト一覧へ戻る |
| `→`（`n`） | 課題一覧の次のページ |
| `←`（`p`） | 課題一覧の前のページ |
| `r` | フォーカスのあるパネルを取得し直す（プロジェクト一覧ならスペース名とプロジェクト一覧、課題一覧なら表示中のページと件数、詳細なら選択中の課題の詳細） |
| `o` | 課題一覧か詳細のパネルで、選択中の課題を既定のブラウザで開く |
| `q`、`Ctrl+C` | 終了する。端末は元の状態に戻る |

ページの移動は、取得中は受け付けない。パネルのタイトルに `取得中` と、課題一覧のページ番号と件数を出す。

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
| `bl-cli issue create` | 課題の作成 | 後述の「課題の作成と更新」 |
| `bl-cli issue update <課題>` | 課題の部分更新 | 後述の「課題の作成と更新」 |
| `bl-cli issue comment list <課題>` | コメントの一覧（変更履歴を含む） | 課題のキーか ID、`--limit <1〜100>`（既定20）、`--min-id <ID>`、`--max-id <ID>`、`--order asc\|desc`（既定 `desc`） |
| `bl-cli issue comment view <課題> <コメントID>` | コメントの詳細 | 課題のキーか ID、コメントの ID |
| `bl-cli issue comment add <課題>` | コメントの追加（状態・担当者・完了理由の変更つきも） | 後述の「コメントの追加と更新」 |
| `bl-cli issue comment update <課題> <コメントID>` | 自分のコメントの本文の更新 | 後述の「コメントの追加と更新」 |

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

### 課題の作成と更新

`issue create` は `POST /issues`、`issue update <課題>` は `PATCH /issues/<課題>` を1回だけ送る。自動で再送しない。

| フラグ | create | update | 内容 |
| --- | --- | --- | --- |
| `-p/--project <キーか ID>` | ○ | — | 省略時は作業ディレクトリの設定の `project` |
| `--title <件名>` | 必須 | ○ | 件名 |
| `--body <本文>`、`--body-file <path>` | ○ | ○ | 本文。`--body-file -` は標準入力。前後の空白と改行は削らない。2つは同時に使えない |
| `--issue-type <名前>`、`--issue-type-id <ID>` | ○ | ○ | 種別 |
| `--priority <名前>`、`--priority-id <ID>` | ○ | ○ | 優先度 |
| `--status <名前>`、`--status-id <ID>` | — | ○ | 状態 |
| `--resolution <名前>`、`--resolution-id <ID>` | — | ○ | 完了理由 |
| `--assignee <名前>`、`--assignee-id <ID>` | ○ | ○ | 担当者。`--assignee self` は profile の API key のユーザー |
| `--start-date <yyyy-MM-dd>`、`--due-date <yyyy-MM-dd>` | ○ | ○ | 開始日、期限日 |
| `--milestone <名前>`、`--milestone-id <ID>` | ○ | ○ | マイルストーン。反復可。更新では指定した集合に置き換える |
| `--clear <項目>` | — | ○ | 解除。反復可。項目は `assignee`、`resolution`、`start-date`、`due-date`、`milestones`、`body` |

- 作成では種別と優先度が必須。フラグにも作業ディレクトリの設定（`issue.create`）にもなければ入力エラー。
- 更新は指定した項目だけを送る。現在の値は取得しない。何も指定がなければ入力エラー。
- 名前は完全一致で ID にする（種別、状態、担当者、マイルストーンはプロジェクトの一覧、優先度と完了理由はスペースの一覧）。候補がないときと複数あるときは入力エラー。ID だけなら一覧を取得しない。更新でプロジェクトの一覧が要るときは、課題を取得してプロジェクトを得る。
- 次は入力エラー（終了コード 2）で、送信しない: 値が空文字のフラグ、空の本文（引数、ファイル、標準入力のどれでも。本文を消すのは `--clear body` だけ）、同じ項目の名前と ID の併用、`--body` と `--body-file` の併用、同じ項目の値の指定と `--clear` の併用。
- プロジェクトの「チャートを使用する」が無効なとき（Backlog の仕様。開始日はスタンダードプラン以上）、Backlog は開始日（`--start-date`、`--clear start-date`）を無視し、エラーにならない。
- 成功の出力は、`--json` なら API の応答の課題 object（ユーザー情報は絞る）、固定表示は `issue view` と同じ形。

### コメントの追加と更新

`issue comment add <課題>` はコメントを1件追加する。`issue comment update <課題> <コメントID>` は自分のコメントの本文を置き換える。どちらも要求を1回だけ送り、自動で再送しない。

| フラグ | add | update | 内容 |
| --- | --- | --- | --- |
| `--body <本文>`、`--body-file <path>` | ○ | 必須 | 本文。`--body-file -` は標準入力。前後の空白と改行は削らない。2つは同時に使えない |
| `--status <名前>`、`--status-id <ID>` | ○ | — | 状態の変更 |
| `--assignee <名前>`、`--assignee-id <ID>` | ○ | — | 担当者の変更。`--assignee self` は profile の API key のユーザー |
| `--resolution <名前>`、`--resolution-id <ID>` | ○ | — | 完了理由の変更。`--resolution-id 0` は有効な値（Backlog の「対応済み」）で、解除ではない |
| `--clear <項目>` | ○ | — | 解除。反復可。項目は `assignee`、`resolution` だけ（他は引数の文法エラー） |

add の送り方:

| 指定 | 要求 | 成功 | 応答（出力） |
| --- | --- | --- | --- |
| 本文だけ | `POST /issues/<課題>/comments`（`content`） | 201 | コメント object |
| 状態・担当者・完了理由の変更か `--clear` が1つでもある（本文はあってもなくてもよい） | `PATCH /issues/<課題>` の1回（本文は `comment`、変更は `statusId`、`assigneeId`、`resolutionId`、解除は空文字） | 200 | 課題 object（コメント ID は含まない） |
| 本文も変更もない | 送信しない | — | 入力エラー |

- 変更つきの追加は、本文と変更を2回の書込みに分けない。Backlog のコメント一覧では、本文と変更履歴（`changeLog`）が同じ1件になる。追加したコメントの ID は `issue comment list <課題> --limit 1` で得る。
- 現在の値は取得せず、指定した項目をそのまま送る。
- 名前は完全一致で ID にする（状態と担当者はプロジェクトの一覧、完了理由はスペースの一覧）。候補がないときと複数あるときは入力エラー。ID だけなら一覧を取得しない。状態か `self` 以外の担当者の名前があるときだけ、課題を取得してプロジェクトを得る。
- update は `PATCH /issues/<課題>/comments/<コメントID>`（`content`）を送る。成功は 200 で、応答はコメント object。対象は自分のコメント（他人のコメントの更新は確かめていない）。
- 次は入力エラー（終了コード 2）で、送信しない: 課題が空文字、値が空文字のフラグ、空の本文（引数、ファイル、標準入力のどれでも）、同じ項目の名前と ID の併用、`--body` と `--body-file` の併用、同じ項目の値の指定と `--clear` の併用、add の本文も変更もない指定、update の本文の指定なし。
- 成功の出力は、`--json` なら API の応答 object 1文書（ユーザー情報は絞る）。固定表示は、コメント object なら `issue comment view` と同じ形、課題 object なら `issue view` と同じ形。

### 書込みの結果

`issue create`、`issue update`、`issue comment add`、`issue comment update` の失敗には、書込みの結果を必ず付ける。

| `write` | 文 | 意味 |
| --- | --- | --- |
| `not_performed` | 書込み: 未実施 | 送信していない（入力、設定、名前の解決の失敗、接続拒否など）か、Backlog が 4xx で拒否した |
| `unknown` | 書込み: 結果不明 | 送信した可能性があり、成功も拒否も確かめられない（送信後の切断、時間切れ、5xx、3xx など） |
| `performed` | 書込み: 実施済み | 成功の応答（作成と本文だけのコメント追加は 201、更新と変更つきのコメント追加とコメントの更新は 200）を受けたが、本文を読めなかった |

`unknown` と `performed` では、同じコマンドを繰り返さず、Backlog で課題の状態を確かめる（作成やコメントの追加なら二重に作られるおそれがある）。書込みの結果は終了コードに反映しない。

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

成功は標準出力に1文書。一覧（`issue comment list` を含む）は API の配列を `items` に入れる。`issue view` と `issue comment view`、書込み（`issue create`、`issue update`、`issue comment add`、`issue comment update`）は API の応答 object を出す（変更つきの `issue comment add` は課題 object、本文だけの `issue comment add` と `issue comment update` はコメント object）。どれもユーザー情報は絞ってあり、他はそのまま。

```json
{"items":[...]}
```

`issue list` と `issue mine` は、課題の配列に、指定の `offset`、`limit` と、同じ条件の全体の件数 `total` を添える。

```json
{"items":[...],"offset":0,"limit":20,"total":123}
```

失敗は標準エラーに1文書。`status` と `errors` は Backlog が応答したときだけ付く。`write` は書込みコマンド（`issue create`、`issue update`、`issue comment add`、`issue comment update`）の失敗だけに付く（前述の「書込みの結果」）。

```json
{"error":{"kind":"api","message":"...","status":404,"errors":[{"code":6,"message":"...","moreInfo":""}],"write":"not_performed"}}
```

| `kind` | 意味 |
| --- | --- |
| `input` | 引数の誤り |
| `config` | 設定、profile、環境変数 |
| `api` | Backlog が拒否した |
| `network` | 通信、時間切れ、読めない応答 |

引数の文法エラー（知らないコマンドやフラグなど）は、`--json` があっても通常の文面で標準エラーに出る。`--json` がないときの失敗は、標準エラーに日本語の文で出る。書込みコマンドでは、文に書込みの結果（`書込み: 未実施` など）を含める。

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

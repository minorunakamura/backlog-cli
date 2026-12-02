# Feature Map

手順と期待結果だけを書く。今回の観測結果と成否は `.pi/verification-evidence/<run>/record.md` に書き、この Map を成功の履歴として使わない。

- 対象: `bl-cli` の一覧（受入の観点 #1）、key の未設定などの設定エラー（観点 #5 の一部）、課題とコメントの閲覧とユーザー情報の絞り込み（観点 #3、#5 の存在しない課題）。
- 対象外（まだ節がない）: 課題の検索（`issue list`、`issue mine`）、書込み、TUI `bl`、配布物。

共通の準備（版の記録、build、隔離した設定、`run-case.sh`、証拠、後始末）は [SKILL.md](../SKILL.md) の手順 1〜5 に従う。以下の `$BL`、`$T`、`$EV`、`$K`（profile の `apiKeyEnv` の名前）はそこで作った変数。

## Work Item #1: CLI の土台と6種の一覧

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。すべて GET。
- 前提: SKILL.md の前提。開発用スペースに参加プロジェクトが1つ以上ある。

### A. 6種の一覧（固定表示と `--json`）

準備: プロジェクトキーを実行時に得る（Map に書かない）。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh   # cd しても使えるよう絶対パス
$R "$EV" project-json "$BL" project list --json
P=$(jq -r '.items[0].projectKey' "$EV/project-json.stdout")
```

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| A1 | `$R "$EV" project-json "$BL" project list --json` | 終了 0。標準出力が1文書 `{"items":[...]}` で、各要素に `id`、`projectKey`、`name`。標準エラーは空 | `jq -e '.items\|type=="array" and length>0 and (.[0]\|has("projectKey"))'`、`.exit`、`.stderr` が0行 |
| A2 | `$R "$EV" project-text "$BL" project list` | 終了 0。1件1行、`ID<TAB>キー<TAB>名前`。行数が A1 の件数と同じ | `wc -l` と `jq '.items\|length'` の比較、`awk -F'\t' '{print NF}'` が 3 |
| A3〜A4 | `priority list`、`resolution list` を固定表示と `--json` で（ケース名 `priority-text`、`priority-json`、`resolution-text`、`resolution-json`） | 終了 0。JSON は `{"items":[...]}` で1件以上、固定表示は `ID<TAB>名前` で行数が件数と同じ | A1、A2 と同じ（列数は 2） |
| A5〜A7 | `issue-type list -p "$P"`、`status list -p "$P"`、`milestone list -p "$P"` を固定表示と `--json` で | 終了 0。JSON は `{"items":[...]}`（`issue-type` と `status` は1件以上。`milestone` は0件でもよい）。固定表示は `ID<TAB>名前` で行数が件数と同じ | A1、A2 と同じ（列数は 2） |
| A8 | `-p` を省略し、作業ディレクトリの設定を使う: `mkdir -p "$T/work/.backlog" && jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json" && (cd "$T/work" && $R "$EV" status-workdir-json "$BL" status list --json)` | 終了 0。A5 の `status list -p "$P" --json` と同じ `items` | `diff <(jq -S .items status-workdir-json.stdout) <(jq -S .items status-json.stdout)` が差分なし |
| A9 | 共通オプションの位置: `$R "$EV" global-position "$BL" --json --profile default status list -p "$P"` | 終了 0、`{"items":[...]}` | `jq -e .items` |

### B. 設定エラー（`config`、終了コード 1）

各ケースは `$T` の下に専用の `XDG_CONFIG_HOME` を作り、そのときだけ環境変数を差し替える。正しい設定 `$T/xdg` は変えない。

```sh
bad() { mkdir -p "$T/$1/backlog"; printf '%s' "$2" > "$T/$1/backlog/config.json"; }
GOOD=$T/xdg/backlog/config.json
bad broken '{"profiles": {'
bad unknown "$(jq -c '.extra = 1' "$GOOD")"
bad http "$(jq -c '.profiles.default.spaceUrl |= sub("^https://"; "http://")' "$GOOD")"
```

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| B1 key 未設定 | `$R "$EV" no-key env -u "$K" "$BL" project list` と、同じく `--json` 付き（`no-key-json`） | 終了 1。固定表示は標準エラーに日本語の文（環境変数名を含む）。JSON は標準エラーに1文書 `{"error":{"kind":"config","message":...}}`、`status` と `errors` なし。標準出力は空。key の値はどこにもない | `.exit`、`jq -e '.error.kind=="config" and (.error\|has("status")\|not)' no-key-json.stderr`、`.stdout` が0行 |
| B2 key が空 | `$R "$EV" empty-key env "$K=" "$BL" project list --json` | B1 の JSON と同じ | 同上 |
| B3 存在しない profile | `$R "$EV" no-profile "$BL" --profile no-such-profile project list --json` | 終了 1、`kind` が `config`。`default` に切り替えて一覧を出さない（標準出力が空） | `.exit`、`jq .error.kind`、`.stdout` が0行 |
| B4 壊れた JSON | `XDG_CONFIG_HOME=$T/broken $R "$EV" broken "$BL" project list --json` | 終了 1、`kind` が `config` | 同上 |
| B5 未知のキー（共通設定） | `XDG_CONFIG_HOME=$T/unknown $R "$EV" unknown-key "$BL" project list --json` | 終了 1、`kind` が `config`、message に未知のキー名 `extra` | 同上と `jq -r .error.message` |
| B6 未知のキー（作業ディレクトリ設定） | `$T/work2/.backlog/settings.json` に `{"projectt":"X"}` を置き、`cd "$T/work2"` で `status list --json` | 終了 1、`kind` が `config` | 同上 |
| B7 https でない spaceUrl | `XDG_CONFIG_HOME=$T/http $R "$EV" http-url "$BL" project list --json` | 終了 1、`kind` が `config`。送信しない | 同上 |

### C. 入力エラーと引数の誤り（終了コード 2）と API エラー

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| C1 project なし | 作業ディレクトリ設定のない `$T` で `cd "$T" && status list --json` | 終了 2。標準エラーに1文書、`kind` が `input` | `.exit`、`jq .error.kind` |
| C2 空の値 | `status list -p "" --json`、`--profile "" project list --json` | 終了 2、`kind` が `input` | 同上 |
| C3 文法エラー | `"$BL" no-such-command --json`、`"$BL" project list --unknown-flag` | 終了 2。標準エラーは clap の文面（`error:` で始まる。JSON ではない） | `.exit`、`head -1 .stderr` |
| C4 固定表示の失敗 | `status list`（C1 と同じ場所、`--json` なし） | 終了 2。標準エラーに日本語の文1行 | `.exit`、`.stderr` |
| C5 API エラー | `status list -p NO-SUCH-PROJECT --json` | 終了 1。標準エラーに1文書、`kind` が `api`、`status` が 404、`errors` が配列 | `jq -e '.error.kind=="api" and .error.status==404 and (.error.errors\|type=="array")'` |

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr`（`run-case.sh` が保存）と `source.txt`、`record.md`。`record.md` には各ケースの期待と観測（終了コード、件数、`kind`）を表で書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- B1、B2 は `env` で子プロセスだけから key を外す。シェルの環境変数を unset しない。
- `cd` する操作は `( cd ... && ... )` の subshell で行い、元のシェルの cwd を変えない。`$R` は A の準備で絶対パスにしてある。
- 固定表示の制御文字の無害化は自動テスト（`src/sanitize.rs`）で確かめる。実 Backlog の名前に制御文字がなければ、ここでは「無害化を通した出力が崩れていない」ことだけを見る。

## Work Item #2: 課題とコメントの閲覧、ユーザー情報の絞り込み

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。すべて GET（書込みはしない）。
- 前提: SKILL.md の前提。開発用スペースの先頭のプロジェクトに課題 `${P}-1` があり、そのコメントが5件以上あり、本文が null で変更履歴だけのコメントを含む。なければ BLOCKED として報告する（課題を作らない）。

### 準備

課題キーとコメント ID は実行時に得る（Map に書かない）。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
$R "$EV" project-json "$BL" project list --json
P=$(jq -r '.items[0].projectKey' "$EV/project-json.stdout")
I=${P}-1
```

### D. ユーザー一覧と課題

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| D1 | `$R "$EV" user-json "$BL" user list -p "$P" --json` と `$R "$EV" user-text "$BL" user list -p "$P"` | 終了 0。JSON は `{"items":[...]}` で1件以上、各要素のキーは `id`、`name`、`userId` の3つだけ。固定表示は1件1行 `ID<TAB>userId<TAB>名前` で行数が件数と同じ | `jq -e '.items\|length>0 and all(keys==["id","name","userId"])'`、`wc -l`、`awk -F'\t' '{print NF}'` が 3 |
| D2 | `user list` を作業ディレクトリの設定で: `jq -n --arg p "$P" '{project:$p}'` を `$T/work/.backlog/settings.json` に置き、`(cd "$T/work" && $R "$EV" user-workdir-json "$BL" user list --json)` | D1 の JSON と同じ `items` | `diff <(jq -S .items user-workdir-json.stdout) <(jq -S .items user-json.stdout)` |
| D3 | `$R "$EV" issue-json "$BL" issue view "$I" --json` | 終了 0。標準出力は課題 object 1文書（`{"items":...}` ではない）で `.issueKey` が `$I`。`createdUser` のキーは3つだけ | `jq -e --arg i "$I" '.issueKey==$i and (.createdUser\|keys==["id","name","userId"])'` |
| D4 | ID で同じ課題: `$R "$EV" issue-id-json "$BL" issue view "$(jq -r .id "$EV/issue-json.stdout")" --json` | D3 と同じ object | `diff <(jq -S . issue-id-json.stdout) <(jq -S . issue-json.stdout)` |
| D5 | `$R "$EV" issue-text "$BL" issue view "$I"` | 終了 0。先頭行が `キー: $I`。`件名:`、`状態:`、`担当者:` などの `見出し: 値` 行、空行、本文の原文。`件名:` の値は D3 の `.summary`、`作成者:` の値は `.createdUser.name` | `head -1`、`grep '^件名: '`、`grep '^作成者: '` と `jq -r` の比較。空行の後が `.description` と一致: `diff <(sed '1,/^$/d' issue-text.stdout) <(jq -r .description issue-json.stdout)` |

### E. コメントの一覧と詳細

```sh
$R "$EV" comments-asc-json "$BL" issue comment list "$I" --order asc --limit 100 --json
ID0=$(jq '.items[0].id' "$EV/comments-asc-json.stdout")
ID3=$(jq '.items[3].id' "$EV/comments-asc-json.stdout")
NULL_ID=$(jq '[.items[]|select(.content==null)][0].id' "$EV/comments-asc-json.stdout")
```

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| E1 既定 | `$R "$EV" comments-json "$BL" issue comment list "$I" --json` | 終了 0。`{"items":[...]}` で件数は min(20, 全件)、ID が降順 | `jq -e '.items\|length<=20 and (map(.id)==(map(.id)\|sort\|reverse))'`、全件（comments-asc-json の件数）との比較 |
| E2 `--limit` | `$R "$EV" comments-limit "$BL" issue comment list "$I" --limit 3 --json` | 3件 | `jq '.items\|length'` |
| E3 `--order asc` | comments-asc-json | ID が昇順 | `jq -e '.items\|map(.id)==(map(.id)\|sort)'` |
| E4 境界 | `$R "$EV" comments-range "$BL" issue comment list "$I" --min-id "$ID0" --max-id "$ID3" --order asc --json` | 2件で、ID は asc の2番目と3番目。境界の `$ID0`、`$ID3` を含まない | `jq -c '.items\|map(.id)'` と `jq -c '.items[1:3]\|map(.id)' comments-asc-json.stdout` の比較 |
| E5 変更履歴だけのコメント | `$R "$EV" comments-asc-text "$BL" issue comment list "$I" --order asc --limit 100` | 終了 0。見出し行 `--- コメント <ID> / <名前> / <日時>` がコメント数と同じだけある。`$NULL_ID` の見出し行の次に `<項目名>: <変更前> -> <変更後>` の行がある | `grep -c '^--- コメント '` と件数の比較、`grep -A1 "^--- コメント $NULL_ID " comments-asc-text.stdout` |
| E6 詳細 | `$R "$EV" comment-json "$BL" issue comment view "$I" "$NULL_ID" --json` と `$R "$EV" comment-text "$BL" issue comment view "$I" "$NULL_ID"` | 終了 0。JSON は object で `.id` が `$NULL_ID`、`createdUser` のキーは3つだけ。固定表示の先頭行が `--- コメント $NULL_ID / ` で始まり、変更履歴の行が続く | `jq -e --argjson c "$NULL_ID" '.id==$c and (.createdUser\|keys==["id","name","userId"])'`、`head -2` |

### F. 失敗

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| F1 存在しない課題 | `$R "$EV" issue-404 "$BL" issue view "${P}-999999" --json` と `$R "$EV" comments-404 "$BL" issue comment list "${P}-999999" --json` | 終了 1。標準エラーに1文書、`kind` が `api`、`status` が 404、`errors` が配列。標準出力は空 | `jq -e '.error.kind=="api" and .error.status==404 and (.error.errors\|type=="array")'` |
| F2 固定表示の失敗 | `$R "$EV" issue-404-text "$BL" issue view "${P}-999999"` | 終了 1。標準エラーに `API エラー:` で始まる日本語の文 | `.exit`、`.stderr` |
| F3 空の課題 | `$R "$EV" empty-issue "$BL" issue view "" --json`、`$R "$EV" empty-issue-comments "$BL" issue comment list "" --json`、`$R "$EV" empty-user-p "$BL" user list -p "" --json` | 終了 2、`kind` が `input` | `.exit`、`jq .error.kind` |
| F4 範囲外と誤り | `--limit 0`、`--limit 101`、`--order foo` をそれぞれ `issue comment list "$I"` に付ける（ケース名 `limit-0`、`limit-101`、`order-foo`） | 終了 2。標準エラーは clap の文面（`error:` で始まる） | `.exit`、`head -1 .stderr` |

### G. ユーザー情報の絞り込み（全出力）

既存の6種の一覧も、この run で固定表示と `--json` の両方を実行する（ケース名 `<種類>-text`、`<種類>-json`。`issue-type`、`status`、`milestone` は `-p "$P"`）。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| G1 JSON のユーザー object | この run の全 `*.stdout` のうち JSON のもの（空でなく `jq -e .` が通るもの。`JS=$(for f in "$EV"/*.stdout; do [ -s "$f" ] && jq -e . "$f" >/dev/null 2>&1 && echo "$f"; done)`） | `userId` を持つ object のキーは `id`、`name`、`userId` の3つだけ。D〜G の成功ケースの JSON がすべて含まれる | `for f in $JS; do jq -e '[..\|objects\|select(has("userId"))\|keys==["id","name","userId"]]\|all' "$f" >/dev/null \|\| echo "NG $f"; done` が何も出さない |
| G2 メールアドレスなし（JSON） | 同上 | 本文（`description`、`content`、`field` が `description` の変更履歴）を除いた文字列に `@` を含むものがない | `jq -c '[del(..\|objects\|select(.field=="description")\|.originalValue, .newValue) \| del(..\|.description?, .content?) \| ..\|strings\|select(contains("@"))]'` が全ファイルで `[]` |
| G3 メールアドレスなし（固定表示） | この run の全 `*-text.stdout` | 一覧と見出し・変更履歴の行に `@` がない。本文の行は対象外 | 一覧（`project`、`priority`、`resolution`、`issue-type`、`status`、`milestone`、`user` の `-text`）は `grep -c @` が 0。`issue-text` は空行より前、コメントは `^--- コメント ` の行に `@` がない。`@` を含む行があれば、本文由来か（JSON の本文に同じ文字列があるか）を確かめて record に書く |

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `source.txt`、`record.md`。`record.md` に各ケースの期待と観測（終了コード、件数、ID の並び、`kind`）を表で書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- 課題を作らない、更新しない。`${P}-1` が前提を満たさないときは BLOCKED。
- `@` の検索で本文を除くのは、本文が利用者の書いた文字列で、絞り込みの対象外のため（基本設計）。

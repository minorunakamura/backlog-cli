# Feature Map

手順と期待結果だけを書く。今回の観測結果と成否は `.pi/verification-evidence/<run>/record.md` に書き、この Map を成功の履歴として使わない。

- 対象: `bl-cli` の一覧（受入の観点 #1）、key の未設定などの設定エラー（観点 #5 の一部）、課題とコメントの閲覧とユーザー情報の絞り込み（観点 #3、#5 の存在しない課題）、課題の検索 `issue list`、`issue mine`（観点 #2）。
- 対象外（まだ節がない）: 書込み（`issue create` など）、TUI `bl`、配布物。複数のプロジェクトにまたがる検索結果（開発用スペースはプロジェクトが1つ）。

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

## Work Item #3: 課題の検索

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli issue list`、`bl-cli issue mine`（`target/debug/bl-cli`）。実 Backlog の `default` profile。製品は GET だけ。
- 書込み: 準備の `scripts/seed-search.sh` だけが、開発用スペースに検証用の課題を作るか直す（件名 `[bl-verify] blverifysearch S1`〜`S3`）。2回目以降は同じ3件を再利用し、期待とずれた項目だけを PATCH する。自分が作った課題以外は変更しない。削除はできないので課題は残る。
- 前提: SKILL.md の前提。先頭のプロジェクトに状態が2つ以上、マイルストーンが2つ以上ある。なければ BLOCKED（状態やマイルストーンを作らない）。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。S1〜S3 の期待は次のとおり（状態1・2は状態一覧の1・2番目、A・B はマイルストーン一覧の1・2番目、自分は認証ユーザー）。

| 課題 | 状態 | 担当者 | マイルストーン |
| --- | --- | --- | --- |
| S1 | 状態1 | 自分 | A |
| S2 | 状態2 | なし | B |
| S3 | 状態2 | 自分 | A、B |

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
SEED=$PWD/.pi/skills/verify-project/scripts/seed-search.sh
$R "$EV" project-json "$BL" project list --json
P=$(jq -r '.items[0].projectKey' "$EV/project-json.stdout")
"$SEED" "$P" | tee "$EV/seed.txt"            # "<S1|S2|S3> <課題キー> <created|updated|unchanged>"
S1=$(awk '$1=="S1"{print $2}' "$EV/seed.txt"); S2=$(awk '$1=="S2"{print $2}' "$EV/seed.txt"); S3=$(awk '$1=="S3"{print $2}' "$EV/seed.txt")
$R "$EV" status-json "$BL" status list -p "$P" --json
$R "$EV" milestone-json "$BL" milestone list -p "$P" --json
$R "$EV" s1-json "$BL" issue view "$S1" --json
ST1=$(jq '.items[0].id' "$EV/status-json.stdout");    ST1N=$(jq -r '.items[0].name' "$EV/status-json.stdout")
ST2=$(jq '.items[1].id' "$EV/status-json.stdout");    ST2N=$(jq -r '.items[1].name' "$EV/status-json.stdout")
MA=$(jq '.items[0].id' "$EV/milestone-json.stdout");  MAN=$(jq -r '.items[0].name' "$EV/milestone-json.stdout")
MB=$(jq '.items[1].id' "$EV/milestone-json.stdout");  MBN=$(jq -r '.items[1].name' "$EV/milestone-json.stdout")
ME=$(jq '.assignee.id' "$EV/s1-json.stdout");        MEN=$(jq -r '.assignee.name' "$EV/s1-json.stdout")
W=blverifysearch
# 結果の課題キーの集合と、期待の集合（どちらも並べ替えて空白区切り）
ks() { jq -r '.items[].issueKey' "$EV/$1.stdout" | sort | tr '\n' ' '; }
want() { printf '%s\n' "$@" | sed '/^$/d' | sort | tr '\n' ' '; }
```

Backlog の課題検索の API（`/issues`、`/issues/count`）には、1分あたりの回数の制限がある（実測で応答ヘッダー `X-RateLimit-Limit: 15`。他の API より少ない）。`issue list` と `issue mine` は1回で2回使う。この節の `issue list`、`issue mine` のケースは、`$R` の代わりに次の `RS`（9秒待ってから `$R`）で実行する。待たずに続けると HTTP 429（`kind` が `api`、`status` 429）になる。429 になったケースは失敗とせず、60秒待ってからそのケースだけ再実行し、record に書く（429 以外の失敗は再実行で消さない）。

```sh
RS() { sleep 9; "$R" "$@"; }
```

作成直後の課題は、キーワード検索にすぐには出ない（実測で1〜2分の遅れ）。`seed.txt` に `created` があれば、次が `3` を出すまで30秒おきに確かめる（最大10回。超えたら BLOCKED として記録する）。

```sh
for i in 1 2 3 4 5 6 7 8 9 10; do n=$("$BL" issue list -p "$P" "$W" --status all --json | jq .total); [ "$n" = 3 ] && break; sleep 30; done; echo "$n"
```

### H. 条件で絞る（`--json`）

各ケースは `RS "$EV" <ケース名> "$BL" issue list -p "$P" "$W" <フラグ> --json` で実行する（`issue mine` のケースは `issue mine`）。期待の集合は `[ "$(ks <ケース名>)" = "$(want <課題>...)" ]` で確かめ、終了コード 0 も確かめる。どのケースも `.total` が `.items|length` と同じ（3件以下で1ページに収まるため）。

| ケース | フラグ | 期待の集合 |
| --- | --- | --- |
| H1 キーワード | `--status all` | S1 S2 S3 |
| H2 キーワードの不一致 | キーワードを `nosuchword-blverify` に替えて `--status all` | なし（`total` 0） |
| H3 状態の名前 | `--status "$ST2N"` | S2 S3 |
| H4 状態の ID | `--status-id "$ST1"` | S1 |
| H5 状態の OR（名前と ID の混在） | `--status "$ST1N" --status-id "$ST2"` | S1 S2 S3 |
| H6 状態の OR（ID 2つ） | `--status-id "$ST1" --status-id "$ST2"` | S1 S2 S3 |
| H7 担当者 self | `--assignee self` | S1 S3 |
| H8 担当者の名前 | `--assignee "$MEN"` | S1 S3 |
| H9 担当者の ID | `--assignee-id "$ME"` | S1 S3 |
| H10 マイルストーンの名前 | `--milestone "$MAN"` | S1 S3 |
| H11 マイルストーンの ID | `--milestone-id "$MB"` | S2 S3 |
| H12 マイルストーンの OR（名前2つ） | `--milestone "$MAN" --milestone "$MBN"` | S1 S2 S3 |
| H13 マイルストーンの OR（名前と ID の混在） | `--milestone "$MAN" --milestone-id "$MB"` | S1 S2 S3 |
| H14 項目間の AND（状態とマイルストーン） | `--status "$ST2N" --milestone "$MAN"` | S3 |
| H15 項目間の AND（状態と担当者） | `--status-id "$ST2" --assignee self` | S3 |
| H16 項目間の AND（該当なし） | `--status "$ST1N" --milestone-id "$MB"` | なし（`total` 0） |
| H17 `issue mine` | `issue mine -p "$P" "$W" --json` | S1 S3 |
| H18 `issue mine` と状態 | `issue mine -p "$P" "$W" --status "$ST2N" --json` | S3 |

### I. ページ、並び、JSON と固定表示の形

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| I1 JSON の形 | H1 の出力 | 1文書で、キーは `items`、`limit`、`offset`、`total` の4つ。`offset` 0、`limit` 20、`total` は数値。標準エラーは空 | `jq -e 'keys==["items","limit","offset","total"] and .offset==0 and .limit==20 and (.total\|type=="number")' H1.stdout` |
| I2 更新日時の降順 | H1 と、キーワードなしの `RS "$EV" all-100 "$BL" issue list -p "$P" --status all --limit 100 --json` | どちらも `updated` が降順。all-100 は `total` がプロジェクトの課題数で、`total`≦100 なら `.items\|length` と同じ（`total` は `/issues/count` の値。件数と一致することで整合を見る） | `jq -e '.items\|map(.updated)==(map(.updated)\|sort\|reverse)'`、`jq -e '.total==(.items\|length)'`（`total`>100 なら件数が100であること） |
| I3 ページ | `--status all --limit 1` に `--offset 0`、`1`、`2`、`3` を付ける（ケース名 `page-0`〜`page-3`） | 0〜2 はそれぞれ1件で、順につなぐと H1 の並びと同じ。3 は `items` が空。4つとも `total` 3、`limit` 1、`offset` は指定の値 | `for i in 0 1 2; do jq -r '.items[].issueKey' page-$i.stdout; done` と `jq -r '.items[].issueKey' H1.stdout` の比較、`jq -c '[.total,.limit,.offset,(.items\|length)]'` |
| I4 固定表示 | `RS "$EV" H1-text "$BL" issue list -p "$P" "$W" --status all` | 終了 0。3行で、各行は `キー<TAB>状態<TAB>担当者<TAB>更新日時<TAB>件名`（名前は name、担当者なしは空）。total は出さない | `diff H1-text.stdout <(jq -r '.items[]\|[.issueKey,.status.name,(.assignee.name//""),.updated,.summary]\|@tsv' H1.stdout)` が差分なし、`awk -F'\t' '{print NF}'` が 5 |
| I5 メールアドレスなし | この run の全 JSON 出力（W#2 の G1、G2 と同じ方法）と `H1-text.stdout` | `userId` を持つ object のキーは3つだけ。本文を除いて `@` がない。固定表示に `@` がない | W#2 の G1、G2 のコマンド、`grep -c @ H1-text.stdout` が 0 |

### J. 作業ディレクトリの設定

```sh
mkdir -p "$T/work/.backlog" "$T/work-bad/.backlog" "$T/work-all/.backlog"
jq -n --arg p "$P" --arg s "$ST2N" '{project:$p, issue:{list:{status:[$s]}}}' > "$T/work/.backlog/settings.json"
jq -n --arg p "$P" '{project:$p, issue:{list:{status:["nosuch-status-blverify"]}}}' > "$T/work-bad/.backlog/settings.json"
jq -n --arg p "$P" --arg s "$ST1N" '{project:$p, issue:{list:{status:["all", $s]}}}' > "$T/work-all/.backlog/settings.json"
```

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| J1 既定値 | `(cd "$T/work" && RS "$EV" wd-default "$BL" issue list "$W" --json)` | 終了 0。`-p` なしで設定の project を使い、状態は `issue.list.status`（状態2）: S2 S3 | `ks wd-default` と `want "$S2" "$S3"` |
| J2 `--status all` で解除 | `(cd "$T/work" && RS "$EV" wd-all "$BL" issue list "$W" --status all --json)` | S1 S2 S3 | 同上 |
| J3 フラグが優先 | `(cd "$T/work" && RS "$EV" wd-flag "$BL" issue list "$W" --status-id "$ST1" --json)` | S1（設定の状態と AND にしない） | 同上 |
| J4 `-p` を付けても状態の既定値は効く | `(cd "$T/work" && RS "$EV" wd-p "$BL" issue list -p "$P" "$W" --json)` | S2 S3 | 同上 |
| J5 `issue mine` | `(cd "$T/work" && RS "$EV" wd-mine "$BL" issue mine "$W" --json)` | S3（状態2 かつ自分） | 同上 |
| J6 設定の誤った状態名 | `(cd "$T/work-bad" && $R "$EV" wd-bad "$BL" issue list "$W" --json)` | 終了 2、`kind` が `input`、message に `issue.list.status` と誤った名前 | `.exit`、`jq -r .error.message` |
| J7 設定なし | `(cd "$T" && RS "$EV" no-project "$BL" issue list "$W" --json)` と、同じ場所で `-p "$P" "$W" --json`（ケース名 `no-settings`） | `no-project` は終了 2、`kind` が `input`。`no-settings` は状態の条件なしで S1 S2 S3 | `.exit`、`jq .error.kind`、`ks no-settings` |
| J8 設定の `all` は状態の名前 | `(cd "$T/work-all" && $R "$EV" wd-all-setting "$BL" issue list "$W" --json)` | 終了 2、`kind` が `input`、message に `issue.list.status` と `"all"`（設定の `all` で状態の条件を解除しない） | `.exit`、`jq -r .error.message` |

### K. `--project all`

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| K1 キーワードあり | `(cd "$T/work" && RS "$EV" all-keyword "$BL" issue list -p all "$W" --json)` | 終了 0。S1 S2 S3（作業ディレクトリの `issue.list.status` を使わない。使えば S2 S3 になる） | `ks all-keyword` |
| K2 self あり | `(cd "$T/work" && RS "$EV" all-mine "$BL" issue mine -p all --json)` と `RS "$EV" all-self "$BL" issue list -p all --assignee self --json` | 終了 0。全 item の `assignee.id` が `$ME`。S1 と S3 を含む。2つの結果の `items` が同じ | `jq -e --argjson me "$ME" '.items\|all(.assignee.id==$me)'`、`jq -r '.items[].issueKey' \| grep -x "$S1"`、`diff <(jq -S .items all-mine.stdout) <(jq -S .items all-self.stdout)` |
| K3 条件なし | `(cd "$T/work" && $R "$EV" all-none "$BL" issue list -p all --json)` | 終了 2、`kind` が `input`（設定の project を補わない） | `.exit`、`jq .error.kind` |
| K4 指定できない条件 | `-p all "$W"` に次をそれぞれ付ける（名前は空白を含むことがあるので1つの引数として渡す）: `--status all`、`--status "$ST1N"`、`--status-id "$ST1"`、`--milestone "$MAN"`、`--milestone-id "$MA"`、`--assignee "$MEN"`、`--assignee-id "$ME"`、`--assignee self --assignee "$MEN"`。`issue mine -p all --status "$ST1N"` も（ケース名 `all-bad-1`〜`all-bad-9`） | すべて終了 2、`kind` が `input`、標準出力は空 | `.exit`、`jq .error.kind`、`.stdout` が0行 |

### L. 誤りと ID だけの指定

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| L1 誤った名前 | `-p "$P" "$W"` に `--status nosuch-blverify`、`--assignee nosuch-blverify`、`--milestone nosuch-blverify` をそれぞれ付けて `--json`（ケース名 `bad-status`、`bad-assignee`、`bad-milestone`）。`bad-status` は `--json` なしでも（`bad-status-text`） | 終了 2。`kind` が `input`、message にフラグ名と値 `nosuch-blverify`。標準出力は空。固定表示は `入力エラー:` で始まる1行 | `.exit`、`jq -r .error.message`、`.stdout` が0行、`.stderr` |
| L2 存在しない ID | `-p "$P" "$W"` に `--status-id 999999999`、`--assignee-id 999999999`、`--milestone-id 999999999` をそれぞれ付けて `--json`（ケース名 `id-only-status` など） | 終了 0、`items` が空、`total` 0（名前の解決をせず、ID をそのまま送った結果） | `jq -c '[.total,(.items\|length)]'` が `[0,0]` |
| L3 空の値 | `issue list -p "$P" "" --json`、`issue list -p "" "$W" --json`、`issue list -p "$P" "$W"` に `--status ""`、`--assignee ""`、`--milestone ""` をそれぞれ付けて `--json`（ケース名 `empty-keyword`、`empty-project`、`empty-status`、`empty-assignee`、`empty-milestone`） | 終了 2、`kind` が `input` | `.exit`、`jq .error.kind` |
| L4 文法エラー | `--limit 0`、`--limit 101`、`issue mine --assignee self`（ケース名 `s-limit-0`、`s-limit-101`、`mine-assignee`） | 終了 2、標準エラーは clap の文面（`error:` で始まる） | `.exit`、`head -1 .stderr` |
| L5 `--status all` と他の状態 | `--status all --status "$ST1N"`、`--status all --status-id "$ST1"` | 終了 2、`kind` が `input` | `.exit`、`jq .error.kind` |
| L6 存在しないプロジェクト | `issue list -p NO-SUCH-PROJECT "$W" --json` | 終了 1、`kind` が `api`、`status` 404 | `jq -e '.error.kind=="api" and .error.status==404'` |

「ID だけのとき名前の解決の一覧（`/projects/:p/statuses`、`users`、`versions`）を取得しない」こと自体は、要求を外から数える手段がないため、この節では観測しない。L2 は「ID を一覧と照合しない（照合すれば存在しない ID は入力エラーになりうる）」ことだけを示す。一覧を取得しないことは、`src/bin/bl-cli.rs` の `run_search` のコード（状態、担当者、マイルストーンの一覧の取得は、解決する名前があるときだけ行う）で確かめる。record にこの区別を書く。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr`、`seed.txt`、`source.txt`、`record.md`。`record.md` に、使った課題キー（S1〜S3）と `seed.txt` の結果、各ケースの期待と観測（終了コード、課題キーの集合、`total`、`kind`）を表で書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- 製品のコマンドは書込みをしない。書込みは `seed-search.sh` だけで、対象は件名が `[bl-verify] blverifysearch S1`〜`S3` の自分が作った課題。
- 期待の集合は、件名に目印語 `blverifysearch` を含む課題が S1〜S3 だけであることに依存する。他に同じ目印語の課題があれば、H の期待を満たさないので、record に書いて原因を調べる（期待を緩めない）。
- `issue list` の `--assignee` 名前の解決は `/projects/:p/users` の `name` の完全一致。同名の利用者が複数いるスペースでは、複数一致の入力エラーになる（その確認は unit test `resolve::tests` が担う）。

# Feature Map

手順と期待結果だけを書く。今回の観測結果と成否は `.pi/verification-evidence/<run>/record.md` に書き、この Map を成功の履歴として使わない。

- 対象: `bl-cli` の一覧（受入の観点 #1）、key の未設定などの設定エラー（観点 #5 の一部）、課題とコメントの閲覧とユーザー情報の絞り込み（観点 #3、#5 の存在しない課題）、課題の検索 `issue list`、`issue mine`（観点 #2）、課題の作成と更新 `issue create`、`issue update`（観点 #4 の課題の部分）、コメントの追加と更新 `issue comment add`、`issue comment update`（観点 #4 のコメントの部分。観点 #6 はユーザー担当として記載）、TUI `bl` の骨格と課題一覧（観点 #7、#8 のプロジェクト選択、#10）、TUI の課題の詳細とブラウザで開く操作（観点 #8 の課題の閲覧）、TUI のコメントと変更履歴（観点 #8 のコメントの閲覧）、TUI の検索（観点 #8 の検索）、TUI の課題の作成と更新、コメントの追加と編集、設定ファイルの編集（観点 #9。Work Item #10、#11、#12 の節。日本語 IME と利用者の nvim 設定はユーザー担当）、TUI の画面の構成（課題一覧と詳細の画面、プロジェクトのポップアップ。Work Item #29 の節）、TUI の課題の詳細のパネルとコメントのパネル（Work Item #30、#31 の節）、TUI のフォームと検索のダイアログの配置と `Tab` の順（Work Item #32 の節）、TUI の詳細の優先度の矢印（Work Item #36 の節）、TUI の課題一覧の列（種別と状態のバッジ、キーの幅、件名の `…`、優先度の矢印。Work Item #37 の節）、TUI のヘッダーとプロジェクトのポップアップの検索（Work Item #44 の節）、TUI のダイアログとフォームのキー（候補の回り込み、列の左右移動、Shift+英字。Work Item #52 の節）、TUI の本文のリンクの一覧から課題をたどり URL を開く操作（Work Item #61 の節）、TUI の本文のチェック項目の表示（Work Item #73 の節）、TUI の `y` / `Y` での課題キー（と件名）のコピー（Work Item #77 の節。実際のクリップボードと貼り付け先はユーザー担当）、`apiKeyEnv` の 1Password の参照（`op://`）からの API key の取得（Work Item #81 の節。偽の `op` まで。実 1Password はユーザー担当）、TUI の詳細の属性の表の親課題・子課題・関連課題（Work Item #84 の節。有料プランのスペースが要る）、TUI の `l` のポップアップのリンク・親子・関連のタブと関連課題をたどる操作（Work Item #85 の節。有料プランのスペースが要る）、TUI の `l` の親子のタブの家系の全体（Work Item #86 の節。有料プランのスペースが要る）、`bl-cli issue create --parent` での子課題の作成（観点 #16。Work Item #87 の節。有料プランのスペースが要る）、TUI の `l` の関連のタブの `a` での関連課題の追加と `d` での解除（観点 #15 の関連課題の部分。Work Item #89 の節。有料プランのスペースが要る）、`bl-cli` の `--attach` での課題とコメントへの添付（観点 #17 の CLI の部分。Work Item #97 の節。有料プランのスペースが要る。Web 画面の目視はユーザー担当）、`bl-cli issue attachment list`・`download` での添付の一覧とダウンロード（観点 #19。Work Item #98 の節。有料プランのスペースが要る）、TUI の作成・更新・コメントの追加のフォームからの添付（観点 #17 の TUI の部分。Work Item #99 の節。有料プランのスペースが要る。Finder からのドロップはユーザー担当）、TUI の `l` の添付のタブの一覧・保存・削除（観点 #18 の一部。Work Item #100 の節。有料プランのスペースが要る）、TUI の `l` の添付のタブの `a` での添付の追加（観点 #18 の一部。Work Item #101 の節。有料プランのスペースが要る）、TUI のコメントの本文の中の画像（観点 #18 の一部。Work Item #102 の節。有料プランのスペースが要る。端末が実際に画像を描くことはユーザー担当）、TUI の名前が分解形の画像（観点 #12・#18 の一部。Work Item #110 の節。有料プランのスペースが要る）、TUI の文の途中と見出しの画像（観点 #12・#18 の一部。Work Item #111 の節。有料プランのスペースが要る。端末が実際に画像を描くことと Web 画面との見比べはユーザー担当）、TUI のリスト・引用・表の中の画像（観点 #12・#18 の一部。Work Item #112 の節。前提と担当は #111 と同じ）、TUI の `l` のポップアップの `y` での画像の記述のコピー（Work Item #117 の節。有料プランのスペースが要る。実際のクリップボードと貼り付け先はユーザー担当）、TUI の移動のキー（`J`/`K`、`g`/`G`、`N`/`P`、`Ctrl+P`。Work Item #119 の節。自分の端末に `Ctrl+P` が届くことはユーザー担当）、課題の作成で種別と優先度を補う自動の既定値（`bl` の作成のフォームと `bl-cli issue create`。Work Item #122 の節）、TUI のフォームのどの項目からでも本文の editor を開く `Opt+E`（Work Item #124 の節。自分の端末の Option が Alt として届くことはユーザー担当）。
- 観点と節の対応: #1 は Work Item #1、#2 は #3、#3 は #2、#4 は #4 と #5、#5 は #1 と #2、#6 は #5 の W（ユーザー）、#7 と #10 は #6、#8 は #6〜#9、#9 は #10〜#12。画面の構成（#7、#8 の操作の入口）は #29。#8 の詳細とコメントのパネルの形は #30、#31、詳細の優先度の矢印は #36、課題一覧の列は #37。ヘッダーとプロジェクトのポップアップの検索は #44。ダイアログとフォームのキー（#8、#9 の操作）は #52。
- 対象外（まだ節がない）: 配布物。Backlog 記法のプロジェクトでの添付。複数のプロジェクトにまたがる検索結果（開発用スペースはプロジェクトが1つ）、他人のコメントの編集の拒否（自動テストだけ）。
- 対象外（実行できない間）: 有料プランのスペースがない間は、親子課題と関連課題の節（Work Item #84〜#89）と添付の節（Work Item #97〜#102、#110〜#112、#117）を実行できない。その間の退行は自動テストとユーザーの目視で見る。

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

## Work Item #4: 課題の作成と更新

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli issue create`、`bl-cli issue update`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 1回の run で課題を2件だけ作る（件名の先頭は `[bl-verify]`）。更新と解除は、その run で作った課題 A に対してだけ行う。他の課題は変更しない。削除はできないので課題は残る。
- 前提: SKILL.md の前提。先頭のプロジェクトに、種別が2つ以上、状態が2つ以上、マイルストーンが2つ以上、ユーザー（自分）が1人以上ある。優先度と完了理由が2つ以上ある。なければ BLOCKED（種別などを作らない）。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。名前は空白を含むことがあるので、1つの引数として渡す。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
$R "$EV" project-json "$BL" project list --json
P=$(jq -r '.items[0].projectKey' "$EV/project-json.stdout")
for c in issue-type status milestone user; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
for c in priority resolution; do $R "$EV" $c-json "$BL" $c list --json; done
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }   # v <一覧> <添字> <id|name>
TY1=$(v issue-type 0 id); TY1N=$(v issue-type 0 name); TY2=$(v issue-type 1 id)
PR1=$(v priority 0 id);   PR1N=$(v priority 0 name);   PR2=$(v priority 1 id); PR2N=$(v priority 1 name)
ST2=$(v status 1 id);     ST2N=$(v status 1 name)
RS1=$(v resolution 1 id); RS1N=$(v resolution 1 name)
MA=$(v milestone 0 id);   MAN=$(v milestone 0 name);   MB=$(v milestone 1 id); MBN=$(v milestone 1 name)
MEN=$(v user 0 name)      # 名前での担当者の指定に使う（自分であることは作成後に createdUser と照合する）
TAG="[bl-verify] wi4 $(date +%Y%m%d-%H%M%S)"
# 課題の取得し直し: view <ケース名> <課題>
view() { $R "$EV" "$1" "$BL" issue view "$2" --json; }
# 比べる項目（更新で変わる updated、updatedUser を除く）
FIELDS='{summary,description,issueType:.issueType.id,priority:.priority.id,status:.status.id,resolution:.resolution.id,assignee:.assignee.id,startDate,dueDate,milestone:[.milestone[].id]|sort}'
```

日付は `startDate`、`dueDate` の応答が `yyyy-MM-ddT00:00:00Z` の形になる。照合は先頭10文字（`.[0:10]`）で行う。

開始日は、プロジェクトの「チャートを使用する」が有効なときだけ Backlog が受け付ける（Backlog ヘルプ「課題の属性」。スタンダードプラン以上）。チャートが無効なプロジェクト（`bl-cli` にプロジェクト詳細のコマンドはないので、M1 の応答の `startDate` が null かで判断する）では、製品は `startDate` を送るが Backlog が無視する。そのときは開始日の照合（M1、N2、N3 の `startDate`）を外して実行し、record に「開始日は未確認（チャート無効のため観測できない）」と書く。成功扱いにしない。期待結果（設定できるプロジェクトでは反映・解除される）は変えない。開始日だけの更新（`--start-date` だけ、`--clear start-date` だけ）は、変更なしとして Backlog が 400（`errors[0].code` 7）を返しうる。そのときは `kind` api、`write` not_performed を観測として record に書く。

### M. 作成

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| M1 名前と self と日付と複数のマイルストーン（名前） | `$R "$EV" create-a "$BL" issue create -p "$P" --title "$TAG A" --issue-type "$TY1N" --priority "$PR1N" --assignee self --start-date 2026-12-10 --due-date 2026-12-20 --milestone "$MAN" --milestone "$MBN" --body "本文 A" --json`。続けて `A=$(jq -r .issueKey "$EV/create-a.stdout")`、`view a-0 "$A"` | 終了 0。標準出力は課題 object 1文書。件名、種別 `$TY1`、優先度 `$PR1`、担当者が自分（`.assignee.id == .createdUser.id`）、開始日・期限日、マイルストーン `$MA`、`$MB`、本文が指定どおり。`issue view --json` も同じ値。ユーザー object は3項目だけ | `jq -e --arg t "$TAG A" --argjson ty $TY1 --argjson pr $PR1 --argjson ms "[$MA,$MB]" '.summary==$t and .issueType.id==$ty and .priority.id==$pr and .assignee.id==.createdUser.id and .startDate[0:10]=="2026-12-10" and .dueDate[0:10]=="2026-12-20" and ([.milestone[].id]\|sort)==($ms\|sort) and .description=="本文 A" and (.assignee\|keys==["id","name","userId"])'` を create-a.stdout と a-0.stdout の両方に |
| M2 作業ディレクトリ設定の既定値、フラグ（ID）の優先、複数のマイルストーン（ID） | `mkdir -p "$T/work/.backlog" && jq -n --arg p "$P" --arg ty "$TY1N" --arg pr "$PR1N" '{project:$p, issue:{create:{issueType:$ty, priority:$pr, assignee:"self"}}}' > "$T/work/.backlog/settings.json"`。`(cd "$T/work" && $R "$EV" create-b "$BL" issue create --title "$TAG B" --priority-id "$PR2" --milestone-id "$MA" --milestone-id "$MB" --json)`。`Bk=$(jq -r .issueKey "$EV/create-b.stdout")`、`view b-0 "$Bk"` | 終了 0。プロジェクトは設定の `project`。種別は設定の `$TY1`、担当者は設定の `self`（自分）、優先度はフラグの `$PR2`（設定の `$PR1N` を使わない）。マイルストーンは `$MA`、`$MB`。本文なしで作成でき、開始日・期限日なし | `jq -e --argjson ty $TY1 --argjson pr $PR2 --argjson ms "[$MA,$MB]" '.issueType.id==$ty and .priority.id==$pr and .assignee.id==.createdUser.id and ([.milestone[].id]\|sort)==($ms\|sort) and .startDate==null'` を create-b と b-0 に。`.issueKey` が `"$P-"` で始まる |
| M3 種別なし（優先度なしは入力エラーにならず「中」で作る。Work Item #122 の節で確かめるので、ここでは実行しない） | 設定のない `$T` で `(cd "$T" && $R "$EV" create-no-type "$BL" issue create -p "$P" --title "$TAG X" --json)` | 終了 2、`kind` が `input`、`write` が `not_performed`、message に種別。標準出力は空。課題は作られない | `jq -e '.error.kind=="input" and .error.write=="not_performed"'`、`.stdout` が0行 |
| M4 名前の誤り（作成） | `$R "$EV" create-bad-type "$BL" issue create -p "$P" --title "$TAG X" --issue-type nosuch-blverify --priority-id "$PR1" --json` | 終了 2、`kind` が `input`、`write` が `not_performed`、message に `--issue-type` と値 | 同上と `jq -r .error.message` |

M3、M4 で課題が作られていないことは、run の終わりに `$TAG` を含む課題が A と B の2件だけであることで確かめる（検索 API の制限があるので1回だけ、作成から2分以上あけて実行する）: `$R "$EV" tag-count "$BL" issue list -p "$P" "wi4 $(echo "$TAG" | awk '{print $3}')" --status all --json` の `.total` が 2。キーワード検索に出るまでの遅れで 2 未満なら、30秒あけて最大3回まで再実行し record に書く。

### N. 更新

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| N1 1項目だけ（状態） | `$R "$EV" update-status "$BL" issue update "$A" --status "$ST2N" --json`、`view a-1 "$A"` | 終了 0。状態が `$ST2`。他の項目は a-0 と同じ | `jq -e --argjson s $ST2 '.status.id==$s'`。`diff <(jq -S "$FIELDS \| del(.status)" a-0.stdout) <(jq -S "$FIELDS \| del(.status)" a-1.stdout)` が差分なし |
| N2 件名・本文・種別・優先度・完了理由・担当者・日付・マイルストーン | 本文は前後に空白と改行を含む: `printf '  \n  本文の先頭と末尾に空白\n\n  ' > "$T/body.txt"`。`$R "$EV" update-many sh -c '"$0" issue update "$1" --title "$2" --body-file - --issue-type-id "$3" --priority "$4" --resolution "$5" --assignee "$6" --start-date 2026-12-11 --due-date 2026-12-21 --milestone "$7" --json < "$8"' "$BL" "$A" "$TAG A2" "$TY2" "$PR2N" "$RS1N" "$MEN" "$MAN" "$T/body.txt"`、`view a-2 "$A"` | 終了 0。各項目が指定どおり。担当者は名前で解決した自分。マイルストーンは `[$MA]` だけ（置換。`$MB` は外れる）。本文は `$T/body.txt` と完全一致。状態（N1 の `$ST2`）は変わらない | `jq -e --arg t "$TAG A2" --argjson ty $TY2 --argjson pr $PR2 --argjson rs $RS1 --argjson st $ST2 --argjson ma $MA '.summary==$t and .issueType.id==$ty and .priority.id==$pr and .resolution.id==$rs and .status.id==$st and .assignee.id==.createdUser.id and .startDate[0:10]=="2026-12-11" and .dueDate[0:10]=="2026-12-21" and [.milestone[].id]==[$ma]'` を update-many と a-2 に。本文は `cmp <(jq -j .description a-2.stdout) "$T/body.txt"`（`$(...)` は末尾の改行を落とすので使わない） |
| N3 `--clear` の6項目 | `$R "$EV" update-clear "$BL" issue update "$A" --clear assignee --clear resolution --clear start-date --clear due-date --clear milestones --clear body --json`、`view a-3 "$A"` | 終了 0。担当者、完了理由、開始日、期限日が null、マイルストーンが `[]`、本文が空（`""` か null）。件名、種別、優先度、状態は a-2 と同じ | `jq -e '.assignee==null and .resolution==null and .startDate==null and .dueDate==null and .milestone==[] and ((.description//"")=="")'` を a-3 に。`diff <(jq -S '{summary,t:.issueType.id,p:.priority.id,s:.status.id}' a-2.stdout) <(同 a-3.stdout)` |
| N4 固定表示 | `$R "$EV" update-text "$BL" issue update "$A" --milestone-id "$MB"`、`view a-4 "$A"` | 終了 0。標準出力は `issue view` と同じ形（先頭行 `キー: $A`、`マイルストーン:` の行が `$MB` の名前） | `head -1`、`grep '^マイルストーン: '`、`jq '[.milestone[].id]' a-4.stdout` が `[$MB]` |

### O. 入力エラー（送信しない）

準備: `U0=$(jq -r .updated "$EV/a-4.stdout")`、`: > "$T/empty.txt"`。各ケースは `$R "$EV" <ケース名> "$BL" issue update "$A" <フラグ> --json`（作成のケースは `issue create -p "$P" --title "$TAG X" --issue-type-id "$TY1" --priority-id "$PR1" <フラグ> --json`）。

| ケース | フラグ |
| --- | --- |
| O1 空文字のフラグ | `--title ""`（`e-title`）、`--status ""`（`e-status`）、`--assignee ""`（`e-assignee`）、`--start-date ""`（`e-start`）、`--due-date ""`（`e-due`）、`--milestone ""`（`e-milestone`）、`--resolution ""`（`e-resolution`）、`--issue-type ""`（`e-type`）、`--priority ""`（`e-priority`）。課題が空 `issue update "" --title x --json`（`e-issue`）、`--profile "" issue update "$A" --title x --json`（`e-profile`）、作成で `-p ""`（`e-create-project`）、`--title ""`（`e-create-title`） |
| O2 空の本文 | `--body ""`（`e-body`）、`--body-file "$T/empty.txt"`（`e-body-file`）、`--body-file -` に空の標準入力（`$R "$EV" e-body-stdin sh -c '"$0" issue update "$1" --body-file - --json < /dev/null' "$BL" "$A"`）、作成で `--body ""`（`e-create-body`） |
| O3 値と `--clear` の併用 | `--assignee self --clear assignee`（`c-assignee`）、`--body x --clear body`（`c-body`）、`--milestone-id "$MA" --clear milestones`（`c-milestones`）、`--resolution-id "$RS1" --clear resolution`（`c-resolution`）、`--start-date 2026-12-12 --clear start-date`（`c-start`）、`--due-date 2026-12-22 --clear due-date`（`c-due`） |
| O4 名前と ID の併用（書込みでは、マイルストーンの反復でも名前と ID を混在できない） | `--status "$ST2N" --status-id "$ST2"`（`n-status`）、`--priority "$PR1N" --priority-id "$PR1"`（`n-priority`）、`--milestone "$MAN" --milestone-id "$MB"`（`n-milestone`）、`--assignee self --assignee-id 1`（`n-assignee`） |
| O5 指定なし | フラグなし（`no-change`） |
| O6 本文の2つの指定 | `--body x --body-file "$T/body.txt"`（`two-bodies`） |
| O7 固定表示 | `--body ""` を `--json` なしで（`e-body-text`） |

- 期待結果: すべて終了 2。`--json` のケースは標準エラーに1文書で `kind` が `input`、`write` が `not_performed`。標準出力は空。O7 は標準エラーに `入力エラー:` で始まり `書込み: 未実施` を含む1行。
- 観測方法: `for c in <ケース名>...; do [ "$(cat "$EV/$c.exit")" = 2 ] && jq -e '.error.kind=="input" and .error.write=="not_performed"' "$EV/$c.stderr" >/dev/null && [ ! -s "$EV/$c.stdout" ] || echo "NG $c"; done` が何も出さない（O7 は除く）。最後に `view a-5 "$A"` して `jq -r .updated a-5.stdout` が `$U0` と同じ（update のケースが送信していない）。作成のケースは M の `tag-count` で確かめる。

### P. Backlog の拒否と、書込みの結果の文

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| P1 存在しない課題 | `$R "$EV" update-404 "$BL" issue update "${P}-999999" --title x --json` | 終了 1。`kind` が `api`、`status` 404、`errors` が配列、`write` が `not_performed`。標準出力は空 | `jq -e '.error.kind=="api" and .error.status==404 and (.error.errors\|type=="array") and .error.write=="not_performed"'` |
| P2 固定表示 | `$R "$EV" update-404-text "$BL" issue update "${P}-999999" --title x` | 終了 1。標準エラーに `API エラー:` で始まり `書込み: 未実施` を含む1行 | `.exit`、`grep -c '書込み: 未実施'` |
| P3 読取りコマンドには `write` を付けない | `$R "$EV" view-404 "$BL" issue view "${P}-999999" --json` | 終了 1、`.error` に `write` がない | `jq -e '.error\|has("write")\|not'` |

`write` の `unknown`（送信後の切断、時間切れ、5xx、3xx）と `performed`（201・200 の後に本文を読めない）は、実 Backlog では起こさない（意図的な障害は禁止）。`cargo test --locked api::tests` の localhost の server によるテスト（各ケースで要求が1回だけ届くことも数える）と、`src/bin/bl-cli.rs` の `report`（`unknown`、`performed` の文は Backlog での確認を促し、再実行を勧めない）のコードで確かめる。record にこの区別を書く。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `source.txt`、`record.md`。`record.md` に、作った課題キー（A、B）と件数、各ケースの期待と観測（終了コード、照合した項目、`kind`、`write`、`updated` の比較）を表で書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- 作る課題は A と B の2件だけ。失敗したケースを直して再実行するときも、新しい課題を作らず A に対して行う（M1、M2 の再実行が要るときは新しい run にする）。
- 担当者の変更は、プロジェクトのユーザーが自分だけのスペースでは「名前で指定した自分」への変更で確かめる（他人を担当者にしない）。
- 本文の比較は、改行と空白を含めて完全一致で行う（`jq -j` は末尾に改行を足さない）。

## Work Item #5: コメントの追加と更新

- 担当: 観点 #6 以外の全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。観点 #6（Pi に「課題を読んで、コメントして、処理中にして」と頼んで通る）はユーザーが行い、Agent の確認で代えない。ユーザーは最終受入も行う。
- 入口: `bl-cli issue comment add`、`bl-cli issue comment update`（`target/debug/bl-cli`）。観測に `issue create`、`issue view`、`issue comment list`、`issue comment view` を使う。実 Backlog の `default` profile。
- 書込み: 1回の run で課題を1件だけ作る（件名の先頭は `[bl-verify]`）。コメントの追加と更新、状態などの変更は、その run で作った課題 `$I` と、そこに自分が追加したコメントに対してだけ行う。他の課題とコメントは変更しない。削除はできないので課題とコメントは残る。
- 前提: SKILL.md の前提。先頭のプロジェクトに状態が2つ以上、種別と優先度が1つ以上ある。完了理由に ID 0 と、ID 0 以外が1つ以上ある。なければ BLOCKED（状態や完了理由を作らない）。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。名前は空白を含むことがあるので、1つの引数として渡す。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
$R "$EV" project-json "$BL" project list --json
P=$(jq -r '.items[0].projectKey' "$EV/project-json.stdout")
for c in issue-type status; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
for c in priority resolution; do $R "$EV" $c-json "$BL" $c list --json; done
jq -e '.items|any(.id==0) and any(.id!=0)' "$EV/resolution-json.stdout"   # 偽なら BLOCKED
TY=$(jq '.items[0].id' "$EV/issue-type-json.stdout"); PR=$(jq '.items[0].id' "$EV/priority-json.stdout")
RS=$(jq '[.items[]|select(.id!=0)][0].id' "$EV/resolution-json.stdout"); RSN=$(jq -r '[.items[]|select(.id!=0)][0].name' "$EV/resolution-json.stdout")
TAG="[bl-verify] wi5 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create "$BL" issue create -p "$P" --title "$TAG" --issue-type-id "$TY" --priority-id "$PR" --json
I=$(jq -r .issueKey "$EV/create.stdout")
# 状態1 = 作成直後の状態、状態2 = 状態一覧のうち状態1 以外の最初のもの
ST1=$(jq .status.id "$EV/create.stdout"); ST1N=$(jq -r .status.name "$EV/create.stdout")
ST2=$(jq --argjson s "$ST1" '[.items[]|select(.id!=$s)][0].id' "$EV/status-json.stdout"); ST2N=$(jq -r --argjson s "$ST1" '[.items[]|select(.id!=$s)][0].name' "$EV/status-json.stdout")
# 課題の取得し直し: view <ケース名>
view() { $R "$EV" "$1" "$BL" issue view "$I" --json; }
# コメント一覧（昇順、全件）を取り、件数を出す: n=$(cl <ケース名>)
cl() { $R "$EV" "$1" "$BL" issue comment list "$I" --order asc --limit 100 --json >/dev/null; jq '.items|length' "$EV/$1.stdout"; }
# 一覧の最新1件の本文と、変更履歴の項目名（並べ替え）
last() { jq -c '.items[-1]|{content, fields: ([.changeLog[].field]|sort)}' "$EV/$1.stdout"; }
n0=$(cl l0)   # 作成直後は 0
```

変更履歴の項目名は API の値（状態 `status`、担当者 `assigner`、完了理由 `resolution`）。

### Q. 追加

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Q1 本文だけ（`POST comments`） | `printf '  \n  wi5 本文だけ\n\n  ' > "$T/c1.txt"`。`$R "$EV" add-body "$BL" issue comment add "$I" --body-file "$T/c1.txt" --json`。`C1=$(jq .id "$EV/add-body.stdout")`、`n1=$(cl l1)` | 終了 0。標準出力はコメント object 1文書（`issueKey` を持たず `content` を持つ）で、`.content` が `$T/c1.txt` と完全一致（前後の空白と改行を含む）、`changeLog` が空。一覧の件数が `n0+1` で、`$C1` のコメントがあり `changeLog` が空 | `jq -e '(has("issueKey")\|not) and has("content") and .changeLog==[]' add-body.stdout`、`cmp <(jq -j .content add-body.stdout) "$T/c1.txt"`、`[ $n1 = $((n0+1)) ]`、`jq -e --argjson c $C1 '.items\|map(select(.id==$c))\|length==1 and .[0].changeLog==[]' l1.stdout` |
| Q2 本文と状態（名前）、担当者 self、完了理由（名前）（`PATCH issue` の1回） | `$R "$EV" add-change "$BL" issue comment add "$I" --body "wi5 変更つき" --status "$ST2N" --assignee self --resolution "$RSN" --json`、`view i2`、`n2=$(cl l2)` | 終了 0。標準出力は課題 object 1文書で、`.issueKey` が `$I`、状態 `$ST2`、担当者が自分（`.assignee.id == .createdUser.id`）、完了理由 `$RS`。`issue view` も同じ値。一覧の件数が `n1+1`（追加されたのは1件だけ）で、最新1件に本文 `wi5 変更つき` と、`assigner`、`resolution`、`status` の3つの変更履歴が同じ1件にある | `jq -e --arg i "$I" --argjson s $ST2 --argjson r $RS '.issueKey==$i and .status.id==$s and .assignee.id==.createdUser.id and .resolution.id==$r'` を add-change と i2 に。`[ $n2 = $((n1+1)) ]`、`last l2` が `{"content":"wi5 変更つき","fields":["assigner","resolution","status"]}` |
| Q3 `--clear assignee --clear resolution`（本文あり） | `$R "$EV" add-clear "$BL" issue comment add "$I" --body "wi5 解除" --clear assignee --clear resolution --json`、`view i3`、`n3=$(cl l3)` | 終了 0。課題 object で担当者と完了理由が null（状態は `$ST2` のまま）。`issue view` も同じ。件数が `n2+1`、最新1件に本文 `wi5 解除` と `assigner`、`resolution` の2つの変更履歴 | `jq -e --argjson s $ST2 '.assignee==null and .resolution==null and .status.id==$s'` を add-clear と i3 に。`[ $n3 = $((n2+1)) ]`、`last l3` が `{"content":"wi5 解除","fields":["assigner","resolution"]}` |
| Q4 完了理由の ID 0 と解除の区別 | `$R "$EV" add-res0 "$BL" issue comment add "$I" --body "wi5 完了理由 0" --resolution-id 0 --json`、`view i4`。続けて `$R "$EV" add-res-clear "$BL" issue comment add "$I" --body "wi5 完了理由の解除" --clear resolution --json`、`view i5`、`n5=$(cl l5)` | どちらも終了 0。i4 は `.resolution.id == 0`（null ではない）。i5 は `.resolution == null`。件数が `n3+2`、最後の2件はそれぞれ `resolution` の変更履歴1つと本文 | `jq -e '.resolution!=null and .resolution.id==0' i4.stdout`、`jq -e '.resolution==null' i5.stdout`、`[ $n5 = $((n3+2)) ]`、`jq -c '.items[-2:]\|map({content,f:[.changeLog[].field]})' l5.stdout` が `[{"content":"wi5 完了理由 0","f":["resolution"]},{"content":"wi5 完了理由の解除","f":["resolution"]}]` |
| Q5 本文なし、変更だけ | `$R "$EV" add-status-only "$BL" issue comment add "$I" --status-id "$ST1" --json`、`n6=$(cl l6)` | 終了 0。課題 object で状態 `$ST1`。件数が `n5+1`、最新1件は本文が空（null か `""`）で `status` の変更履歴1つ | `jq -e --argjson s $ST1 '.status.id==$s' add-status-only.stdout`、`[ $n6 = $((n5+1)) ]`、`jq -e '.items[-1]\|((.content//"")=="") and ([.changeLog[].field]==["status"])' l6.stdout` |
| Q6 固定表示 | 本文だけ: `$R "$EV" add-body-text "$BL" issue comment add "$I" --body "wi5 固定表示"`。変更つき: `$R "$EV" add-change-text "$BL" issue comment add "$I" --status-id "$ST2"`。`n7=$(cl l7)` | どちらも終了 0。本文だけは先頭行が `--- コメント <ID> / <名前> / <日時>` で、最後の行が `wi5 固定表示`。変更つきは `issue view` と同じ形で、先頭行が `キー: $I`、`状態: $ST2N` の行がある。件数が `n6+2` | `head -1 add-body-text.stdout \| grep '^--- コメント [0-9]* / '`、`tail -1`、`head -1 add-change-text.stdout` が `キー: $I`、`grep -Fx "状態: $ST2N" add-change-text.stdout`、`[ $n7 = $((n6+2)) ]` |

### S. 自分のコメントの更新

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| S1 `--body` | `$R "$EV" update-c1 "$BL" issue comment update "$I" "$C1" --body "$(printf '  wi5 更新した本文\n末尾  ')" --json`。`$R "$EV" view-c1 "$BL" issue comment view "$I" "$C1" --json` | 終了 0。標準出力はコメント object 1文書で `.id` が `$C1`、`.content` が `printf '  wi5 更新した本文\n末尾  '` と完全一致。`comment view` でも同じ | `jq -e --argjson c $C1 '.id==$c and (has("issueKey")\|not)'`、`cmp <(jq -j .content update-c1.stdout) <(printf '  wi5 更新した本文\n末尾  ')` を update-c1 と view-c1 に |
| S2 `--body-file -`（標準入力） | `printf '\nwi5 標準入力の本文\n\n' > "$T/c2.txt"`。`$R "$EV" update-c1-stdin sh -c '"$0" issue comment update "$1" "$2" --body-file - --json < "$3"' "$BL" "$I" "$C1" "$T/c2.txt"`。`$R "$EV" view-c1-2 "$BL" issue comment view "$I" "$C1" --json`、`$R "$EV" view-c1-text "$BL" issue comment view "$I" "$C1"`、`n8=$(cl l8)` | 終了 0。`.content` が `$T/c2.txt` と完全一致。`comment view` も同じ。件数は `n7` のまま（更新で増えない） | `cmp <(jq -j .content update-c1-stdin.stdout) "$T/c2.txt"`、同じく view-c1-2。`[ $n8 = $n7 ]`。view-c1-text の先頭行が `--- コメント $C1 / ` で始まる |
| S3 固定表示 | `$R "$EV" update-c1-text "$BL" issue comment update "$I" "$C1" --body "wi5 固定表示の更新"` | 終了 0。先頭行が `--- コメント $C1 / ` で始まり、最後の行が `wi5 固定表示の更新` | `head -1`、`tail -1` |

### U. 入力エラー（送信しない）

準備: `view u0`、`U0=$(jq -r .updated "$EV/u0.stdout")`、`$R "$EV" c1-before "$BL" issue comment view "$I" "$C1" --json`、`nu=$(cl lu0)`、`: > "$T/empty.txt"`。add のケースは `$R "$EV" <ケース名> "$BL" issue comment add "$I" <フラグ> --json`、update のケースは `$R "$EV" <ケース名> "$BL" issue comment update "$I" "$C1" <フラグ> --json`。

| ケース | コマンド | フラグ |
| --- | --- | --- |
| U1 本文も変更もない | add | フラグなし（`a-none`） |
| U2 空の本文 | add | `--body ""`（`a-e-body`）、`--body-file "$T/empty.txt"`（`a-e-body-file`）、空の標準入力（`$R "$EV" a-e-body-stdin sh -c '"$0" issue comment add "$1" --body-file - --json < /dev/null' "$BL" "$I"`）、変更があっても空の本文は誤り `--body "" --status-id "$ST1"`（`a-e-body-change`） |
| U3 空文字のフラグ | add | `--status ""`（`a-e-status`）、`--assignee ""`（`a-e-assignee`）、`--resolution ""`（`a-e-resolution`）、`--body-file ""`（`a-e-body-path`）。課題が空 `issue comment add "" --body x --json`（`a-e-issue`） |
| U4 名前と ID の併用 | add | `--status "$ST1N" --status-id "$ST1"`（`a-n-status`）、`--assignee self --assignee-id 1`（`a-n-assignee`）、`--resolution "$RSN" --resolution-id 0`（`a-n-resolution`） |
| U5 値と `--clear` の併用 | add | `--assignee self --clear assignee`（`a-c-assignee`）、`--resolution-id 0 --clear resolution`（`a-c-resolution`） |
| U6 本文の2つの指定 | add | `--body x --body-file "$T/c1.txt"`（`a-two-bodies`） |
| U7 update の本文なし・空の本文 | update | フラグなし（`u-none`）、`--body ""`（`u-e-body`）、`--body-file "$T/empty.txt"`（`u-e-body-file`）、空の標準入力（`$R "$EV" u-e-body-stdin sh -c '"$0" issue comment update "$1" "$2" --body-file - --json < /dev/null' "$BL" "$I" "$C1"`）、`--body x --body-file "$T/c1.txt"`（`u-two-bodies`）。課題が空 `issue comment update "" "$C1" --body x --json`（`u-e-issue`） |
| U8 文法エラー（clap） | add / update | `--clear body`（`g-clear-body`）、`--clear milestones`（`g-clear-milestones`）、update のコメント ID なし `issue comment update "$I" --body x --json`（`g-update-no-id`） |
| U9 固定表示 | add / update | add のフラグなし（`a-none-text`）、update の `--body ""`（`u-e-body-text`）。どちらも `--json` なし |

- 期待結果: すべて終了 2 で、標準出力は空。U1〜U7 は標準エラーに1文書で `kind` が `input`、`write` が `not_performed`。U8 は標準エラーが clap の文面（`error:` で始まる）。U9 は標準エラーに `入力エラー:` で始まり `書込み: 未実施` を含む1行。
- 観測方法: U1〜U7 は `for c in <ケース名>...; do [ "$(cat "$EV/$c.exit")" = 2 ] && jq -e '.error.kind=="input" and .error.write=="not_performed"' "$EV/$c.stderr" >/dev/null && [ ! -s "$EV/$c.stdout" ] || echo "NG $c"; done` が何も出さない。U8 は `.exit` が 2、`head -1 .stderr` が `error:` で始まる。U9 は `.exit`、`wc -l < .stderr` が 1、`grep -c '^入力エラー: .*書込み: 未実施'` が 1。
- 送信していないこと: 最後に `view u1` して `jq -r .updated u1.stdout` が `$U0` と同じ。`[ "$(cl lu1)" = "$nu" ]`（コメント件数が変わらない）。`$R "$EV" c1-after "$BL" issue comment view "$I" "$C1" --json` の `.content` が c1-before と同じ。

### V. Backlog の拒否と出力の形

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| V1 存在しない課題 | `$R "$EV" add-404 "$BL" issue comment add "${P}-999999" --body x --json`（POST）、`$R "$EV" add-404-change "$BL" issue comment add "${P}-999999" --status-id "$ST1" --json`（PATCH）、`$R "$EV" update-404 "$BL" issue comment update "${P}-999999" 1 --body x --json` | すべて終了 1。標準エラーに1文書で `kind` が `api`、`status` 404、`errors` が配列、`write` が `not_performed`。標準出力は空 | `jq -e '.error.kind=="api" and .error.status==404 and (.error.errors\|type=="array") and .error.write=="not_performed"'`、`.stdout` が0行 |
| V2 固定表示の失敗 | `$R "$EV" add-404-text "$BL" issue comment add "${P}-999999" --body x` | 終了 1。標準エラーに `API エラー:` で始まり `書込み: 未実施` を含む1行 | `.exit`、`grep -c '^API エラー: .*書込み: 未実施'` |
| V3 ユーザー情報の絞り込み | この run の全 JSON 出力（W#2 の G1 と同じ方法） | `userId` を持つ object のキーは `id`、`name`、`userId` の3つだけ。Q と S の成功ケースの JSON（コメント object と課題 object）が含まれる | W#2 の G1 のコマンドが何も出さない |

`write` の `unknown`（送信後の切断、時間切れ、5xx、3xx）と `performed`（201・200 の後に本文を読めない）は、実 Backlog では起こさない（意図的な障害は禁止）。コメントの書込みは課題の書込みと同じ `Client::post_form`（201）と `Client::patch_form`（200）を使うので、`cargo test --locked api::tests` の localhost の server によるテスト（要求が1回だけ届くことも数える）と、`src/bin/bl-cli.rs` の `main`（`is_write` に `comment add`、`comment update` を含む）と `report`（`unknown`、`performed` の文は Backlog での確認を促し、再実行を勧めない）のコードで確かめる。record にこの区別を書く。

### W. 観点 #6（ユーザー）

- 担当: ユーザー。Agent はこのケースを実行せず、Agent の確認で代えない。
- 操作: Pi をこの repository（`bl-cli` を PATH に入れた状態）で起動し、自分が作った `[bl-verify]` の課題について「課題を読んで、コメントして、処理中にして」と頼む。
- 期待結果: Pi が `bl-cli issue view` などで課題を読み、`bl-cli issue comment add <課題> --body ... --status 処理中`（または `--status-id`）の1回で、コメントと状態の変更を行う。`issue comment list` の最新1件に本文と `status` の変更履歴が同じ1件にある。
- 観測方法: ユーザーが Pi の実行したコマンドと、`bl-cli issue comment list <課題> --limit 1 --json` を見る。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `source.txt`、`record.md`。`record.md` に、作った課題キー（`$I`）と、追加・更新したコメントの ID、各ケースの期待と観測（終了コード、照合した項目、件数の推移 `n0`〜`n8`、`kind`、`write`、`updated` の比較）を表で書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- 作る課題は `$I` の1件だけ。失敗したケースを直して再実行するときも、新しい課題を作らず `$I` に対して行う（件数の期待は、再実行で増えた分を record に書いて補正する。期待を緩めない）。作成から最初からやり直すときは新しい run にする。
- 更新するコメントは、この run で自分が追加した `$C1` だけ。他人のコメントの更新が拒否されることは確かめない（対象外）。
- 本文の比較は、改行と空白を含めて完全一致で行う（`jq -j` は末尾に改行を足さない。`$(...)` は末尾の改行を落とすので、比較の側には使わない）。
- 変更つきの追加が1回の要求であることは、コメント一覧で本文と変更履歴が同じ1件にあり、件数が1だけ増えることで確かめる。
- 担当者の変更は `self` だけで行う（他人を担当者にしない）。
- Backlog のレート制限で HTTP 429（`kind` api、`status` 429、`write` not_performed）になったケースは失敗とせず、60秒待ってからそのケースだけ再実行し、record に書く（429 以外の失敗は再実行で消さない）。429 は Backlog が拒否したので、課題とコメントは変わっていない。

## Work Item #6: TUI の骨格と課題一覧

- 担当: T1〜T12 は Agent（Worker が実行し、Root が自分で再実行して照合する）。T13 はユーザー。
- 入口: `bl`（`target/debug/bl`）を、herdr の pane の中のシェルで起動する。実 Backlog の `default` profile。製品は GET だけ。
- 書込み: なし（`bl` は GET だけ）。1ページは 100 件（Work Item #43 以降）なので、2ページ目の確認には 101 件が要る。検証のために課題を大量に作らない。総数が 100 件以下なら、2ページ目を使うケース（T3、T5）は「未確認（ページが1つ）」と record に書く。
- 前提: SKILL.md の前提に加えて、Pi が Herdr の desktop app（herdr-app）の pane の中で動いている（`HC_TERMINAL_ID` が空でない）。`herdr-app` と `hc` がある。なければ BLOCKED（tmux で代用しない）。先頭のプロジェクトに状態が2つ以上ある。操作の前に `herdr-app --skill` と `hc --skill` を読む。
- 読替え: Issue/Plan の `HERDR_ENV=1` と `herdr pane` は旧 herdr のもの。herdr-app ではそれぞれ `HC_TERMINAL_ID` と `herdr-app do pane.*` / `hc send|keys|read` に読み替える。
- 課題の検索 API（`/issues`、`/issues/count`）は1分15回程度の制限がある。`bl` は課題一覧の取得1回で最大2回使う（件数を取るとき）。ページ移動と再取得のケースは5秒以上あけて行う。HTTP 429（画面の下の行に `API エラー: ...（HTTP 429）`）になったケースは失敗とせず、60秒待ってそのケースだけやり直し、record に書く。

### 準備

```sh
S=$PWD/.pi/skills/verify-project/scripts/screen.sh     # 画面を $EV/<ケース名>.screen に保存して表示
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
BLT=$PWD/target/debug/bl
"$BL" --version && "$BLT" --version
P=$("$BL" project list --json | jq -r '.items[0].projectKey')
"$BL" issue list -p "$P" --status all --limit 1 --json | jq .total | tee "$EV/total.txt"   # 101 以上なら2ページ目がある
ST2N=$("$BL" status list -p "$P" --json | jq -r '.items[1].name')
mkdir -p "$T/work/.backlog" "$T/work-bad/.backlog"
jq -n --arg p "$P" --arg s "$ST2N" '{project:$p, issue:{list:{status:[$s]}}}' > "$T/work/.backlog/settings.json"
jq -n --arg p "$P" '{project:$p, issue:{list:{status:["all"]}}}' > "$T/work-bad/.backlog/settings.json"
```

pane を作る（自分の pane の右に分割。ID は記録して後始末に使う）。SKILL.md 手順2で `XDG_CONFIG_HOME` を隔離設定へ export した後は、`herdr-app` がその配下に自分の socket を探して失敗するので、`herdr-app` は必ず `HA`（`XDG_CONFIG_HOME` を外して呼ぶ）経由で呼ぶ（`hc` は影響を受けない）:

```sh
HA() { env -u XDG_CONFIG_HOME herdr-app "$@"; }
ME=$(HA ls | jq -r '.. | objects | select(.terminal?==env.HC_TERMINAL_ID) | .pane')
OUT=$(HA do pane.split --direction right --pane "$ME" --argv '["/bin/zsh","-f"]')
PANE=$(printf '%s' "$OUT" | jq -r .pane); TT=$(printf '%s' "$OUT" | jq -r .terminal)
case "$TT" in ''|null) echo "pane.split に失敗: $OUT" >&2; false ;; esac   # terminal が空か null なら止まる
sleep 1   # pane のシェルが起動する前の送信は落ちうる
echo "pane=$PANE terminal=$TT" > "$EV/pane.txt"
```

分割した pane のシェルには Pi の環境変数が引き継がれない。API key は値を表示・保存・コマンド行に出さずに FIFO で渡す（`zsh -f` なので履歴にも残らない）。FIFO への書込みは pane 側が `read` を始めていないと無期限に待つので、5秒で時間切れにする。終了コードが非0なら `hc read "$TT" --lines 0` で pane 側の画面を確かめ、FIFO を作り直してやり直す:

```sh
D=$(mktemp -d -t bl-key); chmod 700 "$D"; mkfifo -m 600 "$D/k"
hc send "$TT" "IFS= read -r $K < $D/k; export $K"
sleep 1; timeout 5 sh -c 'printenv "$1" > "$2/k"' _ "$K" "$D"; echo "fifo exit=$?"; rm -rf "$D"   # fifo exit=0 であること
hc send "$TT" "export XDG_CONFIG_HOME=$T/xdg XDG_STATE_HOME=$T/state; cd $T; PS1='%% '; stty size; [ -n \"\$$K\" ] && echo KEY_SET"
hc read "$TT" --lines 0      # KEY_SET と、stty size（行 桁）が出ていること
```

`XDG_STATE_HOME=$T/state` で、`bl` の状態ファイル（最後にポップアップで選んだプロジェクト。Work Item #45 以降）を利用者の `~/.local/state/backlog/` に書かない。ポップアップで選んだ後は、作業ディレクトリの設定のない場所で起動し直すとそのプロジェクトの課題一覧から始まる。ポップアップから始めたいケースの前では `rm -f "$T/state/backlog/state.json"` とする。

`$T` には作業ディレクトリの設定がない（T1〜T9 は設定なしで行う）。操作は `hc send "$TT" '<シェルの1行>'`（貼付けと Enter）、`hc keys "$TT" <キー名>...`（`enter`、`down`、`esc`、`tab`、`ctrl+c`、`q`、`n`、`p`、`ctrl+p`、`r`）、画面は `"$S" "$EV" <ケース名> "$TT"`。キーを送ったら、取得を待つときは2〜4秒あけてから画面を読む。

### T. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| T1 起動 | `hc send "$TT" "clear; $BLT"`、3秒後に `"$S" "$EV" t1-start "$TT"` | 1行目の左に `プロジェクト未選択`、右端にスペース名（` bl ` と `（JST）` はない。Work Item #44 以降）。本文の領域の中央に「プロジェクト」のポップアップが開いていて、一番上に `検索: `（空）、その下に `<プロジェクト名> ($P)` の行、先頭に `> `。その下の「課題」の枠に「プロジェクトを選んでください」。最下行にポップアップのキーの案内（`Enter開く`） | 画面のテキスト（`grep -F "$P"`）。スペース名は `"$BL"` にないので、画面に出ていることだけを見る |
| T2 プロジェクトの選択 | `hc keys "$TT" enter`、3秒後に `t2-issues` | ポップアップが閉じ、ヘッダーの左に `<名前> ($P)`（Work Item #44 以降）。課題一覧が本文の領域を全部使い、タイトルが `課題 $P  ページ 1/N（M件）`（M は `"$BL" issue list -p "$P" --status all --json` の `total`、N は M/100 の切上げ）。見出し `種別 キー 件名 担当者 状態 優先度 更新日`（Work Item #37 以降。行の列の形は Work Item #37 の節。それ以前は `キー 状態 担当者 更新日時 件名`）と、本文の高さぶんの行（pane の行数 − 5。`stty size` の行が 25 なら 20 行。M がそれより少なければ M 件。見えない行はスクロールで出る。Work Item #43 以降）。並びは `"$BL" issue list -p "$P" --status all --limit 100 --json` の `.items[].issueKey` の先頭からと同じ（更新日時の降順）。更新日の列は JST の日付 `YYYY-MM-DD`（Work Item #37 以降。時刻は出ない）。先頭行に `> ` | 画面の行のキーと `jq -r '.items[].issueKey'` の比較、タイトルの件数 |
| T3 ページの前後 | 総数（total.txt）が 101 件以上のときだけ。100 件以下なら「未確認（ページが1つ）」と record に書く。`hc keys "$TT" down down down`（4行目を選ぶ。`t3a-selected`）。5秒後に `hc keys "$TT" n`、3秒後に `t3b-next`。`hc keys "$TT" p`、すぐに `t3c-prev`。`hc keys "$TT" n`、すぐに `t3d-next-again` | t3b: タイトルが `ページ 2/N`、行は `--offset 100` の結果（`"$BL" issue list -p "$P" --status all --offset 100 --limit 100 --json` の先頭から）。t3c: `ページ 1/N`、選択（`> `）が t3a と同じ4行目の課題。待たずに表示される。t3d: 2ページ目がすぐ表示される | 画面の `> ` の行のキー、タイトル。取得し直さないこと（要求の数）は画面では観測しにくいので、自動テスト `tui::state::tests::returning_to_visited_page_keeps_selection_without_fetching` が保証する。ここでは「`取得中` を経ずに即座に切り替わり、選択位置が残る」ことを見る |
| T4 再取得 | 5秒あけて `hc keys "$TT" r`、すぐに `t4a-refreshing`、3秒後に `t4b-refreshed`。続けて `hc keys "$TT" ctrl+p`（ポップアップを開くたびにプロジェクトの一覧を取り直す。Work Item #44 以降、ポップアップの `r` は入力になる）、すぐに `t4c-projects-refreshing`、3秒後に `t4d-projects-refreshed`、`hc keys "$TT" esc`（閉じる） | t4a: 課題のパネルのタイトルに `取得中`、表示中の行は残る。t4b: `取得中` が消え、同じページの行。最下行はキーの案内（エラーなし）。t4c/t4d: ポップアップのタイトルに一瞬 `（取得中）`（速いと見えない）、その後ヘッダーのスペース名とプロジェクト一覧が出たまま | 画面のタイトル、最下行。再取得の失敗で元の表示を保つことは、実 Backlog で障害を起こせないので自動テスト `tui::state::tests::failed_refresh_keeps_shown_page_and_successful_refresh_discards_kept_pages` が保証する |
| T5 再取得で保持を捨てる | 総数が 101 件以上のときだけ（100 件以下なら「未確認（ページが1つ）」）。2ページ目を表示した状態で（`n`、5秒あける）`hc keys "$TT" r`、3秒後に `t5a-refreshed-page2`。`hc keys "$TT" p`、すぐに `t5b-prev-refetching`、3秒後に `t5c-after-refresh` | 2ページ目で再取得した後でも、前のページへ移動すると1ページ目が出る（取り直した内容）。保持を捨てたため取得し直すが、取得が速いと `取得中` は画面に見えず、保持からの表示と区別できない | 画面のタイトルと行。保持を捨てること自体は上の自動テストが保証する。`取得中` が見えなかったときは record に「画面では区別できず」と書く |
| T6 通信中のキー操作 | 5秒あけて、`hc keys "$TT" r p down down n p up down`（取得中に続けて送る）。すぐに `t6a-keys-during-fetch`、3秒後に `t6b-after-fetch` | 罫線、タイトル、行、最下行が崩れない（表示の行が欠けたり重なったりしない）。取得中のページ移動は無視される。最終的にどちらかのページの一覧と案内の行が出ている | 画面の行数が `stty size` の行と同じ、1行目の左が `<名前> ($P)`、最下行がキーの案内 |
| T7 小さい端末と復帰 | `HA do pane.resize --direction right --pane "$PANE" --px 400`（幅が 100 桁未満になるまで px を増やすか繰り返す）、1秒後に `t7a-small`。`--direction left` で同じだけ戻し、`t7b-restored`。続けて、5秒あけて `hc keys "$TT" r` の直後に `--direction right --px 50` で縮め（100桁以上のまま。足りなければ省いて record に書く）、3秒後に `t7c-resized-during-fetch`、`--direction left --px 50` で戻して `t7d-restored` | t7a: 画面に `端末が小さすぎます`、`100x25 以上に広げてください`、`現在 <桁>x<行>`、`q で終了` の4行だけ（罫線やパネルなし）。t7b、t7d: 元のパネルと一覧が崩れずに出る。t7c: 狭い幅で列が詰まっても罫線、タイトル、最下行が崩れない | `grep -v '^ *$' t7a-small.screen` が4行、`現在` の桁が 100 未満。t7b/t7d は T6 と同じ観測 |
| T8 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\"; echo SHELL_OK; stty -a \| grep -oE -- '-?(icanon\|echo\|isig) ' \| tr -d '\n'; echo"`、`t8-after-q` | 同じ pane に shell のプロンプトが戻る。`bl exit=0`、`SHELL_OK`、`icanon isig echo`（`-icanon`、`-echo` ではない。raw mode でない） | 画面の最後の数行 |
| T9 Ctrl+C で終了 | `hc send "$TT" "clear; $BLT"`、3秒後に `t9a-before-ctrlc`、`hc keys "$TT" ctrl+c`、T8 と同じ確認で `t9b-after-ctrlc` | T8 と同じ（終了コード 0、`SHELL_OK`、`icanon isig echo`） | 同上 |
| T10 作業ディレクトリの設定 | 期待の一覧: `"$BL" issue list -p "$P" --status "$ST2N" --json \| jq -r '"total \(.total)", .items[].issueKey' > "$EV/t10-expected.txt"`。5秒あけて `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `t10a-workdir`。`hc keys "$TT" q`。`hc send "$TT" "clear; cd $T/work-bad && $BLT"`、4秒後に `t10b-bad-status`、`hc keys "$TT" q` | t10a: Enter を押さずに、`project` の `$P` が選択済みで課題一覧が出る。タイトルの件数と行が t10-expected.txt と同じで、状態の列がすべて `$ST2N`。t10b: 右のパネルは空で、最下行に `入力エラー: issue.list.status の "all" に完全一致する状態がありません`（設定の `all` は状態の名前として扱い、条件を外さない） | 画面の行のキーと t10-expected.txt の比較、状態の列、最下行 |
| T11 `NO_COLOR` | `hc send "$TT" "clear; NO_COLOR=1 $BLT"`（`$T/work` で）、4秒後に `t11-no-color`、`hc keys "$TT" q` の後に T8 と同じ確認 | 画面の内容は T10a と同じで崩れない。終了後に shell が使える | 画面のテキスト。`hc read` は色を返さないので、色が出ないことは Agent では観測しない（ユーザーが T13 で見る） |
| T12 起動前の設定エラー | Pi 側で `$R "$EV" t12-no-key env -u "$K" "$BLT"`、`$R "$EV" t12-no-profile "$BLT" --profile no-such-profile` | どちらも終了 1。端末を切り替えずに、標準エラーに `設定エラー:` で始まる日本語の1行（環境変数名、profile 名を含む）。標準出力は空 | `.exit`、`.stderr`、`.stdout` が0行 |
| T13 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、プロジェクトを選び、ページを移動し、`q` で終了する。もう一度起動して Ctrl+C で終了する。`NO_COLOR=1 bl` でも起動する | 終了の後、プロンプトが普通に出て、入力した文字が見え、Enter で実行される。`NO_COLOR=1` では色がない | ユーザーの目視 |

### 後始末

```sh
HA do pane.close --pane "$PANE"
HA ls | jq -r --arg p "$PANE" '[.. | objects | select(.pane?==$p)] | length'   # 0
```

続けて SKILL.md 手順 4 の key とスペース URL の確認、手順 5 の後始末を行う。閉じるのは自分が作った `$PANE` だけ。他の pane と terminal には送信もしない。

### 証拠

`*.screen`（`hc read` の画面のテキスト）、`total.txt`、`t10-expected.txt`、`t12-*` の `.cmd`、`.exit`、`.stdout`、`.stderr`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、各ケースの期待と観測（タイトルの件数、選択した課題キー、`bl exit=`、`stty` の結果）と、総数、429 の有無、未確認の範囲（色、要求の数、再取得の失敗、総数が 100 件以下なら2ページ目）を書く。スペース名は画面に出るが、スペース URL ではないので証拠に残してよい。

### 注意

- 課題は作らない。開発用スペースの総数が 100 件以下なら、2ページ目は実 Backlog では確かめず、自動テスト（下）に任せる。
- 課題の総数が変わると（他の検証で課題を作るなど）、T2、T3 の期待の並びも変わる。期待は毎回その場で `"$BL"` から取る。
- 自動テストが担う保証: 古い応答を捨てる（`response_for_previous_project_is_discarded_after_switching`）、訪問済みのページで取得しない（`returning_to_visited_page_keeps_selection_without_fetching`）、再取得の失敗で元の表示を保つ（`failed_refresh_keeps_shown_page_and_successful_refresh_discards_kept_pages`）、小さい端末の案内（`tui::view::tests::terminal_narrower_than_100_columns_shows_only_the_guide_until_widened`）。この節の実操作は、それらを実端末で置き換えない。

## Work Item #7: 課題の詳細

- 担当: D1〜D9 は Agent（Worker が実行し、Root が自分で再実行して照合する）。D10 はユーザー。
- 入口: `bl`（`target/debug/bl`）を、herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。製品は GET だけ（ブラウザで開く操作は `open` の起動だけ）。
- 書込み: 準備の `scripts/seed-detail.sh` だけが、検証用の課題（件名 `[bl-verify] blverifydetail D1 <U+009B>31m`、Markdown の本文）がプロジェクトの新しい100件になければ1件作る。あれば作らず、件名か本文が期待と違うときだけその課題を更新する。削除はできないので課題は残る。
- 制御文字: Backlog は保存時に ESC などの C0 の制御文字と DEL を落とし、U+0085、U+009B などの C1 の制御文字は残す（2026-12-02 に確認）。実 Backlog で無害化を確かめるのは C1 の U+009B（8bit の CSI）。ESC の無害化は自動テスト（`sanitize` と `tui::view::tests::markdown_project_body_is_formatted`）が保証する。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（開発用スペースの設定。Agent はプロジェクトの設定を変えない）。
- 準備、pane の作成、API key の FIFO での受渡し、`HA`、`$S`、`$TT` は Work Item #6 の節の「準備」と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。詳細の取得（`GET /issues/:key`）は検索 API ではない。`Enter` で課題を開くたびに1回出る（表示中の課題を開き直したときは出ない）ので、キーは連打しない。
- 詳細は、課題一覧で `Enter` を押して移る詳細の画面の上のパネルに出る（下はコメント）。開いた直後は詳細にフォーカスがある。`Esc` で一覧へ戻る（選択位置とページはそのまま）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown であること
.pi/skills/verify-project/scripts/seed-detail.sh "$BL" "$P" | tee "$EV/seed-detail.txt"   # "<課題キー> <created|unchanged>"
D1=$(cut -d' ' -f1 "$EV/seed-detail.txt")
"$BL" issue view "$D1" --json > "$EV/d1-view.json"
jq -r '.created' "$EV/d1-view.json"   # API の UTC。期待の JST は +9時間
# ブラウザで開く操作の観測: 引数をファイルに書くだけの `open` の shim（PATH の先頭に置く）
SHIM=$(mktemp -d -t bl-open); printf '#!/bin/sh\nprintf "%%s\\n" "$#" "$@" > %s/argv.txt\n' "$SHIM" > "$SHIM/open"; chmod +x "$SHIM/open"
```

### D. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| D1 詳細が出る | `hc send "$TT" "clear; PATH=$SHIM:\$PATH $BLT"`、3秒後に `hc keys "$TT" enter`（ポップアップでプロジェクトを開く）、4秒後に `d1a-list`。課題一覧で `$D1` の行まで `down` を送り（行の位置は d1a の画面から数える）、`enter`、3秒後に `d1b-detail` | 詳細の画面の上に「詳細 $D1」のパネル。種別のバッジ・課題キー・開始日・期限日・状態のバッジの行、件名、`作成者 …  登録日 …`、属性の表、区切り線、本文（形の詳細は Work Item #30 の節） | 画面のテキスト |
| D2 Markdown の整形 | d1b の画面 | 見出しが `概要`、`リスト` の行（`#` は出ない。Work Item #54 以降。`NO_COLOR` では `## 概要`、`### リスト`）。リストが `- 項目その1` と入れ子、番号つき（#56 の後は `●`/`○` の形。#56 の節）。表が罫線（`┌`、`│`、`┼`）で囲まれ、`\| --- \|` の行が出ない。コードブロックが ```` ```rust ```` と `fn main() {` の行。日本語の幅がずれず、右の罫線が揃う | 画面のテキスト（表とコードブロックが画面に入らなければ D6 のスクロール後の画面で見る） |
| D3 制御文字 | d1b の画面 | 件名が `[bl-verify] blverifydetail D1 \u{9b}31m`、本文の行が `ここに CSI があります: \u{9b}2J 終わり`（D6 の画面）。課題一覧の件名の列も `\u{9b}31m`。画面の色が変わったり消えたりしない | 画面のテキスト。d1-view.json に U+009B があること（`jq '[.summary, .description \| explode[] \| select(. == 155)] \| length'` が 2） |
| D4 JST | d1b の画面 | `登録日 <created+9h>`（`YYYY-MM-DD HH:MM`）。期待は d1-view.json の `.created` を9時間進めた値。更新日時は出ない | 期待を `date -j -u -v+9H -f '%Y-%m-%dT%H:%M:%SZ' <値> '+%Y-%m-%d %H:%M'` で作り、画面と比べる |
| D5 別の課題へ移る | `hc keys "$TT" esc down enter`、3秒後に `d5a-next`。`hc keys "$TT" esc up enter`、3秒後に `d5b-back` | d5a: 詳細のタイトルと件名が、一覧で選んだ次の課題に変わる（d1b と違う）。d5b: `$D1` の詳細に戻る | 詳細のタイトルのキー。前の課題の内容が残らないこと。別の課題を開いた後の応答を捨てることは、自動テスト `tui::state::tests::detail_response_for_previous_issue_is_discarded_after_opening_another_issue` が保証する（画面では応答の順を作れない） |
| D6 本文のスクロール | 詳細の画面を開いたまま（フォーカスは詳細）、`d6a-focus`。`hc keys "$TT" pagedown pagedown`、`d6b-scrolled`。`hc keys "$TT" pagedown pagedown pagedown pagedown pagedown pagedown`、`d6c-end`。`hc keys "$TT" up`、`d6d-up`。`hc keys "$TT" pageup pageup pageup pageup pageup pageup pageup pageup`、`d6e-top` | d6a: 詳細のパネルの罫線がフォーカスの表示になり、最下行が詳細のキーの案内（`↑↓移動`、`oブラウザ`。Work Item #78 以降）。d6b: 本文が20行進む（見出しと件名の行は動かない）。d6c: 最後の行 `最後の行です。` が本文の領域の最下行に出て、それより先へ進まない。d6d: 1行戻る。d6e: 本文の先頭 `概要`（Work Item #54 以降、`#` は出ない）に戻る | 画面のテキスト。スクロールの上限は `tui::state::tests::detail_scroll_stays_within_limit_and_resets_on_another_issue` も確かめる |
| D7 詳細の再取得 | 詳細にフォーカスがある状態で `hc keys "$TT" r`、すぐに `d7a-refreshing`、3秒後に `d7b-refreshed` | d7a: 詳細のタイトルに `取得中`（速いと見えない）。表示中の詳細は残る。d7b: 同じ課題の詳細。最下行にエラーがない | 画面のタイトル、最下行。再取得の失敗で元の詳細を保つことは、実 Backlog で障害を起こせないので自動テスト `tui::state::tests::failed_detail_refresh_keeps_shown_detail` が保証する |
| D8 ブラウザで開く | `hc keys "$TT" o`、1秒後に `d8-open`。証拠には host を伏せて残す: `sed -E 's#^https://[^/]+/#https://<host>/#' "$SHIM/argv.txt" > "$EV/d8-argv.txt"`（`$SHIM/argv.txt` を `$EV` に写さない） | `argv.txt` の1行目が `1`（引数が1つ）、2行目が `https://<spaceUrl の host>/view/$D1`。host が隔離設定の `spaceUrl` と同じ（比べるだけで表示しない）。画面の最下行にエラーがない | `U=$(jq -r .profiles.default.spaceUrl "$XDG_CONFIG_HOME/backlog/config.json"); [ "$(sed -n 2p "$SHIM/argv.txt")" = "${U%/}/view/$D1" ] && echo URL_MATCH`（値は表示しない。`bl` は `spaceUrl` の末尾の `/` を除いて使うので、期待も除く）。shell を介さないことはコード（`Command::new("open").arg(url)`）で確かめる |
| D9 Backlog 記法の原文表示 | 実 Backlog では行わない（開発用スペースのプロジェクトは Markdown だけで、Agent はプロジェクトの設定を変えない） | Backlog 記法のプロジェクトの本文が、変換されずに原文のまま出る（`* 見出し`、`\|列A\|列B\|h`、`{code}` がそのまま。Markdown の表の記法も整形しない） | 自動テスト `tui::view::tests::backlog_notation_project_body_is_shown_as_is`（`TestBackend`）。record には「実 Backlog では未確認、自動テストで保証」と書く |
| D10 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、課題を選んで詳細と本文を読み、`o` で既定のブラウザに課題が開くことを確かめる | 課題のページがブラウザで開く。本文が読める | ユーザーの目視 |

終了: `hc keys "$TT" q`。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`text-formatting-rule.txt`、`seed-detail.txt`、`d1-view.json`、`d8-argv.txt`（host を伏せたもの）、`pane.txt`、`source.txt`、`record.md`。`record.md` に、各ケースの期待と観測（課題キー、JST の期待値と画面の値、スクロールの位置、argv の形、`URL_MATCH`）と、seed で作ったかどうか、429 の有無、未確認の範囲（Backlog 記法は自動テストのみ、再取得の失敗、応答の順、実際にブラウザが開くこと）を書く。

### 注意

- `seed-detail.sh` は件名と本文に U+009B を含む課題を作る。件名と本文を端末にそのまま出さない（`"$BL"` の固定表示は無害化するが、`jq -r .summary` は制御文字をそのまま出す）。`d1-view.json` の `.summary` と `.description` を `jq -r` で出さない。
- 課題一覧の並びは更新日時の降順。他の検証で課題が増えると `$D1` の行の位置が変わるので、毎回 d1a の画面から数える。`$D1` が1ページ目になければ `n` で移る。
- 自動テストが担う保証: 別の課題を開いた後の応答を捨てる（`detail_response_for_previous_issue_is_discarded_after_opening_another_issue`）、再取得の失敗で元の詳細を保つ（`failed_detail_refresh_keeps_shown_detail`）、スクロールの上限（`detail_scroll_stays_within_limit_and_resets_on_another_issue`）、`o` の対象（`open_in_browser_targets_selected_issue`）、Markdown の整形と制御文字と JST（`tui::view::tests::markdown_project_body_is_formatted`、`jst_adds_nine_hours_to_api_time`）、Backlog 記法の原文（`backlog_notation_project_body_is_shown_as_is`）。

## Work Item #8: コメントと変更履歴

- 担当: C1〜C10 は Agent（Worker が実行し、Root が自分で再実行して照合する）。C11 はユーザー。
- 入口: `bl`（`target/debug/bl`）を、herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。製品は GET だけ。
- 書込み: 準備の `scripts/seed-comments.sh` だけが、検証用の課題（件名 `[bl-verify] blverifycomments C1`）がプロジェクトの新しい100件になければ1件作り、その課題のコメントが24件に足りないときだけ、足りない分の手順（本文だけ20件、状態だけの変更、期限日だけの変更、本文と状態の変更、課題の本文の更新）を行う。足りていれば何もしない。変更するのはこの課題だけ。削除はできないので課題とコメントは残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに状態が2つ以上ある。
- 準備、pane の作成、API key の FIFO での受渡し、`HA`、`$S`、`$TT` は Work Item #6 の節の「準備」と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。コメント一覧（`GET /issues/:key/comments`）は検索 API ではない。`Enter` で課題を開くたびに1回出る（表示中の課題を開き直したときは出ない）ので、キーは連打しない。
- コメントは詳細の画面（課題一覧で `Enter`）の下のパネルに出る。`Tab` で詳細とコメントのフォーカスを切り替える。`Esc` で一覧へ戻る。コメントのパネルでは `←`/`p` がひとつ古い、`→`/`n` がひとつ新しい、`P` が最古、`N` が最新、`↑↓`・`PageUp`/`PageDown`（`K`/`J`）・`Home`/`End`（`g`/`G`）がスクロール、`r` が最新の20件の取り直し。1回の取得は20件。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
.pi/skills/verify-project/scripts/seed-comments.sh "$BL" "$P" "$T/long-v1.txt" "$T/long-v2.txt" | tee "$EV/seed-comments.txt"   # "<課題キー> <created|existing> before <n> added <m>"
C=$(cut -d' ' -f1 "$EV/seed-comments.txt")
wc -l -c "$T/long-v1.txt" "$T/long-v2.txt" | tee "$EV/long-body-size.txt"   # 版1 2000行、版2 2050行
$R "$EV" c-all "$BL" issue comment list "$C" --order asc --limit 100 --json
jq -c '.items[] | {id, content, f: [.changeLog[].field]}' "$EV/c-all.stdout" > "$EV/c-all.txt"   # 24件。期待の ID と並びはここから取る
jq -e '.items | length == 24' "$EV/c-all.stdout"
```

`c-all.txt` の各行は古い順。1行目が `wi8 本文だけ #01 最古のコメント`、21行目が `status` だけ、22行目が `limitDate` だけ、23行目が本文 `wi8 本文と状態の変更` と `status`、24行目が `description` だけ（本文は空か null）。画面にコメントの ID は出ないので、各コメントは本文と変更履歴の内容（と見出しの日時）で見分ける。以下「#n」は c-all.txt の n 行目のコメント（#1=最古、#24=最新）。見出しの期待の日時は `jq -r '.items[<n-1>].created'` を JST にした値（`date -j -u -v+9H -f '%Y-%m-%dT%H:%M:%SZ' <値> '+%Y-%m-%d %H:%M'`）。

### C. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| C1 最新のコメント | `hc send "$TT" "clear; $BLT"`、3秒後に `hc keys "$TT" enter`（ポップアップでプロジェクトを開く）、4秒後に `c1a-list`。`$C` の行まで `down`（d1a と同じく画面から数える。更新が最新なら先頭）、`enter`、3秒後に `c1b-newest` | 詳細の画面の下に「コメント 24/24」のパネル（位置/件数。古い方から数える。タイトルに課題キーはない）。1行目が `<作成者>  <#24 の作成日時 JST>`（`（JST）` とコメントの ID はない）、続いて `詳細` の行と、その下に差分の行 | 画面のテキスト。課題一覧の `> ` の行が `$C` |
| C2 本文の差分 | `hc keys "$TT" tab`（コメントへ）、`c2a-diff`。`hc keys "$TT" pagedown pagedown`、`c2b-diff-scrolled` | 差分の行は先頭が ` `（変わらない行）、`-`（版1の行）、`+`（版2の行）。c2a に ` 行 0001: 長い本文…` から並び、`-行 0010: 長い本文の差分の確認に使う行です。…` と `+行 0010: 版2で書き換えた行です。` が続く。c2b は20行進む。最下行がコメントのキーの案内（`←→前後`）でエラーがない | 画面のテキスト |
| C3 差分の速さ | C2 の各キーの直後（1秒以内）に画面を読む: `hc keys "$TT" pagedown; sleep 0.3; "$S" "$EV" c3a-fast "$TT"`。`hc keys "$TT" pagedown pagedown`（差分の途中へ）、1秒後に `hc keys "$TT" left right` を送って 0.3 秒後に `c3b-back` | c3a が c2b からさらに10行進んだ画面。c3b が再び #24 の差分の先頭（`詳細` の行。取得し直さずに窓から出し、スクロールは先頭に戻る）。いずれも `取得中` が出ず、キーの後 0.3 秒で反映している | 画面のテキスト。描画1回と差分の計算の時間は「注意」の計測で確かめ、record に書く |
| C4 本文と変更履歴の両方 | `hc keys "$TT" left`、1秒後に `c4-both` | #23。`状態  <状態1以外> → <状態1>` の行と、空行の後に本文 `wi8 本文と状態の変更` | 画面のテキストと c-all.txt の23行目 |
| C5 変更履歴だけ | `hc keys "$TT" left`、1秒後に `c5a-due`。`hc keys "$TT" left`、1秒後に `c5b-status` | c5a: #22、`期限日  未設定 → 2026-12-31`（変更前が空なので `未設定`）の行だけで本文なし。c5b: #21、`状態  <状態1> → <状態2>` の行だけ | 画面のテキスト |
| C6 本文だけ | `hc keys "$TT" left`、1秒後に `c6-body` | #20、変更履歴の行がなく、本文 `wi8 本文だけ #20` | 画面のテキスト |
| C7 窓の端を越える | `hc keys "$TT"` に `left` を15回（`#05` へ。最新の20件の窓の最古）、2秒後に `c7a-window-oldest`。`hc keys "$TT" left`、すぐに `c7b-fetching`、3秒後に `c7c-older` | c7a: `wi8 本文だけ #05`、タイトル `コメント 5/24`。c7b: タイトルに `取得中`（速いと見えない）。c7c: `wi8 本文だけ #04`（`maxId=$ID5` の続きの4件を窓の前に足した）。続けて `hc keys "$TT" left left left`、1秒後に `c7d-oldest-by-steps`: `wi8 本文だけ #01 最古のコメント` とタイトル `コメント 1/24`。さらに `left` を送っても変わらない（`c7e-stay`） | 画面のテキスト。要求の引数（`maxId` つきの降順）は自動テスト `tui::state::tests::moving_past_oldest_in_window_fetches_older_page_with_max_id` が保証する |
| C8 最新・最古へ直接 | `hc keys "$TT" r`、3秒後に `c8a-refreshed`。`hc keys "$TT" shift+p`（`P`）、すぐに `c8b-fetching-oldest`、3秒後に `c8c-oldest`。`hc keys "$TT" shift+n`（`N`。`hc keys "$TT" N` は小文字の `n` として届くので使わない）、3秒後に `c8d-newest` | c8a: `r` で最新の20件に置き換わり、#24（`詳細` と差分。最新）、エラーなし。c8c: 1件ずつたどらずに #1、`wi8 本文だけ #01 最古のコメント`、タイトル `コメント 1/24`。c8d: #24、`コメント 24/24` | 画面のテキスト。全件を取得しないこと（`order=asc` の1ページだけ）は自動テスト `tui::state::tests::jumping_to_oldest_outside_window_fetches_only_the_oldest_page` が保証する。画面では、c8c が1回の取得（3秒以内）で出ることを見る |
| C9 別の課題へ移る | `hc keys "$TT" esc`（課題一覧へ。最下行が課題一覧の案内 `←→ページ` になる）、`hc keys "$TT" down enter`、3秒後に `c9a-other`。`hc keys "$TT" esc up enter`、3秒後に `c9b-back` | c9a: 詳細のパネルのタイトルが開いた課題のキーに変わり、コメントのパネルに `$C` のコメント（#24 の差分）が残らない（コメントがない課題は `コメントはありません`）。c9b: `$C` の最新 #24（`コメント 24/24`）に戻る（`$C` のコメントは C8 の後の表示ではなく、開き直しで取り直した最新） | 詳細のパネルのタイトルのキーとコメントの内容。別の課題を開いた後の応答を捨てることは、自動テスト `tui::state::tests::comments_response_for_previous_issue_is_discarded_after_opening_another_issue` が保証する |
| C10 再取得の失敗 | 実 Backlog では起こさない（意図的な障害は禁止） | 再取得の失敗で、元の窓と表示位置を保ち、最下行にエラーを出す | 自動テスト `tui::state::tests::failed_comments_refresh_keeps_window_and_position`。record には「実 Backlog では未確認、自動テストで保証」と書く |
| C11 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、課題を選んでコメントを読み、古い方・新しい方、最古・最新へ移る。本文の変更の差分の色（削除が赤、追加が緑。`NO_COLOR=1` では色なし）を見る | 1件ずつ読めて、差分の色が出る | ユーザーの目視 |

終了: `hc keys "$TT" q`。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`$T` の長い本文も消える）。

### 証拠

`*.screen`、`seed-comments.txt`、`long-body-size.txt`、`c-all.*`、`c-all.txt`、`diff-timing.txt`（`measure-diff.sh` の出力）、`pane.txt`、`source.txt`、`record.md`。`record.md` に、各ケースの期待と観測（どのコメントか（#n）、タイトルの `コメント <位置>/<件数>`、差分の行、キーから画面の反映までの時間）と、seed で足した件数、長い本文の大きさ（行数とバイト数）と差分の計測結果、429 の有無、未確認の範囲（再取得の失敗、応答の順、色）を書く。

### 注意

- 差分の計測（C3 と一緒に行う）: `.pi/skills/verify-project/scripts/measure-diff.sh "$PWD" "$T/measure" "$EV/c-all.stdout" "$T/long-v1.txt" "$T/long-v2.txt" | tee "$EV/diff-timing.txt"`。`$T` に一時の Cargo package を作り、`bl` と同じ library の関数（`parse_comments`。差分の計算はここで一度だけ行う）と描画（`view::draw` を `TestBackend` 120x40 へ）の時間を、debug と release で測る（repository の製品に測定用のコードを足さない。通信しない）。入力は実 Backlog の変更履歴（`real`）と、長い本文の全文どうし（`full`、最悪値）。期待: どちらも差分の計算が 1秒未満、描画1回（`draw_avg_ms`）が debug で 100ms 未満。超えたら「遅い」として Root に報告する。
- 実 Backlog の変更履歴の `description` の `originalValue` と `newValue` は、それぞれ先頭の 10,000 文字までになる（2026-12-02 に確認。`jq '.items[23].changeLog[0] | [(.originalValue|length), (.newValue|length)]' c-all.stdout` が `[10000,10000]`）。画面の差分も、その範囲（変更前は版1の 0223 行目の途中まで、変更後は版2の 0235 行目の途中まで。`jq -r '.items[23].changeLog[0].originalValue' c-all.stdout | tail -1` が `行 0223: 長い`、`newValue` が `行 0235: 長い本文の差分の確認に使う行`）で終わる。両者の切れる位置が違うので、差分の末尾（版1の 0223 行目の途中から版2の 0235 行目の途中まで）は、実際には変わっていない行も切り詰めのせいで `+`/`-` に見える。
- seed の課題の更新日時は seed を実行した時刻なので、通常は課題一覧の先頭にある。他の検証で課題が増えたら、行の位置を画面から数える。
- `seed-comments.sh` はコメントの件数で進み具合を決める。この課題に別のコメントを足さない。
- 自動テストが担う保証: 別の課題を開いた後の応答を捨てる（`comments_response_for_previous_issue_is_discarded_after_opening_another_issue`）、再取得の失敗で元の窓と表示位置を保つ（`failed_comments_refresh_keeps_window_and_position`）、最古への移動で全件を取得しない（`jumping_to_oldest_outside_window_fetches_only_the_oldest_page`）、窓の端を越えると `maxId` つきで取得する（`moving_past_oldest_in_window_fetches_older_page_with_max_id`）、差分の行（`description_diff_marks_removed_and_added_lines`）、描画（`tui::view::tests::comment_shows_heading_changes_diff_and_body_one_at_a_time`）。

## Work Item #9: 検索

- 担当: Q1〜Q12 は Agent（Worker が実行し、Root が自分で再実行して照合する）。Q13（日本語 IME）と Q14（利用者の端末）はユーザー。
- 入口: `bl`（`target/debug/bl`）を、herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。製品は GET だけ。
- 書込み: 準備の `scripts/seed-search.sh` だけ（Work Item #3 の節と同じ。S1〜S3 を再利用し、期待とずれた項目だけを直す）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに状態とマイルストーンが2つ以上ある。
- 準備、pane の作成、API key の FIFO での受渡し、`HA`、`$S`、`$TT` は Work Item #6 の節の「準備」と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。`bl` の検索1回は検索 API を2回使う（件数も取る）ので、検索を実行するケースどうしは5秒以上あける。ダイアログを開くたびに候補（状態、ユーザー、マイルストーン、自分）を取得するが、これは検索 API ではない。
- ダイアログ: 課題一覧を出した後に `/` で開く。項目は見た目の順に キーワード → 全プロジェクト → 状態 → 担当者（先頭が「自分」）→ マイルストーン の順に `Tab`（`Shift+Tab` は逆順。Work Item #32 で全プロジェクトをキーワードの次に移した）。候補は `↑↓`/`jk` で動かし `Space` で切り替える。`Enter` で検索、`Esc` で取消。開いたときの値は現在の条件。

### 準備

Work Item #3 の節の準備（`$P`、`seed.txt`、`$S1`〜`$S3`、状態とマイルストーンの名前、`ks`、`want`、`RS`）と、Work Item #6 の節の準備（`$BLT`、pane、FIFO、`$S`、`$TT`）を行う。期待は毎回その場で `"$BL"` から取る（ケース名 `x-*`）:

| 期待のケース | コマンド |
| --- | --- |
| x-keyword | `issue list -p "$P" "$W" --status all --json` |
| x-status-or | `issue list -p "$P" "$W" --status "$ST1N" --status "$ST2N" --json` |
| x-status2 | `issue list -p "$P" "$W" --status "$ST2N" --json` |
| x-self | `issue list -p "$P" "$W" --assignee self --json` |
| x-ms-or | `issue list -p "$P" "$W" --milestone "$MAN" --milestone "$MBN" --json` |
| x-and | `issue list -p "$P" "$W" --status "$ST2N" --milestone "$MAN" --json` |
| x-all-keyword | `issue list -p all "$W" --json` |
| x-all-mine | `issue mine -p all --json` |
| x-noconds | `issue list -p "$P" --status all --limit 100 --json`（1ページ目の100件） |

各期待を `RS "$EV" <ケース> "$BL" ...` で実行し、`jq '.total, [.items[].issueKey]'` を `expected.txt` に残す。画面の候補の並びは `status list`、`user list`、`milestone list` の並びと同じ（1番目が状態1、マイルストーン A）。

`hc send "$TT" "clear; $BLT"`、3秒後に `hc keys "$TT" enter`（ポップアップ）でプロジェクトを開き、課題一覧が出るのを待つ（`$T` に作業ディレクトリの設定はない）。

### Q. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Q1 ダイアログを開く | `hc keys "$TT" /`、2秒後に `q1-dialog` | 中央に「検索」の枠。`キーワード:`（空）、`全プロジェクト: [ ]`、状態・担当者・マイルストーンの3つの一覧。担当者の先頭が `自分`、続いて `user list` の名前。最下行が `文字を入力  Tab/Shift+Tab 項目  Enter 検索  Esc 取消` | 画面のテキストと各一覧の `jq -r '.items[].name'` |
| Q2 キーワード | `hc send "$TT" "$W"`（貼付けと Enter）、4秒後に `q2-keyword` | ダイアログが閉じ、課題一覧のタイトルが `課題 $P 「$W」  ページ 1/1（<x-keyword の total>件）`。行のキーが x-keyword と同じ並び | 画面の行のキーと expected.txt |
| Q3 状態の OR | `/`、`tab tab space down space`（状態1と状態2）、`q3a-select`、`enter`、4秒後に `q3b-result` | q3a: 状態の一覧で2つが `[x]`。q3b: タイトルに `絞り込み中`、x-status-or と同じ | 同上 |
| Q4 状態を外す | `/`、`tab tab space enter`（状態1を外す。開いたときの値が前の条件であることも示す）、`q4-status2` | x-status2 と同じ | 同上 |
| Q5 担当者「自分」 | `/`、`tab tab down space tab space`（状態2を外し、自分を選ぶ）、`q5a-select`、`enter`、`q5b-result` | x-self と同じ | 同上 |
| Q6 マイルストーンの OR | `/`、`tab tab tab space tab space down space`（自分を外し、A と B）、`q6a-select`、`enter`、`q6b-result` | x-ms-or と同じ | 同上 |
| Q7 項目間の AND | `/`、`tab tab down space tab tab down space`（状態2を足し、B を外す）、`q7a-select`、`enter`、`q7b-result` | x-and と同じ | 同上 |
| Q8 横断（キーワードだけ） | `/`、`tab tab down space`（状態2を外す。候補の選択位置は開くたびに先頭）、`shift+tab`（全プロジェクト）、`space`、`q8a-select`、`enter`、`q8b-result` | q8a: `全プロジェクト: [x]`、状態とマイルストーンのタイトルに `（無効）`、その候補と自分以外の担当者が `[-]`（マイルストーン A は選んだままでも `[-]`）。下の行に `全プロジェクトでは…無効`。q8b: タイトルが `課題 全プロジェクト 「$W」`、x-all-keyword と同じ（マイルストーンの条件を使えば S2 が出ない） | 同上 |
| Q9 横断（条件なしはエラー） | `/`、`ctrl+u`（キーワードを消す）、`enter`、`q9-error` | ダイアログが開いたまま、下の行に `入力エラー: 全プロジェクトの検索には、キーワードか担当者「自分」が必要です`。課題一覧は Q8 のまま | 画面のテキスト。要求を出さないことは自動テスト `all_projects_search_without_keyword_or_myself_is_not_sent` が保証する |
| Q10 横断（自分だけ） | Q9 のダイアログのまま `tab tab tab space`（自分）、`enter`、`q10-result` | タイトルが `課題 全プロジェクト 絞り込み中`、件数と行が x-all-mine と同じ | 同上 |
| Q11 やり直しで保持を捨てる | `/`、`ctrl+u` でキーワードを消し、全プロジェクトを外し、状態・担当者・マイルストーンの `[x]` をすべて外す（前の条件が初期値に残っているので、画面を見ながら `Space` で外す。`[x]` がないことを `q11-select` で確かめる）。`enter`（条件なし。課題一覧の画面へ戻る）、`q11a-page1`。`n`、3秒後に `q11b-page2`。5秒あけて `/`、`ctrl+u`、`enter`（同じ条件のやり直し）、`q11c-redo`。5秒あけて `n`、すぐに `q11d-refetching`、3秒後に `q11e-page2` | q11a: x-noconds の1ページ目、`ページ 1/N`（N は total ÷ 100 の切上げ）。q11b: `ページ 2/N`（総数が 100 件以下なら `n` で変わらないので、q11b〜q11e は「未確認（ページが1つ）」と record に書く）。q11c: 1ページ目。q11d/e: 2ページ目を取得し直す（`取得中` が見えれば取得し直した証拠。速いと見えない） | 画面。保持を捨てること自体は自動テスト `new_search_discards_kept_pages_and_previous_responses` が保証する。`取得中` が見えなければ record に「画面では区別できず」と書く |
| Q12 入力の編集と取消、小さい端末 | 下の「Q12 の手順」 | 日本語・結合文字・絵文字が入り、`Backspace` で1文字ずつ消える。入力中の `q` などで終了・移動しない。`Esc` で条件が変わらない。小さい端末でダイアログが崩れない | 画面 |
| Q13 日本語 IME（ユーザー） | ユーザーが自分の端末（herdr ではなく普段の端末）で `bl` を起動し、課題一覧で `/`、日本語 IME で `検証` などを変換し、確定の Enter を押す。もう一度 Enter を押す | 確定の Enter では検索が走らず（ダイアログが開いたまま、キーワードに確定した文字が入る）、次の Enter で1回だけ検索が走る。Backspace で1文字ずつ消える | ユーザーの目視。Agent が herdr で文字列を送ることは、この確認の代わりにならない |
| Q14 利用者の端末（ユーザー） | ユーザーが自分の端末で、状態や担当者を複数選んで検索し、全プロジェクトに切り替え、`Esc` で取り消す。小さい端末でダイアログを開く | 結果が条件どおりで、ダイアログが崩れない | ユーザーの目視 |

### Q12 の手順

`hc send` は貼付けの後に Enter を押すので、キーワードに文字を入れると同時に検索が走る（検索は1回）。これを使い、入れた文字をダイアログで確かめる:

1. ダイアログを開き、`hc keys "$TT" ctrl+u` で前のキーワードを消してから、`hc send "$TT" "$TXT"` を送る。`TXT=$(printf '日本\343\201\213\343\202\231\360\237\221\250\342\200\215\360\237\221\251\342\200\215\360\237\221\247')`（`日本` + か + U+3099 + ZWJ の家族の絵文字。Pi 側で UTF-8 のバイトから作る。`$'\u…'` は環境によって展開されずリテラルが入る）。送ると検索が1回走る（検索が1回走る。キーワードに一致する課題がなければ `課題がありません`）。`q12a-sent`: タイトルにキーワードがそのまま出る。
2. 5秒あけて `/`、`q12b-open`: キーワードに同じ文字列。`backspace`、`q12c-bs1`: 絵文字（ZWJ 列）が1回で消える。`backspace`、`q12d-bs2`: `か゛`（結合文字）が1回で消える。`backspace`、`q12e-bs3`: `本` が消え `日` が残る。
3. `hc keys "$TT" q j k r n p o`、`q12f-keys`: キーワードが `日qjkrnpo`、bl は終了せず、課題一覧は動かない。
4. `esc`、`q12g-cancel`: ダイアログが閉じ、課題一覧のタイトルは手順1の条件のまま（取り消しで条件を変えない）。
5. 小さい端末: `/` を開いたまま、`HA do pane.resize --direction right --pane "$PANE" --px <n>` で `端末が小さすぎます` が出るまで縮め（`q12i-too-small`。`現在 <桁>x<行>` の桁が 100 未満）、`--direction left --px 25` を案内が消えるまで繰り返して 100 桁付近に戻す。`q12h-small`: ダイアログの枠、キーワード、全プロジェクト、3つの一覧、最下行の案内が崩れずに出る。100 桁未満では `端末が小さすぎます` の案内だけ。元に戻して `esc`。
6. 幅を戻して `esc`（`q12j-restored`、崩れない）。終了: `hc keys "$TT" ctrl+c` の後、Work Item #6 の T8 と同じ確認（`q12k-after-ctrlc`）: `bl exit=0`、`SHELL_OK`、`icanon isig echo`。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`seed.txt`、`x-*` の `.cmd`/`.exit`/`.stdout`/`.stderr`、`expected.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、各ケースの期待（expected.txt の件数とキー）と観測（画面のタイトル、行のキー、ダイアログの表示）、429 の有無、未確認の範囲（IME、色、要求の数、応答の順）を書く。

### 注意

- 期待の集合は Work Item #3 の節と同じく、目印語 `blverifysearch` の課題が S1〜S3 だけであることに依存する。
- 全プロジェクトの結果が複数のプロジェクトにまたがることは、開発用スペースのプロジェクトが1つなので観測しない（対象外）。課題ごとのプロジェクトで本文の書式を決めることは、自動テスト `tui::view::tests::body_format_follows_the_project_of_the_opened_issue` が保証する。
- 自動テストが担う保証: 条件の OR と AND と query（`search_with_multiple_candidates_sends_or_within_and_across_fields`）、横断の条件（`all_projects_search_uses_only_keyword_and_myself`、`all_projects_search_without_keyword_or_myself_is_not_sent`）、やり直しで保持と古い応答を捨てる（`new_search_discards_kept_pages_and_previous_responses`）、1文字ずつの削除と入力中の `q`、`Esc`、Ctrl+C（`keyword_input_deletes_one_grapheme_at_a_time_and_keeps_command_keys_as_text`）、閉じたダイアログの候補を捨てる（`candidates_for_closed_dialog_are_discarded`）、プロジェクトの切替で条件を戻す（`switching_project_resets_search_conditions`）、ダイアログの描画と小さい端末（`tui::view::tests::search_dialog_shows_fields_and_disabled_conditions_for_all_projects`、`search_dialog_fits_the_smallest_terminal`）。

## Work Item #10: 課題の作成

- 担当: E1〜E12 と E15 は Agent（Worker が実行し、Root が自分で再実行して照合する）。E13（自分の nvim 設定と日本語 IME での作成）と E14（利用者の端末）はユーザー。Agent の確認で E13 を代替しない。
- 入口: `bl`（`target/debug/bl`）を、herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。
- 書込み: E8 の1回だけ、課題を1件作る（件名の先頭 `[bl-verify] wi10 <日時>`）。E9 は Backlog が 400 で拒否するので作られない。他の課題は変更しない。削除はできないので課題は残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、API key。なければ BLOCKED。tmux で代用しない）と、`nvim` がある。先頭のプロジェクトに種別が1つ以上、マイルストーンが2つ以上、優先度が2つ以上ある。
- 準備、pane の作成、API key の FIFO での受渡し、`HA`、`$S`、`$TT` は Work Item #6 の節の「準備」と同じ。課題の検索 API の回数の制限と 429 の扱いも同じ。作成の後に課題一覧の取り直し（検索 API 2回）が出るので、E8、E9 の送信どうしは5秒以上あける。フォームを開くたびに候補（種別、優先度、ユーザー、マイルストーン、自分）を取得するが、これは検索 API ではない。
- editor の隔離: 検証用の設定は `"editor": ["nvim"]`（Work Item の指定どおり。`--clean` は付けない）。nvim は設定を `$XDG_CONFIG_HOME/nvim`、plugin（`site/pack`）を `$XDG_DATA_HOME/nvim/site`、shada と swap を `$XDG_STATE_HOME/nvim` から読み書きするので、pane のシェルで `XDG_CONFIG_HOME`、`XDG_DATA_HOME`、`XDG_STATE_HOME`、`XDG_CACHE_HOME` をすべて `$T` の下へ向ける。`XDG_CONFIG_HOME` だけでは、利用者の `~/.local/share/nvim/site/pack` の plugin と shada が読まれる（2026-12-03 に `nvim --headless` の `stdpath()` と `packpath` で確認）。開発機の `/etc/xdg/nvim`、`/opt/homebrew/etc/xdg/nvim`、`/opt/homebrew/share/nvim/site` などは存在しない（あれば record に書く）。
- フォーム: 課題一覧を出した後に `c`。項目は 件名 → 種別 → 優先度 → 担当者 → マイルストーン → 開始日 → 期限日 → 本文 → 添付 の順に `Tab`。候補は `↑↓`/`jk` と `Space`、本文は `e` で editor、`Enter` で確認画面、確認画面の `y` で送信、`n`/`Esc` で戻る。`Esc` の取消は、変更があれば破棄の確認（`y` 破棄、`n` 戻る）。
- `hc` の制約: `hc send` は貼付けの後に Enter を押す（フォームでは確認画面へ進む。送信はしない）。`hc keys` に `:` のキー名はない。nvim の保存して終了は `hc keys "$TT" shift+z shift+z`（`ZZ`）、異常終了は `hc keys "$TT" g shift+q`（`gQ` で Ex mode）の後に `hc send "$TT" cq`。normal mode の nvim に `hc send` で `:wq` を貼り付けると、コマンドではなく本文の挿入になる（`u` で戻す）。
- 端末の大きさ: `HA do pane.resize` は、その pane が画面に出ていない（利用者が別の space を見ている）と `that pane isn't on screen` で失敗する。そのときは bl を起動する前に pane のシェルで `stty rows 25 cols 100` として大きさを変え、終了後に `stty rows <元の行> cols <元の桁>` で戻す（record にどちらで行ったか書く）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）を行う。ただし、隔離設定に editor を足すのは pane を作る前、FIFO の後のシェルの設定は次のように XDG の4つを向ける:

```sh
jq '. + {editor: ["nvim"]}' "$T/xdg/backlog/config.json" > "$T/c.json" && mv "$T/c.json" "$T/xdg/backlog/config.json"
mkdir -p "$T/data" "$T/state" "$T/cache" "$T/work/.backlog" "$T/work-bad/.backlog" "$T/xdg-noeditor/backlog"
jq 'del(.editor)' "$T/xdg/backlog/config.json" > "$T/xdg-noeditor/backlog/config.json"
for c in issue-type milestone; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
$R "$EV" priority-json "$BL" priority list --json
TYN=$(jq -r '.items[0].name' "$EV/issue-type-json.stdout"); PRN=$(jq -r '.items[1].name' "$EV/priority-json.stdout")
jq -n --arg p "$P" --arg ty "$TYN" --arg pr "$PRN" '{project:$p, issue:{create:{issueType:$ty, priority:$pr, assignee:"self"}}}' > "$T/work/.backlog/settings.json"
jq -n --arg p "$P" --arg pr "$PRN" '{project:$p, issue:{create:{issueType:"nosuch-blverify", priority:$pr, assignee:"self"}}}' > "$T/work-bad/.backlog/settings.json"
"$BL" issue list -p "$P" --status all --limit 1 --json | jq .total | tee "$EV/total-before.txt"
TAG="[bl-verify] wi10 $(date +%Y%m%d-%H%M%S)"
# FIFO で key を渡した後の pane のシェルの設定（Work Item #6 の hc send の行の代わり）:
hc send "$TT" "export XDG_CONFIG_HOME=$T/xdg XDG_DATA_HOME=$T/data XDG_STATE_HOME=$T/state XDG_CACHE_HOME=$T/cache; cd $T; PS1='%% '; stty size; [ -n \"\$$K\" ] && echo KEY_SET"
```

### E. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| E1 フォームと `issue.create` の初期値 | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `hc keys "$TT" c`、3秒後に `e1-form-defaults` | 本文の領域の中央に「課題の作成 $P」の枠。上から `件名*:`、候補の上段（種別・優先度・担当者の3列）、下段（マイルストーン1つを3列分の幅で）、`開始日:` と `期限日:`、`本文: なし`（Work Item #32 の配置）。種別 `$TYN`、優先度 `$PRN`、担当者の先頭 `自分` が `[x]`。最下行が `文字を入力 … Enter 確認へ  Esc 取消` | 画面のテキスト |
| E2 変更なしの取消 | `hc keys "$TT" esc`、`e2-cancel-unchanged` | 破棄の確認を出さずに閉じる（設定の初期値は変更に数えない）。最下行が課題一覧の案内 | 画面のテキスト |
| E3 件名と Enter | `hc keys "$TT" c`、3秒後に `hc send "$TT" "$TAG 日本語の件名"`、`e3a-summary-enter`、`e3b-confirm-from-enter` | 貼付けの Enter で確認画面「課題の作成の確認」へ進み、送信しない（最下行 `y 送信  n/Esc 入力へ戻る`） | 画面のテキスト。送信しないことは最後の件数で確かめる |
| E4 候補と日付 | `hc keys "$TT" n`、`tab tab tab tab space down space tab`（マイルストーン2つ、開始日へ）、`2 0 2 6 - 1 2 - 1 0` を1文字ずつ `hc keys`、`tab`、同じく `2026-12-20`、`tab`（本文へ）、`e4-form-filled` | マイルストーン2つが `[x]`、`開始日: 2026-12-10`、`期限日: 2026-12-20`。最下行が `e editor で編集` | 画面のテキスト |
| E5 nvim との往復 | `hc keys "$TT" e`、2秒後に `e5a-nvim-open` と `pgrep -fl 'nvim /'`。`hc keys "$TT" i`、`hc send "$TT" "wi10 本文の一行目 日本語"`、`hc send "$TT" "二行目: か゛と絵文字 👍"`、`hc keys "$TT" esc`、`e5b-nvim-typed`。`hc keys "$TT" shift+g d d`（最後の空行を消す）、`hc keys "$TT" shift+z shift+z`、1秒後に `e5c-after-nvim`（間に他のキーを送らない） | e5a: nvim が `bl-body-*.md` を開き、pgrep の引数は `nvim <一時ファイル>` だけ（shell を介さない）。e5c: 追加のキーなしで、罫線、課題一覧、フォームの全体と最下行が出る。`本文: 2行 wi10 本文の一行目 日本語`。件名、日付、選択は E4 のまま | 画面のテキスト、pgrep（一時ファイルのパスは証拠に書いてよい） |
| E6 editor の異常終了 | `hc keys "$TT" e`、`e6a-nvim-reopen`（E5 の本文が入っている）。`hc keys "$TT" o`、`hc send "$TT" "破棄されるはずの行"`、`hc keys "$TT" esc`、`hc keys "$TT" g shift+q`（Ex mode）、`hc send "$TT" cq`、1秒後に `e6b-after-cq` | 本文は E5 の2行のまま（`破棄されるはずの行` を含まない）、件名・日付・選択も同じ。フォームの下の行に `editor（nvim）が失敗しました（exit status: 1）。本文は変えていません` | 画面のテキスト |
| E7 変更ありの取消 | `hc keys "$TT" esc`、`e7a-discard-ask`。`hc keys "$TT" n`、`e7b-discard-no` | e7a: `入力を破棄しますか？ y 破棄して閉じる  n 戻る`、最下行 `y 破棄して閉じる  n/Esc 入力へ戻る`。e7b: 入力が残る | 画面のテキスト |
| E8 確認画面から1回だけ作成 | `hc keys "$TT" enter`、`e8a-confirm`。`hc keys "$TT" y`、続けてすぐ `hc keys "$TT" y enter y`、`e8b-sending`、3秒後に `e8c-result`。`hc keys "$TT" enter`、`e8d-enter-keeps-result`。`hc keys "$TT" esc`、`e8e-esc-closes`。`$R "$EV" view-created "$BL" issue view <作成したキー> --json`。2分以上あけて `$R "$EV" tag-count "$BL" issue list -p "$P" "wi10 $(echo "$TAG" \| awk '{print $3}')" --status all --json` | e8a: プロジェクト、件名、`種別: $TYN  優先度: $PRN  担当者: 自分`、マイルストーン2つ、日付、本文2行、`y で送信`。e8c: `作成しました: <キー>`、課題一覧のタイトルの件数が1つ増え、先頭がその課題（取り直した）。view-created: 件名 `$TAG 日本語の件名`、種別、優先度、担当者が自分（`.assignee.id==.createdUser.id`）、期限日 `2026-12-20`、マイルストーン2つ、本文が nvim で書いた2行（末尾の改行つき）。tag-count の `.total` が 1（重ねた `y` で二重に作られない）。e8d: 送信直後の `Enter` では結果の画面が閉じない（最下行 `Esc 閉じる  Ctrl+C 終了`）。e8e: `Esc` で閉じて課題一覧に戻る | 画面、`jq -e`（Work Item #4 の M1 と同じ形）。開始日は Work Item #4 の節と同じく、チャートが無効なら null（未確認として record に書く） |
| E9 未実施の表示 | 5秒以上あけて `hc keys "$TT" c`、件名 `x`、期限日に `2026-13-40`、`enter`、`y`、3秒後に `e9-not-performed` | Backlog が 400 で拒否。入力を残してフォームへ戻り、下の行に `API エラー: …（HTTP 400）…（書込み: 未実施）`（2行に折り返して切れない）。課題は作られない | 画面のテキスト。最後に総数が `total-before.txt` + 1 |
| E10 `issue.create` の名前の誤りと editor 未設定 | `esc y q` で終了し、`hc send "$TT" "clear; cd $T/work-bad && XDG_CONFIG_HOME=$T/xdg-noeditor $BLT"`、4秒後に `c`、3秒後に `e10a-bad-default`。`tab` を7回（本文へ）、`e`、`e10b-no-editor` | e10a: 種別はどれも `[ ]`、優先度と担当者は初期値。下の行に `入力エラー: issue.create.issueType の "nosuch-blverify" に完全一致する種別がありません`。e10b: `設定エラー: 共通設定に editor がありません`。画面は切り替わらない | 画面のテキスト |
| E11 小さい端末 | `esc esc q` で終了し、`hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `c`、`e11a-small-form`。`hc send "$TT" "小さい端末"`、`e11b-small-confirm`。`n esc`、`e11c-small-discard`。`y q` の後、`stty rows 25 cols 99` で同じく起動して `c`、`e11d-too-small` | e11a〜c: 25行。1行目の左に `<名前> ($P)`、枠、項目、確認画面の全項目と `y で送信`、破棄の確認、最下行の案内が崩れない。e11d: `端末が小さすぎます` の案内だけ（`現在 99x25`） | 画面のテキスト（pane.resize が使えるならそれで縮めてよい） |
| E12 終了後の端末 | `hc keys "$TT" q`、`hc send "$TT" "clear; stty rows <元> cols <元>; echo \"bl exit=\$?\"; echo SHELL_OK; stty -a \| grep -oE -- '-?(icanon\|echo\|isig) ' \| tr -d '\n'; echo"`、`e12-after-q` | `bl exit=0`、`SHELL_OK`、`icanon isig echo` | 画面の最後の数行 |
| E13 自分の nvim 設定と日本語 IME（ユーザー） | ユーザーが自分の端末で、自分の共通設定に `"editor": ["nvim"]` を足して `bl` を起動し、`c` でフォームを開く。件名を日本語 IME で入れ（確定の Enter で確認画面へ進まないこと）、本文を自分の nvim 設定で日本語で書いて保存終了し、確認画面から作成する | 確定の Enter で確認画面へ進まず、確定した文字が件名に入る。nvim から戻った後、追加のキーなしで画面が正しく出る。作成した課題の件名と本文が入力どおり | ユーザーの目視。結果は Root がユーザーに確かめて、基本設計の「確認済みの事実」に書く |
| E14 利用者の端末（ユーザー） | ユーザーが自分の端末で、変更ありの取消、`:cq` での異常終了、小さい端末を試す | 入力が残り、画面が崩れない | ユーザーの目視 |
| E15 改行を含む貼付け | E7 の後、E8 の前（nvim から戻った後。bracketed paste の再有効化の確認を兼ねる）、`shift+t`（件名へ）、`backspace` を2回（件名の末尾 `件名` を消す）、`e15a-before-paste`。`hc send "$TT" "$(printf '貼付け\ny\r\nn\ry')"`、1秒後に `e15b-after-paste`。`hc keys "$TT" n`、`e15c-back-to-form`。件名の末尾の `貼付け y n y` を `backspace` で消して `件名` を入れ直す（`hc send "$TT" "件名"` で確認画面へ進む。E8 はそこから始める） | e15b: 件名が `…日本語の貼付け y n y`（改行が空白になった1行）。改行は Enter として届かず、確認画面へは `hc send` の最後の Enter（貼付けの外）で1回だけ進む。`y` で送信していない（`送信中…` も `作成しました` も出ない）。e15c: 入力へ戻り、件名が残る | 画面のテキスト。`hc send` は bracketed paste が有効な相手には `ESC[200~ … ESC[201~` で包んで送り、その後に Enter（`\r`）を送る（2026-12-03 に `stty raw` と `od -c` で確認）。送信しないことは最後の件数（E8 の1件だけ）でも確かめる。端末の切替の順（bl の開始、editor の前後、終了での `ESC[?2004h`/`ESC[?2004l`）は `script -q <file> $BLT` で記録して `grep -aoE` で見てよい。検索のキーワードへの貼付けは Work Item #9 の Q2 と、改行を含む文字列の `hc send` で確かめる |

終了: `hc keys "$TT" q`。最後に `"$BL" issue list -p "$P" --status all --limit 1 --json | jq .total > "$EV/total-after.txt"` が `total-before.txt` + 1。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`$T` の nvim の shada、swap も消える）。

### 証拠

`*.screen`、`issue-type-json.*`、`priority-json.*`、`milestone-json.*`、`view-created.*`、`tag-count.*`、`total-before.txt`、`total-after.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、作った課題キー、各ケースの期待と観測（初期値、nvim の引数、本文の置換と保持、送信の回数、結果の文、件数）、端末の大きさの変え方、429 の有無、未確認の範囲（E13、結果不明・実施済みの画面、開始日、色）を書く。

### 注意

- 作る課題は E8 の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- 自動テストが担う保証: 確認画面を経ずに送信しない（`tui::state::tests::create_is_not_sent_without_the_confirm_screen`）、送信中に重ねて送信しない・成功で一覧を取り直す（`create_is_not_sent_again_while_sending`）、結果不明と実施済みで送り直しを出さない（`create_result_unknown_or_performed_does_not_offer_resend_and_refreshes_list`、`tui::view::tests::create_result_shows_key_or_write_result_without_resend`）、未実施で入力を保つ（`create_not_performed_returns_to_form_with_input_kept`）、破棄の確認（`cancel_asks_to_discard_only_when_input_changed`）、editor の失敗で本文を保つ（`editor_failure_keeps_body_and_other_input`）、改行を含む貼付けで送信も確認画面への移動もしない（`paste_with_newlines_goes_into_summary_as_one_line_and_is_not_sent`）、検索のキーワードへの貼付け（`paste_goes_into_search_keyword`）、文字入力の欄の外の貼付けを無視（`paste_is_ignored_outside_text_fields`）、`issue.create` の初期値（`create_options_resolve_workdir_defaults_by_exact_name`）、小さい端末（`tui::view::tests::create_form_and_confirm_screen_fit_the_smallest_terminal`）。結果不明と実施済みは実 Backlog では起こさない。

## Work Item #11: 課題の更新

- 担当: U1〜U8 は Agent（Worker が実行し、Root が自分で再実行して照合する）。U9（利用者の端末と自分の nvim 設定）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と、結果の照合は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題 A を1件だけ作る（件名の先頭 `[bl-verify] wi11 <日時>`）。`bl` の更新は U3、U4、U5 の3回だけ、A に対して行う。U6 は Backlog が 400 で拒否する。他の課題とコメントは変更しない。削除はできないので課題は残る。
- 前提: Work Item #10 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`nvim`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに種別、優先度、状態が2つ以上、マイルストーンが2つ以上、完了理由が2つ以上ある。
- 準備、pane、FIFO、`HA`、`$S`、`$TT`、editor の隔離（XDG の4つ）、`hc` の制約（nvim の `ZZ`）、端末の大きさは Work Item #6 と #10 の節と同じ。更新の成功の後に課題一覧の取り直し（検索 API 2回）が出る（詳細の画面にいれば詳細・コメントも）ので、送信どうしは5秒以上あける。429 はそのケースだけ60秒待ってやり直す。フォームを開くたびに課題（`GET /issues/:key`）と候補を取得するが、検索 API ではない。
- フォーム: 課題一覧の画面（対象は選択中の課題）か詳細の画面（対象は開いている課題）で `u`。この節は課題一覧の画面から行う。項目は 件名 → 種別 → 優先度 → 状態 → 完了理由 → 担当者 → マイルストーン → 開始日 → 期限日 → 本文 → 添付 の順に `Tab`。候補の選択位置は開くたびに先頭に戻る。

### 準備

Work Item #10 の節の準備のうち、`$BL`、`$BLT`、`$P`、editor の追加、`mkdir`（`$T/data` など）、pane、FIFO、XDG の4つを向けるシェルの設定を行う（`work-bad`、`xdg-noeditor`、`issue.create` の設定は要らない）。続けて:

```sh
for c in issue-type status milestone; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
for c in priority resolution; do $R "$EV" $c-json "$BL" $c list --json; done
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
ST1=$(v status 0 id); ST2=$(v status 1 id); ST2N=$(v status 1 name)
RS1=$(v resolution 1 id); RS1N=$(v resolution 1 name)
TAG="[bl-verify] wi11 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create-a "$BL" issue create -p "$P" --title "$TAG" --issue-type "$(v issue-type 0 name)" --priority "$(v priority 0 name)" --assignee self --start-date 2026-12-10 --due-date 2026-12-20 --milestone "$(v milestone 0 name)" --milestone "$(v milestone 1 name)" --body "wi11 本文" --json
A=$(jq -r .issueKey "$EV/create-a.stdout")
view() { $R "$EV" "$1" "$BL" issue view "$A" --json; }
FIELDS='{summary,description,issueType:.issueType.id,priority:.priority.id,status:.status.id,resolution:.resolution.id,assignee:.assignee.id,startDate,dueDate,milestone:[.milestone[].id]|sort}'
same() { diff <(jq -S "$FIELDS | $3" "$EV/$1.stdout") <(jq -S "$FIELDS | $3" "$EV/$2.stdout"); }   # same a-0 a-1 'del(.status)'
view a-0
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

A の状態は作成時の既定（`$ST1` の想定。違えば record に書き、U3 では `$ST1` 以外の状態を選ぶ）。A は作ったばかりなので、課題一覧（更新日時の降順）の先頭にある。`u` の前に、選択中（`> `）の行が `$A` であることを画面で確かめる。

### U. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| U1 現在の値のフォーム | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `u1a-list`（先頭が `$A`）。`hc keys "$TT" u`、3秒後に `u1b-form` | 「課題の更新 $A」の枠。`件名*: $TAG`、`開始日: 2026-12-10`、`期限日: 2026-12-20`、`本文: 1行 wi11 本文`。種別・優先度・状態・担当者（`自分`）・マイルストーン2つが `[x]`、完了理由は `[x]` なし。候補は 3列×2段（上段 `種別*`・`優先度*`・`状態*`、下段 `完了理由`・`担当者`・`マイルストーン`。Work Item #32 の配置） | 画面のテキスト（列の幅を超える名前は切れる） |
| U2 変更なし | `hc keys "$TT" enter`、`u2a-no-change`。`hc keys "$TT" esc`、`u2b-closed`。`view a-u2` | u2a: 確認画面へ進まず、下の行に `入力エラー: 変更がありません（送信しません）`。u2b: 破棄の確認なしで閉じる。`updated` が a-0 と同じ | 画面、`[ "$(jq -r .updated a-0.stdout)" = "$(jq -r .updated a-u2.stdout)" ]` |
| U3 1項目だけ（状態） | `hc keys "$TT" u`、3秒後に `tab tab tab`（状態へ）、`j space`（2番目の状態）、`enter`、`u3a-confirm`。`hc keys "$TT" y`、3秒後に `u3b-result`。`esc`。`view a-1` | u3a: 「課題の更新の確認 $A」、変更の行は `状態: <$ST1 の名前> -> $ST2N` の1行だけ。u3b: `更新しました: $A`。a-1: 状態が `$ST2`、他の項目は a-0 と同じ | 画面。`jq -e --argjson s $ST2 '.status.id==$s' a-1.stdout`、`same a-0 a-1 'del(.status)'` が差分なし |
| U4 完了理由の設定 | 5秒あけて `u`、`tab`×4（完了理由へ）、`j space`、`enter`、`u4a-confirm`、`y`、3秒後に `u4b-result`、`esc`。`view a-2` | u4a: `完了理由: なし -> $RS1N` の1行だけ。a-2: 完了理由が `$RS1`、他は a-1 と同じ | `jq -e --argjson r $RS1 '.resolution.id==$r'`、`same a-1 a-2 'del(.resolution)'` |
| U5 6項目の解除 | 5秒あけて `u`、`tab`×4、`j space`（完了理由を外す）、`tab space`（担当者の `自分` を外す）、`tab space j space`（マイルストーン2つを外す）、`tab` と `backspace`×10（開始日）、`tab` と `backspace`×10（期限日）、`tab e`（nvim）、2秒後に `hc keys "$TT" g g d shift+g`、`shift+z shift+z`、1秒後に `u5a-form-cleared`。`enter`、`u5b-confirm`、`y`、3秒後に `u5c-result`、`esc`。`view a-3` | u5a: `本文: なし`、日付が空、一覧の `[x]` は種別・優先度・状態だけ。u5b: `完了理由: $RS1N -> （解除）`、`担当者: … -> （解除）`、`マイルストーン: … -> （解除）`、`開始日: 2026-12-10 -> （解除）`、`期限日: 2026-12-20 -> （解除）`、`本文: 1行 wi11 本文 -> （解除）`（開始日はチャート無効なら a-2 で null なので行が出ない）。a-3: 担当者・完了理由・開始日・期限日が null、マイルストーン `[]`、本文が空。件名・種別・優先度・状態は a-2 と同じ | `jq -e '.assignee==null and .resolution==null and .startDate==null and .dueDate==null and .milestone==[] and ((.description//"")=="")' a-3.stdout`、`same a-2 a-3 '{summary,issueType,priority,status}'` |
| U6 未実施 | 5秒あけて `u`、`tab`×8（期限日へ）、`2026-13-40` を1文字ずつ `hc keys`、`enter y`、3秒後に `u6-not-performed`。`esc y`。`view a-4` | Backlog が 400。フォームに戻り、`期限日: 2026-13-40` が残り、下の行に `API エラー: …（HTTP 400）…（書込み: 未実施）`。a-4 の `updated` が a-3 と同じ | 画面、`updated` の比較 |
| U7 小さい端末 | `q` で終了し、`hc send "$TT" "clear; stty rows 25 cols 100 && $BLT"`、4秒後に `u`、3秒後に `u7a-small-form`。`hc keys "$TT" x enter`、`u7b-small-confirm`。`n esc`、`u7c-small-discard`、`y` | 25行。1行目の左に `<名前> ($P)`、枠のタイトル、件名・日付・本文の行、3列×2段の6つの一覧、最下行の案内。u7b: `件名: … -> …x` と `y で送信`、最下行 `y 送信`。u7c: 破棄の確認。送信しない | 画面（`hc read` の行数が25） |
| U8 終了後の端末 | `stty rows <元> cols <元>` で戻し、`hc send "$TT" "clear; $BLT"`、4秒後に `q`、`hc send "$TT" "echo \"bl exit=\$?\"; echo SHELL_OK; stty -a \| grep -oE -- '-?(icanon\|echo\|isig) ' \| tr -d '\n'; echo"`（`$?` が bl の終了コードになるよう、先頭に他のコマンドを置かない）、`u8-after-q` | `bl exit=0`、`SHELL_OK`、`icanon isig echo` | 画面 |
| U9 利用者の端末（ユーザー） | ユーザーが自分の端末と nvim 設定で、`u` から本文を編集して更新する | 変えた項目だけが変わる | ユーザーの目視 |

最後に `view a-5`、`jq -r .updated` が a-4 と同じ（U7 で送っていない）。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`create-a.*`、`a-*.*`、`*-json.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー A、各ケースの期待と観測（確認画面の行、照合の結果、`updated`）、端末の大きさの変え方、429 の有無、未確認の範囲（開始日、U9、結果不明・実施済みの画面）を書く。

### 注意

- 開始日は Work Item #4 の節の注意と同じ。チャートが無効なら a-0 の `startDate` が null で、U1 の `開始日: 2026-12-10` と U5 の開始日の解除は観測できない。record に「開始日は未確認」と書き、成功扱いにしない。
- 作る課題は A の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- 自動テストが担う保証: 変えた項目だけを送る・成功で一覧を取り直す・送信中に重ねて送らない（`tui::state::tests::update_sends_only_changed_fields_once_and_refreshes_issue`）、成功の後の取り直しが画面で分かれる（`write_success_on_list_screen_refreshes_only_the_list_and_drops_cached_detail`、`write_success_on_detail_screen_refreshes_list_detail_and_comments_of_opened_issue`）、6項目の解除が空の値・未実施で入力を保つ・必須の件名は外せない（`update_clears_six_fields_with_empty_values_and_keeps_input_when_not_performed`）、変更なしで確認画面へ進まない・マイルストーンの順の違いは変更でない（`update_form_without_changes_is_not_confirmed_or_sent`）、取得前に進まない・古い応答を捨てる（`update_form_is_not_confirmed_before_values_arrive_and_drops_old_values`）、日付と完了理由 0 の読み方（`parse_issue_values_takes_dates_and_keeps_resolution_zero`）、確認画面の変更と解除・小さい端末（`tui::view::tests::update_confirm_screen_shows_only_changes_and_clears_and_fits_the_smallest_terminal`）。確認画面を経ずに送らないことと結果不明・実施済みの扱いは、作成と同じ処理（Work Item #10 の節の自動テスト）。

## Work Item #12: コメントの追加と編集、設定ファイルの編集

- 担当: K1〜K11 は Agent（Worker が実行し、Root が自分で再実行して照合する）。K12（日本語 IME と自分の nvim 設定でのコメントの追加と編集、設定ファイルの編集）はユーザー。Agent の確認で K12 を代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と、結果の照合は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題 I を1件だけ作る（件名の先頭 `[bl-verify] wi12 <日時>`）。`bl` の書込みは K1、K2、K3 のコメントの追加（I に対して）と、K4 の、K1 で自分が追加したコメントの本文の編集の4回だけ。他の課題とコメントは変更しない。削除はできないので課題とコメントは残る。設定ファイルの編集は隔離した `$T/xdg/backlog/config.json` だけで行う（利用者の共通設定は読むだけ）。
- 前提: Work Item #10 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`nvim`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに状態が2つ以上、完了理由が2つ以上ある。
- 準備、pane、FIFO、`HA`、`$S`、`$TT`、editor の隔離（XDG の4つ）、`hc` の制約（nvim の `ZZ`、`gQ` の Ex mode）、端末の大きさは Work Item #6 と #10 の節と同じ。書込みの成功の後に課題一覧の取り直し（検索 API 2回）が出る（詳細の画面にいれば詳細・コメントも）ので、送信どうしは5秒以上あける。429 はそのケースだけ60秒待ってやり直す。コメントの追加のフォームを開くたびに課題（`GET /issues/:key`）と候補を取得するが、検索 API ではない。
- 他人のコメントの編集の拒否は実 Backlog では確かめない（Plan の対象外。開発用スペースに他人のコメントを作らない）。自動テストが保証する（「注意」）。
- 操作: 課題一覧の画面（選択中の課題）か詳細の画面（開いている課題）で `a` がコメントの追加。詳細の画面は課題一覧の `Enter` で開き、`Tab` で詳細とコメントを切り替える。項目は 本文 → 状態 → 完了理由 → 担当者 → 添付 の順に `Tab`、本文は `e` で editor。コメントのパネルで `e` が表示中のコメントの本文の編集。フォームとダイアログを開いていないときの `s` が設定ファイルを editor で開く。候補の選択位置は開くたびに先頭に戻る。

### 準備

Work Item #10 の節の準備のうち、`$BL`、`$BLT`、`$P`、editor の追加、`mkdir`（`$T/data` など）、pane、FIFO、XDG の4つを向けるシェルの設定を行う（`work-bad`、`xdg-noeditor`、`issue.create` の設定は要らない）。続けて:

```sh
for c in issue-type status; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
for c in priority resolution; do $R "$EV" $c-json "$BL" $c list --json; done
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
ST1=$(v status 0 id); ST1N=$(v status 0 name); ST2=$(v status 1 id); ST2N=$(v status 1 name)
RS1=$(v resolution 1 id); RS1N=$(v resolution 1 name)
TAG="[bl-verify] wi12 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create-i "$BL" issue create -p "$P" --title "$TAG" --issue-type "$(v issue-type 0 name)" --priority "$(v priority 0 name)" --assignee self --json
I=$(jq -r .issueKey "$EV/create-i.stdout")
jq -e --argjson s "$ST1" '.status.id==$s and .resolution==null and .assignee.id==.createdUser.id' "$EV/create-i.stdout"   # 偽なら record に書き、K2・K3 の候補の位置を読み替える
view() { $R "$EV" "$1" "$BL" issue view "$I" --json; }
cl() { $R "$EV" "$1" "$BL" issue comment list "$I" --order asc --limit 100 --json >/dev/null; jq '.items|length' "$EV/$1.stdout"; }
last() { jq -c '.items[-1]|{content, fields: ([.changeLog[].field]|sort)}' "$EV/$1.stdout"; }
n0=$(cl l0)   # 0
JQ=$(command -v jq)   # K7 で nvim から呼ぶ jq の絶対パス（pane の PATH に頼らない）
$R "$EV" k7-before "$BLT" --profile verify2   # 設定の編集の前: 終了 1、設定エラー（profile がない）
```

`$T` に作業ディレクトリの設定を置き、`project` だけを `$P` にする（`mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"`）。I は作ったばかりなので課題一覧（更新日時の降順）の先頭にある。`a` の前に、選択中（`> `）の行が `$I` であることを画面で確かめる。

### K. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| K1 本文だけの追加（nvim で日本語） | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `k1a-list`（先頭が `$I`）。`hc keys "$TT" a`、3秒後に `k1b-form`。`hc keys "$TT" e`、2秒後に `k1c-nvim` と `pgrep -fl 'nvim /'`。`hc keys "$TT" i`、`hc send "$TT" "wi12 本文だけのコメント 日本語"`、`hc send "$TT" "二行目 か゛と絵文字 👍"`、`hc keys "$TT" esc`、`hc keys "$TT" shift+g d d`（最後の空行を消す）、`hc keys "$TT" shift+z shift+z`、1秒後に `k1d-after-nvim`。`hc keys "$TT" enter`、`k1e-confirm`。`hc keys "$TT" y`、すぐに `hc keys "$TT" y enter y`、`k1f-sending`、3秒後に `k1g-result`。`esc`。`n1=$(cl l1)`、`C1=$(jq '.items[-1].id' "$EV/l1.stdout")` | k1b: 「コメントの追加 $I」の枠、`本文: なし`、状態・完了理由・担当者の3つの一覧で、状態 `$ST1N` と担当者 `自分` が `[x]`、完了理由は `[x]` なし。最下行が `e editor で編集`。k1c: nvim が `bl-body-*.md` を開く（引数は一時ファイルだけ）。k1d: 追加のキーなしで画面が正しく出て `本文: 2行 wi12 本文だけのコメント 日本語`。k1e: 「コメントの追加の確認 $I」、`本文: 2行 …` の1行だけ（変更の行なし）、`y で送信`。k1g: `コメントを追加しました: $I`。件数が `n0+1`（重ねた `y` で二重に追加されない）で、最新1件の本文が nvim で書いた2行（末尾の改行つき）、変更履歴なし | 画面、`[ $n1 = $((n0+1)) ]`、`cmp <(jq -j '.items[-1].content' "$EV/l1.stdout") <(printf 'wi12 本文だけのコメント 日本語\n二行目 か\343\202\233と絵文字 👍\n')`（`か゛` は か + U+309B（単独の濁点）。hc send で入力した文字のまま保存される）、`last l1` の `fields` が `[]` |
| K2 変更つきの追加（`PATCH issue` の1回） | 5秒あけて `a`、3秒後に `e`、`i`、`hc send "$TT" "wi12 変更つき"`、`esc`、`shift+g d d`、`shift+z shift+z`。`tab`（状態）`j space`（`$ST2N`）、`tab`（完了理由）`j space`（`$RS1N`）、`tab`（担当者）`space`（`自分` を外す）、`k2a-form`。`enter`、`k2b-confirm`。`y`、3秒後に `k2c-result`、`esc`。`view i2`、`n2=$(cl l2)` | k2b: `本文: 1行 wi12 変更つき`、`状態: $ST1N -> $ST2N`、`完了理由: なし -> $RS1N`、`担当者: <自分の名前> -> （解除）` の4行。k2c: `コメントを追加しました: $I`。i2: 状態 `$ST2`、完了理由 `$RS1`、担当者 null。件数が `n1+1`（POST が別に出ていない）で、最新1件に本文と `assigner`、`resolution`、`status` の3つの変更履歴が同じ1件にある | 画面。`jq -e --argjson s $ST2 --argjson r $RS1 '.status.id==$s and .resolution.id==$r and .assignee==null' i2.stdout`、`[ $n2 = $((n1+1)) ]`、`last l2` が `{"content":"wi12 変更つき\n","fields":["assigner","resolution","status"]}` |
| K3 変更履歴だけの追加と、その項目の編集の拒否 | 5秒あけて `a`、3秒後に `tab space`（状態を候補の先頭 `$ST1N` に）、`enter`、`k3a-confirm`、`y`、3秒後に `k3b-result`、`esc`。`n3=$(cl l3)`。`hc keys "$TT" enter tab`（詳細の画面を開いてコメントのパネルへ）、2秒後に `k3c-comments`。`hc keys "$TT" e`、`k3d-refused` | k3a: `本文: なし` と `状態: $ST2N -> $ST1N` の2行。件数が `n2+1`、最新1件は本文が空（null か `""`）で `status` の変更履歴1つ。k3c: コメントのパネルに最新の1件（`状態  … → …` の行だけ、タイトル `コメント $n3/$n3`）。k3d: フォームを開かず、最下行に `入力エラー: 本文のない変更履歴だけの項目は編集できません` | 画面。`[ $n3 = $((n2+1)) ]`、`jq -e '.items[-1]\|((.content//"")=="") and ([.changeLog[].field]==["status"])' l3.stdout` |
| K4 自分のコメントの本文の編集 | コメントのパネルで `left left`（`$C1` の本文 `wi12 本文だけのコメント 日本語` を出す。パネルに ID は出ない）、`k4a-c1`。`e`、`k4b-form`。`enter`、`k4c-no-change`。`e`、2秒後に `shift+g o`、`hc send "$TT" "三行目 編集で追加"`、`esc`、`d d`、`shift+z shift+z`、1秒後に `k4d-form-edited`。`enter`、`k4e-confirm`。`y`、すぐに `y enter y`、3秒後に `k4f-result`、`esc`。`$R "$EV" c1-after "$BL" issue comment view "$I" "$C1" --json`、`n4=$(cl l4)` | k4b: 「コメントの編集 $I ID $C1」、`本文: 2行 wi12 本文だけのコメント 日本語`、一覧なし。k4c: 確認画面へ進まず `入力エラー: 変更がありません（送信しません）`。k4e: `本文: 2行 … -> 3行 …`。k4f: `コメントを編集しました: $I`。c1-after の本文が K1 の2行に `三行目 編集で追加\n` を足した3行。件数は `n3` のまま（編集で増えない） | 画面。`cmp <(jq -j .content c1-after.stdout) <(printf 'wi12 本文だけのコメント 日本語\n二行目 か\343\202\233と絵文字 👍\n三行目 編集で追加\n')`、`[ $n4 = $n3 ]` |
| K5 空の本文の拒否 | コメントのパネルで `left left`（`$C1` の本文を出す）、`e`、`e`、2秒後に `g g d shift+g`、`shift+z shift+z`、`k5a-empty-form`。`enter`、`k5b-refused`。`esc`、`k5c-discard`、`y`。`$R "$EV" c1-after-k5 "$BL" issue comment view "$I" "$C1" --json` | k5a: `本文: なし`。k5b: 確認画面へ進まず `入力エラー: 本文が空です（送信しません）`。k5c: 破棄の確認。c1-after-k5 の `content` と `updated` が c1-after と同じ | 画面、`diff <(jq -S '{content,updated}' c1-after.stdout) <(jq -S '{content,updated}' c1-after-k5.stdout)` |
| K6 本文も変更もない追加の拒否 | `view i5`。`a`、3秒後に `enter`、`k6a-refused`。`esc`、`k6b-closed`。`view i6`、`n6=$(cl l6)` | k6a: 確認画面へ進まず `入力エラー: 本文も変更も添付もありません（送信しません）`。k6b: 破棄の確認なしで閉じる。件数は `n4` のまま、i6 の `updated` が i5 と同じ | 画面、`[ $n6 = $n4 ]`、`[ "$(jq -r .updated "$EV/i5.stdout")" = "$(jq -r .updated "$EV/i6.stdout")" ]` |
| K7 設定ファイルの編集（次回の起動から反映） | `k7-before`（準備）が終了 1。bl の主画面（フォームなし）で `hc keys "$TT" s`、2秒後に `k7a-nvim` と `pgrep -fl 'nvim /'`。`hc keys "$TT" g shift+q`（Ex mode）、`hc send "$TT" "%!$JQ '.profiles.verify2 = .profiles.default'"`、`hc send "$TT" "wq"`、1秒後に `k7b-after-nvim`。`jq -e '.profiles.verify2 == .profiles.default' "$T/xdg/backlog/config.json"`。`hc keys "$TT" r`、2秒後に `k7c-still-running`。`q`、`hc send "$TT" "clear; $BLT --profile verify2"`、4秒後に `k7d-next-start`、`q` | k7-before: 標準エラーに `設定エラー:` と `verify2`。k7a: nvim が `$T/xdg/backlog/config.json` を直接開く（pgrep の引数がそのパスだけ。一時ファイルではない）。k7b: 追加のキーなしで画面が正しく出て、最下行に `設定ファイルの変更は次回の起動から反映します`。k7c: 起動中の bl はそのまま動く（取得し直してもエラーなし）。k7d: 編集前は起動できなかった `--profile verify2` で起動し、スペース名とプロジェクト一覧が出る | `.exit`、`.stderr`、画面、pgrep、`jq -e` |
| K8 設定ファイルの editor の異常終了 | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `s`、2秒後に `hc keys "$TT" o`、`hc send "$TT" "壊す行"`、`esc`、`g shift+q`、`hc send "$TT" cq`、1秒後に `k8-after-cq`。`jq -e . "$T/xdg/backlog/config.json"` | 最下行に `editor（nvim）が失敗しました（exit status: 1）`。設定ファイルは JSON のまま（`壊す行` を含まない） | 画面、`jq -e`、`grep -c 壊す行` が 0 |
| K9 小さい端末 | `q` で終了し、`hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `a`、3秒後に `k9a-small-form`。`tab j space enter`、`k9b-small-confirm`。`n esc`、`k9c-small-discard`、`y`。`enter tab`（詳細の画面を開いてコメントへ）、`left`（K2 のコメント）、`e`、`k9d-small-edit-form`、`esc` | 25行。1行目の左に `<名前> ($P)`、枠のタイトル、`本文:` の行、3つの一覧（名前は切れてよい）、最下行の案内。k9b: `状態: … -> …` と `y で送信`、最下行 `y 送信`。k9c: 破棄の確認。k9d: 「コメントの編集 $I ID …」と `本文: 1行 wi12 変更つき`。送信しない | 画面（行数が25）。最後に `n9=$(cl l9)` が `n6` のまま |
| K10 終了後の端末 | `stty rows <元> cols <元>` で戻し、`hc send "$TT" "clear; $BLT"`、4秒後に `q`、`hc send "$TT" "echo \"bl exit=\$?\"; echo SHELL_OK; stty -a \| grep -oE -- '-?(icanon\|echo\|isig) ' \| tr -d '\n'; echo"`、`k10-after-q` | `bl exit=0`、`SHELL_OK`、`icanon isig echo` | 画面 |
| K11 他人のコメント | 実 Backlog では行わない | 他人のコメントでは編集のフォームを開かず、最下行にエラーを出し、送信しない | 自動テスト `tui::state::tests::comment_edit_refuses_others_comments_and_change_log_only_items`。record に「実 Backlog では未確認、自動テストで保証」と書く |
| K12 日本語 IME と自分の nvim 設定（ユーザー） | ユーザーが自分の端末で、自分の共通設定に `"editor": ["nvim"]` を足して `bl` を起動する。`[bl-verify]` の課題で `a` からコメントを日本語で書いて追加し（変更つきも）、コメントのパネルの `e` で自分のコメントの本文を編集する。`s` で設定ファイルを開き、保存して戻る | nvim から戻った後、追加のキーなしで画面が正しく出る。追加と編集の本文が入力どおり。設定ファイルの変更は次回の起動から反映する | ユーザーの目視。結果は Root がユーザーに確かめて、基本設計の「確認済みの事実」に書く |

最後に `view i-end` の `updated` が i6 と同じ（K7〜K9 で課題に書き込んでいない）。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`$T` の設定ファイルの `verify2` も消える）。

### 証拠

`*.screen`、`create-i.*`、`i*.*`、`l*.*`、`c1-after*.*`、`k7-before.*`、`*-json.*`、`pgrep` の出力、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー I とコメント ID `$C1`、各ケースの期待と観測（確認画面の行、件数の推移 `n0`〜`n9`、本文の照合、変更履歴の項目、`updated`）、端末の大きさの変え方、429 の有無、未確認の範囲（K11、K12、結果不明・実施済みの画面）を書く。

### 注意

- 作る課題は I の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- K7 の `k7a-nvim` の画面には、nvim で開いた設定ファイル（`spaceUrl`）が写る。保存の直後に `H=<spaceUrl の host>`（表示しない）として `H="$H" perl -pi -e 's/\Q$ENV{H}\E/<host>/g' "$EV/k7a-nvim.screen"` で伏せ、SKILL.md 手順 4 の確認を通す。
- 変更つきの追加が1回の要求であることは、コメント一覧で本文と変更履歴が同じ1件にあり、件数が1だけ増えることで確かめる（Work Item #5 の節と同じ）。
- 担当者の変更は `自分` を外すことだけで行う（他人を担当者にしない）。
- 自動テストが担う保証: 本文だけの追加は確認画面の `y` で POST が1回・成功で取り直す（`tui::state::tests::comment_add_with_body_only_posts_once_after_the_confirm_screen`）、変更つきは `comment` と変えた項目だけの PATCH が1回・解除は空文字（`comment_add_with_changes_patches_the_issue_once_with_comment_and_changed_fields`）、本文も変更もないと送らない・状態は外せない・値の取得前は進まない（`comment_add_without_body_or_changes_is_not_sent_and_status_cannot_be_cleared`）、他人のコメントと変更履歴だけの項目は開かない・自分の ID が分かる前は開かない（`comment_edit_refuses_others_comments_and_change_log_only_items`）、自分のコメントは確認画面の後に PATCH が1回・空と変更なしは送らない・送信中に重ねて送らない（`comment_edit_patches_own_comment_once_and_refuses_empty_or_unchanged_body`）、確認画面の変更と解除・小さい端末（`tui::view::tests::comment_add_form_and_confirm_screen_show_body_and_changes_and_fit_the_smallest_terminal`）。結果不明と実施済みの扱いは課題の作成と同じ処理（Work Item #10 の節の自動テスト）。

## Work Item #29: 画面の構成（課題一覧と詳細の画面、プロジェクトのポップアップ）

- 担当: L1〜L12 は Agent（Worker が実行し、Root が自分で再実行して照合する）。L13（新しい画面の使い勝手、日本語 IME、truecolor、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と結果の照合は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題 L を1件だけ作る（件名の先頭 `[bl-verify] wi29 <日時>`）。`bl` の書込みは L8 の作成1件（件名の先頭 `[bl-verify] wi29 <日時>`）、L9 の L への更新1回とコメントの追加1回、L10 の L への更新1回とコメントの追加1回と、L10 で自分が追加したコメントの本文の編集1回だけ。他の課題とコメントは変更しない。削除はできないので課題とコメントは残る。
- 前提: Work Item #10 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`nvim`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに状態が2つ以上ある。pane は 100 桁 x 25 行以上（`stty size` で確かめる。足りなければ `HA do pane.resize` で広げる）。
- 準備、pane、FIFO、`HA`、`$S`、`$TT`、editor の隔離（XDG の4つ）、`hc` の制約（nvim の `ZZ`）は Work Item #6 と #10 の節と同じ。課題の検索 API の回数の制限と 429 の扱いも同じ（書込みの成功の後に一覧の取り直しで検索 API 2回。送信どうしは5秒以上あける）。
- 画面: 上端のヘッダーの左に `<名前> (<キー>)`（未選択なら `プロジェクト未選択`）、右端にスペース名（Work Item #44 以降。` bl ` と `（JST）` はない）。課題一覧の画面は一覧だけ、詳細の画面は詳細（上）とコメント（下）。プロジェクトは課題一覧の画面の `Ctrl+P`（`hc keys "$TT" ctrl+p`）でポップアップ。

### 準備

Work Item #10 の節の準備のうち、`$BL`、`$BLT`、`$P`、editor の追加、`mkdir`（`$T/data` など）、pane、FIFO、XDG の4つを向けるシェルの設定を行う（`work-bad`、`xdg-noeditor`、`issue.create` の設定は要らない）。続けて:

```sh
for c in issue-type status; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
$R "$EV" priority-json "$BL" priority list --json
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
ST2N=$(v status 1 name)
TAG="[bl-verify] wi29 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create-l "$BL" issue create -p "$P" --title "$TAG L" --issue-type "$(v issue-type 0 name)" --priority "$(v priority 0 name)" --body "wi29 本文" --json
L=$(jq -r .issueKey "$EV/create-l.stdout")
view() { $R "$EV" "$1" "$BL" issue view "$L" --json; }
cl() { $R "$EV" "$1" "$BL" issue comment list "$L" --order asc --limit 100 --json >/dev/null; jq '.items|length' "$EV/$1.stdout"; }
$R "$EV" list-expected "$BL" issue list -p "$P" --status all --limit 100 --json
jq -r '.items[] | "\(.issueKey) \(.updated)"' "$EV/list-expected.stdout" > "$EV/list-expected.txt"   # 期待の並びと API の更新日時（UTC）
```

L は作ったばかりなので課題一覧（更新日時の降順）の先頭にある。期待の JST の日付は `date -j -u -v+9H -f '%Y-%m-%dT%H:%M:%SZ' <updated> '+%Y-%m-%d'`（Work Item #37 以降、一覧の更新日は日付だけ）。

### L. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| L1 `project` なしの起動はポップアップ | `hc send "$TT" "clear; cd $T && $BLT"`（`$T` に作業ディレクトリの設定はない）、3秒後に `l1-popup` | ヘッダーの左に `プロジェクト未選択`、右端にスペース名（` bl ` と `（JST）` はない）。中央に「プロジェクト」のポップアップ、一番上に `検索: `、`<名前> ($P)` の行、先頭に `> `。最下行 `文字で絞り込み ↑↓選択 Enter開く Esc消す Ctrl+C終了` | 画面のテキスト、`grep -c '（JST）'` と `grep -c ' bl '` が 0 |
| L2 確定で課題一覧 | `hc keys "$TT" enter`、4秒後に `l2-list` | ポップアップが閉じ、ヘッダーの左が `<名前> ($P)`。一覧が本文の領域を全部使い、本文の高さぶんの行（pane の行数 − 5。25 行なら 20 行。総数がそれより少なければその数）が見える（1ページ 100 件のうち見えない行はスクロール。Work Item #43 以降）。詳細とコメントのパネルはない。行の並びは list-expected.txt の先頭からと同じ、先頭が `$L`。更新日の列は JST の日付 `YYYY-MM-DD`（list-expected.txt の UTC を9時間進めた日付。Work Item #37 以降、時刻は出ない）。最下行が ` ↑↓移動 Enter詳細 ←→ページ /検索 Ctrl+Pプロジェクト c作成 u更新 oブラウザ yコピー ?ヘルプ q終了`（Work Item #78 以降） | 画面の行のキーと list-expected.txt、先頭行の更新日と `date` で作った期待 |
| L3 選択の移動では詳細が出ない | `hc keys "$TT" down down down`、2秒後に `l3a-moved`、`hc keys "$TT" up`、2秒後に `l3b-moved` | どちらも一覧の画面のまま（`詳細` と `コメント` の枠がない）で、`> ` が4行目、3行目。最下行にエラーなし | 画面のテキスト。要求が出ないことは自動テスト `tui::state::tests::moving_selection_does_not_fetch_and_enter_fetches_detail_and_comments_once` が保証する |
| L4 `Enter` で詳細の画面 | `hc keys "$TT" enter`、3秒後に `l4a-detail`。`hc keys "$TT" tab`、`l4b-comments-focus`。`hc keys "$TT" shift+tab`、`l4c-detail-focus` | l4a: 「詳細 <3行目のキー>」のパネル（上）と「コメント」のパネル（下）が高さ 2:1 程度（詳細の枠の行数がコメントの約2倍）。最下行が詳細の案内（`Tab切替`、`Esc一覧`）。l4b: コメントの枠がフォーカスの表示、最下行がコメントの案内（`←→前後`）。l4c: 詳細に戻る | 画面のテキスト、枠の行数 |
| L5 `Esc` で同じ位置の一覧 | `hc keys "$TT" esc`、`l5a-back`。`hc keys "$TT" esc`、`l5b-esc-on-list` | l5a: 一覧の画面で `> ` が3行目（L3 の位置）、ページも同じ。l5b: 何も変わらない | 画面のテキスト |
| L6 ページを跨いだ戻り | 総数が101件以上のとき: 5秒あけて `hc keys "$TT" n`、3秒後に `down enter`、3秒後に `l6a-page2-detail`、`esc`、`l6b-page2-back` | l6a: 2ページ目の2行目の課題の詳細。l6b: `ページ 2/N`、`> ` が2行目。`hc keys "$TT" p` で1ページ目に戻す（取得し直さない） | 画面。100件以下なら「未確認（ページが1つ）」と record に書く |
| L7 プロジェクトのポップアップ | `hc keys "$TT" ctrl+p`、`l7a-popup`。`hc keys "$TT" esc`、`l7b-closed`。`hc keys "$TT" ctrl+p enter`、2秒後に `l7c-same-project` | l7a: ポップアップが開き、`> ` が表示中の `<名前> ($P)`。最下行に `Esc消す/閉じる`。l7b: 一覧の画面に戻る（選択位置は同じ）。l7c: 同じプロジェクトの確定で閉じるだけで、タイトルに `取得中` が出ず、選択位置が残る（取得し直さない）。開発用スペースにプロジェクトが2つ以上あれば、`ctrl+p down enter` で別のプロジェクトの一覧に切り替わり、ヘッダーのプロジェクトが変わることも見る（1つなら「未確認」と record に書く） | 画面のテキスト。切替の要求と古い応答の破棄は自動テスト `project_popup_switches_project_or_closes_for_the_shown_one`、`response_for_previous_project_is_discarded_after_switching` が保証する |
| L8 一覧の画面からの作成 | 5秒あけて `hc keys "$TT" c`、3秒後に `hc send "$TT" "$TAG 作成"`（種別と優先度は自動の初期値が入っているので、貼付けの後の Enter で確認画面へ進む。Work Item #122 以降）、`l8a-confirm`、`y`、3秒後に `l8b-result`、`esc`、`l8c-list` | l8b: `作成しました: <キー>`。l8c: 一覧の画面で、先頭が作った課題（取り直した） | 画面。`$R "$EV" view-created "$BL" issue view <キー> --json` の件名が `$TAG 作成` |
| L9 一覧の画面での書込み | `$L` の行を選び（画面から数える）、`l9a-selected`。5秒あけて `u`、3秒後に `backspace`（件名の末尾 `L` を消す）、`hc send "$TT" "L1"`（確認画面へ）、`y`、3秒後に `l9b-updated`、`esc`、`l9c-list`。5秒あけて `$L` の行を選び直し、`a`、3秒後に `e`、`i`、`hc send "$TT" "wi29 一覧から追加"`、`esc`、`shift+g d d`、`shift+z shift+z`、`enter y`、3秒後に `l9d-commented`、`esc`、`l9e-list`。`$L` の行を選んで `enter`、3秒後に `l9f-opened` | l9b: `更新しました: $L`。l9c、l9e: 一覧の画面のまま、取り直した一覧（`$L` の件名が `$TAG L1`）。l9f: 詳細の画面に `$TAG L1` と、コメントの最新1件に `wi29 一覧から追加`（書込みの後に開いたので取り直した内容。古い表示が残らない） | 画面。`view l-9` の件名、`cl c9` の件数が 2（件名の更新の変更履歴と、追加したコメント） |
| L10 詳細の画面での書込み | L9 の詳細の画面のまま、5秒あけて `u`、3秒後に `backspace`、`hc send "$TT" "2"`（件名を `$TAG L2` に）、`y`、3秒後に `l10a-updated`、`esc`、`l10b-detail` | l10b: 詳細の画面のまま、詳細の件名が `$TAG L2`（取り直した）。続けて5秒あけて `a`、本文 `wi29 詳細から追加`（L9 と同じ手順）、`enter y`、3秒後に `esc`、`l10c-detail`: コメントのパネルの最新1件が `wi29 詳細から追加`。続けて `tab`（コメント）、`e`、`e`、`shift+g o`、`hc send "$TT" "編集した行"`、`esc d d shift+z shift+z`、`enter y`、3秒後に `esc`、`l10d-edited`: 最新1件に `編集した行` が足されている。`esc`、`l10e-list`: 一覧の画面に戻り、`$L` の件名が `$TAG L2`（一覧も取り直した）。l10e: `> ` が `$L` の行（選択位置が残る） | 画面。`view l-10` の件名、`cl c10` の件数が 4（L9 の2件と、件名の更新の変更履歴、追加したコメント）、最新1件の本文が `wi29 詳細から追加\n編集した行\n`（Markdown のプロジェクトでは、画面では2行が1行に続けて出る） |
| L11 検索 | 5秒あけて `hc keys "$TT" /`、`hc send "$TT" "wi29"`、4秒後に `l11a-result`。`hc keys "$TT" enter`、3秒後に `l11b-detail`、`esc` | l11a: 一覧の画面で、タイトルに `「wi29」`、L と L8 の課題（目印語 `wi29` の課題）。l11b: 選んだ課題の詳細の画面 | 画面 |
| L12 端末の大きさと終了 | `HA do pane.resize --direction right --pane "$PANE" --px <n>` で 100 桁未満にし（bl の起動中に縮めて広げる）、`l12a-small`（`端末が小さすぎます`、`100x25 以上に広げてください`、`現在 <桁>x<行>`、`q で終了` だけ）。`--direction left` で戻し、`l12b-restored`（元の画面）。`hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\"; echo SHELL_OK; stty -a \| grep -oE -- '-?(icanon\|echo\|isig) ' \| tr -d '\n'; echo"`、`l12c-after-q` | l12c: `bl exit=0`、`SHELL_OK`、`icanon isig echo` | 画面。pane.resize が `that pane isn't on screen` で使えなければ `stty rows 25 cols 99` で起動して確かめ、record に書く。最小の大きさ（`stty rows 25 cols 100` で起動）で一覧の20行（1ページ 100 件の先頭 20 行）、ヘッダー、最下行がすべて出ることも見る（`hc read` は pane の実際の行数を返すので、先頭の25行を見る） |
| L13 利用者の端末（ユーザー） | ユーザーが自分の端末で、新しい画面で課題を探して開き、書き込み、プロジェクトを切り替える。日本語 IME の確定の Enter で検索や確認画面へ進まないこと。truecolor の端末での見た目 | 使いやすく、崩れない | ユーザーの目視。Agent の確認で代替しない |

終了: `hc keys "$TT" q`。最後に `view l-end` の件名が `$TAG L2`、`cl c-end` が 4。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`create-l.*`、`list-expected.*`、`view-*.*`、`l-*.*`、`c*.*`、`*-json.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー L と L8 で作ったキー、各ケースの期待と観測（ヘッダー、一覧の行と JST、詳細とコメントの枠の行数、選択位置とページ、書込みの後の表示）、429 の有無、未確認の範囲（L6 のページ、L7 の別プロジェクト、L13、要求の回数）を書く。

### 注意

- 要求の回数（選択の移動で取得しない、`Enter` で1回ずつ、同じ課題で取り直さない、書込みの後の取り直しの分岐）は画面では数えにくいので、自動テストが保証する: `moving_selection_does_not_fetch_and_enter_fetches_detail_and_comments_once`、`reopening_the_same_issue_does_not_fetch_again`、`esc_returns_to_list_with_selection_and_page_kept`、`write_success_on_list_screen_refreshes_only_the_list_and_drops_cached_detail`、`write_success_on_detail_screen_refreshes_list_detail_and_comments_of_opened_issue`、`startup_opens_project_popup_without_project_and_list_with_project`、描画は `tui::view::tests::list_screen_fits_a_full_page_with_badges_arrows_and_dates_in_the_smallest_terminal`、`project_popup_lists_projects_over_the_list_screen`、`terminal_narrower_than_100_columns_shows_only_the_guide_until_widened`。
- 作る課題は L と L8 の2件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。

## Work Item #30: 課題の詳細のパネル

- 担当: X1〜X5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。X6（truecolor の色、実 Backlog との見た目の近さ、Web 画面で開始日と期限日を入れた課題、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題 X を1件だけ作る（件名の先頭 `[bl-verify] wi30 <日時>`、開始日、期限日、マイルストーンは候補があれば先頭の1つ）。`bl` は GET だけ。他の課題とプロジェクトの設定は変更しない。削除はできないので課題は残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`stty size`）。
- 準備、pane、FIFO、`HA`、`$S`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。
- 詳細のパネルの形（設計書「画面構成（2026-12-03 見直し）」の「詳細のパネル」）: 1行目 `<種別>  <キー>  開始日 <YYYY-MM-DD>  期限日 <YYYY-MM-DD>  <状態>`（色ありではバッジは名前の前後に空白を付けて Backlog の色を背景にする。`NO_COLOR` では `[種別]`、`[状態]`。日付がなければ `-`。収まらない幅では日付を2行目へ回す）、件名、`作成者 <名前>  登録日 <YYYY-MM-DD HH:MM>`、属性の表（2列: `優先度`・`担当者` / `カテゴリー`・`マイルストーン` / `予定時間`・`実績時間` / `完了理由`。空は `-`）、区切り線、本文。更新日時は出ない。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
for c in issue-type status milestone; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
$R "$EV" priority-json "$BL" priority list --json
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
MS=$(v milestone 0 name); case "$MS" in null) MS=;; esac   # 候補がなければマイルストーンなし
TAG="[bl-verify] wi30 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create-x "$BL" issue create -p "$P" --title "$TAG X" --issue-type "$(v issue-type 0 name)" --priority "$(v priority 0 name)" \
  --start-date 2026-12-10 --due-date 2026-12-20 ${MS:+--milestone "$MS"} --body "wi30 本文の一行目" --json
X=$(jq -r .issueKey "$EV/create-x.stdout")
$R "$EV" view-x "$BL" issue view "$X" --json
jq '{issueType: .issueType|{name,color}, status: .status|{name,color}, priority: .priority.name, assignee, category: [.category[]?.name], milestone: [.milestone[]?.name], resolution, estimatedHours, actualHours, startDate, dueDate, created}' "$EV/view-x.stdout" > "$EV/x-api.json"
# 1行目の幅の見積り: スペースで一番長い種別と状態の名前（表示幅は全角 2、半角 1 で数える）
jq -r '[.items[].name] | max_by(length)' "$EV/issue-type-json.stdout" "$EV/status-json.stdout" > "$EV/longest-names.txt"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

X は作ったばかりなので課題一覧（更新日時の降順）の先頭にある。期待の日付は `date -j -u -v+9H -f '%Y-%m-%dT%H:%M:%SZ' <startDate> '+%Y-%m-%d'`、登録日は同じく `'+%Y-%m-%d %H:%M'`。

### X. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| X1 詳細のパネルの形 | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `x1a-list`（先頭行が `$X`）。`hc keys "$TT" enter`、3秒後に `x1b-detail` | 詳細のパネルの1行目が ` <種別>  $X  開始日 <JST>  期限日 <JST>   <状態> `（x-api.json の名前。開始日が null なら `開始日 -`）、2行目が `$TAG X`、3行目が `作成者 <自分の名前>  登録日 <created+9h>`。続く4行の属性の表: `優先度` が x-api.json の priority（Work Item #36 以降、優先度の ID が 2/3/4 なら `↑ <名前>`、`→ <名前>`、`↓ <名前>` の形。それ以外の ID は名前だけ）、`担当者 -`、`カテゴリー` は category（空なら `-`）、`マイルストーン` は `$MS`（なければ `-`）、`予定時間 -`、`実績時間 -`、`完了理由 -`。区切り線の下に `wi30 本文の一行目`（見出しなし）。詳細のパネルに `更新` の文字がない | 画面のテキスト（`sed -n` で詳細のパネルの行を見る） |
| X2 日付が API と一致（JST） | x1b の画面 | 開始日と期限日が x-api.json の `startDate`、`dueDate` を JST に変換した日付（`2026-12-10`、`2026-12-20` の見込み）。登録日が `.created` + 9時間。API の値が `T00:00:00Z` の形か record に書く。開始日が null（チャートが無効などで保存されない）なら画面は `開始日 -` で、record に書く | `date` で作った期待と画面の比較 |
| X3 100 列での1行目 | `stty size` の桁と x1b の1行目。longest-names.txt の名前の表示幅から、1行目の幅（バッジ2つ＋各2の空白、キー、`開始日 YYYY-MM-DD  期限日 YYYY-MM-DD`、区切りの空白）を見積もる | X の種別と状態で、1行目が 1行に収まる（日付が2行目に回らない）。スペースの最長の名前でも 98 桁（100 列のパネルの内側）に収まるかを record に書く。長い名前が実データにないときの回り込みは、自動テスト `tui::view::tests::detail_first_line_moves_dates_to_the_next_line_when_names_are_long` が保証する | 画面と見積り |
| X4 `NO_COLOR` | `hc keys "$TT" q`、`hc send "$TT" "clear; NO_COLOR=1 $BLT"`、4秒後に `enter`、3秒後に `x4-no-color` | 1行目が `[<種別>] $X  開始日 …  期限日 …  [<状態>]`。他の行は X1 と同じ | 画面のテキスト。色の有無は `hc read` で見えないので、バッジの背景色と `NO_COLOR` で色がないことは自動テスト `detail_panel_shows_badges_dates_attributes_then_body`、`badge_uses_backlog_color_and_only_brackets_without_color` が保証する |
| X5 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`x5-after-q` | `bl exit=0` | 画面 |
| X6 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、課題の詳細を開く。Web 画面で開始日と期限日を入れた課題も開く | バッジの色が Backlog の色に近い。バッジの文字は白（truecolor の `#ffffff`）で読める。見た目が実 Backlog の課題の画面に近い。Web 画面で入れた日付が Web 画面と同じ日付で出る | ユーザーの目視。Agent の確認で代替しない。開発用スペースでは Web 画面に開始日の欄がないので、期限日だけで確かめる |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`create-x.*`、`view-x.*`、`x-api.json`、`*-json.*`、`longest-names.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー X、x-api.json の日付と色、各ケースの期待と観測（1行目、属性の表、JST の期待値と画面の値）、100 列の1行目の見積り、429 の有無、未確認の範囲（色、カテゴリーと予定・実績時間と完了理由の値のある表示、Web 画面で入れた日付、X6）を書く。

### 注意

- 作る課題は X の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- 自動テストが担う保証: 日付の整形（`jst_adds_nine_hours_to_api_time`、`jst_date_is_the_date_in_jst`）、バッジの色と `NO_COLOR`（`badge_uses_backlog_color_and_only_brackets_without_color`）、パネルの形と更新日時を出さないこと（`detail_panel_shows_badges_dates_attributes_then_body`）、長い名前での日付の回り込み（`detail_first_line_moves_dates_to_the_next_line_when_names_are_long`）、応答の読み取り（`tui::state::tests::parse_issue_detail_takes_colors_dates_and_attributes`）、無害化（`markdown_project_body_is_formatted`）。

## Work Item #31: コメントのパネル

- 担当: Y1〜Y6 は Agent（Worker が実行し、Root が自分で再実行して照合する）。Y7（色、実 Backlog との見た目の近さ、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と更新、期待値は `bl-cli`（`target/debug/bl-cli`）。`bl-cli` で変えられない発生バージョン・予定時間・実績時間（とカテゴリー）は `scripts/api-issue-extra.sh`（Backlog API の `PATCH /issues/:key` を1回。送れる項目は `categoryId[]`、`versionId[]`、`estimatedHours`、`actualHours` だけ）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題 Y を1件だけ作り（件名の先頭 `[bl-verify] wi31 <日時>`）、Y にだけ `bl-cli issue update` を3回と `api-issue-extra.sh patch` を1回送る（変更履歴だけのコメントが4件できる）。カテゴリーはプロジェクトに候補があるときだけ送る（作らない）。`bl` は GET だけ。他の課題、プロジェクトの設定、カテゴリーとバージョンは変更しない。削除はできないので課題とコメントは残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`stty size`）。先頭のプロジェクトに状態、優先度、種別が2つ以上、マイルストーン（バージョン）が2つ以上、完了理由が1つ以上ある。
- 準備、pane、FIFO、`HA`、`$S`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。
- コメントのパネルの形（設計書「画面構成（2026-12-03 見直し）」の「コメントのパネル」）: タイトルは ` コメント <位置>/<件数> `（位置は古い方から数える。課題キーは出さない）。1行目の見出しは `<作成者>  <YYYY-MM-DD HH:MM>`（JST。コメントの ID と `（JST）` は出さない）。変更履歴は1項目1行で `<項目名>  <変更前> → <変更後>`、空の値は `未設定`、値は API の値のまま。項目名の対応は設計書「画面構成（2026-12-03 見直し）」の「コメントのパネル」のとおり（準備の `names` と同じ）。`詳細` の行の下に本文の行単位の差分（` `、`-`、`+`）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
for c in issue-type status milestone; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
$R "$EV" priority-json "$BL" priority list --json
$R "$EV" resolution-json "$BL" resolution list --json
$R "$EV" category-json .pi/skills/verify-project/scripts/api-issue-extra.sh categories "$P"
"$BL" project list --json | jq --arg p "$P" '.items[] | select(.projectKey==$p) | .chartEnabled' | tee "$EV/chart-enabled.txt"
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
CAT=$(jq -r '.[0].id // empty' "$EV/category-json.stdout")   # 空ならカテゴリーは送らない（未検証に残す）
TAG="[bl-verify] wi31 $(date +%Y%m%d-%H%M%S)"
printf 'wi31 本文の一行目\n二行目\n' > "$T/y-body-1.txt"
printf 'wi31 本文の一行目\n二行目を変更\n三行目\n' > "$T/y-body-2.txt"
$R "$EV" create-y "$BL" issue create -p "$P" --title "$TAG Y" --issue-type "$(v issue-type 0 name)" --priority "$(v priority 0 name)" --body-file "$T/y-body-1.txt" --json
Y=$(jq -r .issueKey "$EV/create-y.stdout")
# 変更履歴 #1: 件名と本文
$R "$EV" u1 "$BL" issue update "$Y" --title "$TAG Y2" --body-file "$T/y-body-2.txt" --json
# 変更履歴 #2: 種別、優先度、状態、担当者、マイルストーン、開始日と期限日（空→値）
$R "$EV" u2 "$BL" issue update "$Y" --issue-type "$(v issue-type 1 name)" --priority "$(v priority 1 name)" --status "$(v status 1 name)" \
  --assignee self --milestone "$(v milestone 0 name)" --start-date 2026-12-10 --due-date 2026-12-31 --json
# 変更履歴 #3: 完了理由（空→値）、開始日と期限日（値→空）
$R "$EV" u3 "$BL" issue update "$Y" --resolution "$(v resolution 0 name)" --clear start-date --clear due-date --json
# 変更履歴 #4: 発生バージョン、予定時間、実績時間（とカテゴリー）
$R "$EV" u4 .pi/skills/verify-project/scripts/api-issue-extra.sh patch "$Y" "versionId[]=$(v milestone 1 id)" estimatedHours=1.5 actualHours=0.5 ${CAT:+"categoryId[]=$CAT"}
jq -e 'has("issueKey")' "$EV/u4.stdout" > /dev/null && echo U4_OK   # helper は課題キーと4項目だけを出す（ユーザー情報は出さない）
$R "$EV" y-comments "$BL" issue comment list "$Y" --order asc --limit 100 --json
jq -c '.items[] | {created, author: .createdUser.name, c: [.changeLog[] | {field, originalValue, newValue}]}' "$EV/y-comments.stdout" > "$EV/y-changes.txt"
# 画面の期待の行（description 以外の変更履歴）。コメントごとに1行のファイル y-expected-<n>.txt
names='{"summary":"件名","description":"詳細","status":"状態","limitDate":"期限日","startDate":"開始日","assigner":"担当者","issueType":"種別","priority":"優先度","milestone":"マイルストーン","component":"カテゴリー","version":"発生バージョン","resolution":"完了理由","estimatedHours":"予定時間","actualHours":"実績時間"}'
n=$(jq '.items | length' "$EV/y-comments.stdout")
for i in $(seq 1 "$n"); do
  jq -r --argjson m "$names" --argjson i $((i-1)) '.items[$i].changeLog[] | select(.field != "description")
    | "\($m[.field] // .field)  \(if (.originalValue // "") == "" then "未設定" else .originalValue end) → \(if (.newValue // "") == "" then "未設定" else .newValue end)"' \
    "$EV/y-comments.stdout" > "$EV/y-expected-$i.txt"
  jq -r --argjson i $((i-1)) '.items[$i].created' "$EV/y-comments.stdout" | xargs -I{} date -j -u -v+9H -f '%Y-%m-%dT%H:%M:%SZ' {} '+%Y-%m-%d %H:%M' > "$EV/y-heading-$i.txt"
done
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

`y-changes.txt` は古い順に4件（#1〜#4）。プロジェクトのチャートが無効（`project list --json` の `chartEnabled` が false）だと、開始日、予定時間、実績時間はエラーなしに保存されず、変更履歴にも出ない（2026-12-04 の初回実行で確認）。そのときは `startDate`、`estimatedHours`、`actualHours` の行がなく、#3 の開始日の解除も記録されない。`chartEnabled` と、どの API の項目名で届いたか（`changeLog[].field`）を record に書く。

### Y. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Y1 最新の変更履歴 | `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `y1a-list`（先頭行が `$Y`）。`hc keys "$TT" enter`、3秒後に `hc keys "$TT" tab`、`y1b-newest` | コメントのパネルのタイトルが ` コメント 4/4 `（`$Y` も `$P` も含まない）。1行目が `<自分の名前>  <y-heading-n.txt>`（`n` は最新。`（JST）` と `ID` がない）。y-expected-n.txt の各行がパネルの行にそのまま出る（`発生バージョン  未設定 → <名前>`。チャートが有効なら `予定時間  未設定 → 1.5`、`実績時間  未設定 → 0.5` も） | 画面のコメントのパネルの行（`grep -n '┌ コメント'` 以降）。`while IFS= read -r l; do grep -qF "│$l" y1b-newest.screen \|\| echo "MISSING $l"; done < y-expected-n.txt` が何も出さない。タイトルの行に `$Y` がない |
| Y2 値→空の `未設定` | `hc keys "$TT" left`、1秒後に `y2-resolution` | #3: `完了理由  未設定 → <完了理由>`、`期限日  2026-12-31 → 未設定`（開始日が保存されていれば `開始日  2026-12-10 → 未設定`）。タイトル ` コメント 3/4 ` | Y1 と同じ照合（y-expected-3.txt） |
| Y3 空→値と日本語の項目名 | `hc keys "$TT" left`、1秒後に `y3-many` | #2: `種別  <種別1> → <種別2>`、`優先度  …`、`状態  <状態1> → <状態2>`、`担当者  未設定 → <自分の名前>`、`マイルストーン  未設定 → <マイルストーン>`、`期限日  未設定 → 2026-12-31`（と `開始日`）。パネルに入らなければ `down` でスクロールして `y3-many-scrolled` | Y1 と同じ照合（y-expected-2.txt。スクロール前後の画面を合わせて） |
| Y4 件名と本文の差分 | `hc keys "$TT" left`、1秒後に `y4-oldest` | #1、タイトル ` コメント 1/4 `。`件名  $TAG Y → $TAG Y2` の行と、`詳細` の行の直後に ` wi31 本文の一行目`、`-二行目`、`+二行目を変更`、`+三行目` の順 | 画面。`詳細` の行番号の次の4行 |
| Y5 最新へ戻る | `hc keys "$TT" shift+n`、1秒後に `y5-newest` | Y1 と同じ #4 の表示と ` コメント 4/4 ` | 画面 |
| Y6 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`y6-after-q` | `bl exit=0` | 画面 |
| Y7 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、変更履歴のある課題のコメントを読む | 項目名が日本語で、見た目が実 Backlog の変更履歴に近い。差分の色（削除が赤、追加が緑） | ユーザーの目視 |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`chart-enabled.txt`、`create-y.*`、`u1.*`〜`u4.*`、`y-comments.*`、`y-changes.txt`、`y-expected-*.txt`、`y-heading-*.txt`、`*-json.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー Y、各変更履歴の `changeLog[].field`（API の項目名が何で届いたか）、各ケースの期待と観測（タイトル、見出し、照合の `MISSING` の有無、差分の行）、429 の有無、未確認の範囲（カテゴリーの候補がなければ `component`、チャートが無効なら `startDate`・`estimatedHours`・`actualHours`、色、Y7）を書く。

### 注意

- 作る課題は Y の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- `api-issue-extra.sh` は API key を `curl -K -`（標準入力）で渡し、argv と証拠に出さない。Y 以外の課題に使わない。カテゴリーやバージョンを作らない。
- 自動テストが担う保証: 見出しの形、タイトルに課題キーがないこと、`コメント <位置>/<件数>`、日本語の項目名と表にない項目、`未設定`、`詳細` の下の差分、無害化（`tui::view::tests::comment_shows_heading_changes_diff_and_body_one_at_a_time`）、差分の行（`tui::state::tests::description_diff_marks_removed_and_added_lines`）。

## Work Item #32: フォームと検索のダイアログ

- 担当: Z1〜Z4 は Agent（Worker が実行し、Root が自分で再実行して照合する）。Z5（日本語 IME: 件名とキーワードの確定の Enter で確認画面や検索が走らないこと）と Z6（最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値と結果の照合は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: Z2 の作成1件（件名の先頭 `[bl-verify] wi32 <日時>`）と、Z3 のその課題への更新1回だけ。他の課題とコメントは変更しない。削除はできないので課題は残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに状態が2つ以上、マイルストーンが1つ以上ある。
- 準備、pane、FIFO、`HA`、`$S`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ（書込みの成功の後に一覧の取り直しで検索 API 2回。送信どうしは5秒以上あける）。
- 端末の大きさ: pane のシェルで `stty rows 25 cols 100` としてから `bl` を起動し、100 列 x 25 行で操作する（`hc read` は pane の実際の行数を返すので、先頭の25行を見る）。終了後に `stty rows <元> cols <元>` で戻す。
- 配置（設計書の「ダイアログとフォーム」）: ダイアログとフォームは本文の領域の幅近くまで広がる。検索は上から キーワード、全プロジェクト、状態・担当者・マイルストーンの3列。作成と更新は上から 件名、候補の 3列×2段（更新は 上段 種別・優先度・状態 / 下段 完了理由・担当者・マイルストーン、作成は 上段 種別・優先度・担当者 / 下段 マイルストーン1つ）、開始日・期限日、本文、添付。`Tab` は見た目の順（上から下、左から右）に移る。
- フォーカスの見分け方: 候補の一覧はフォーカスがあると選択位置の行の先頭に `>` が出る（フォーカスのない一覧には `>` が出ない）。文字入力の項目は最下行の案内が `文字を入力`、本文は `e editor で編集`、候補は `↑↓/jk 候補`。全プロジェクトは `Space` で `[x]` に切り替わることで見る（`hc read` は太字を返さない）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
for c in status milestone; do $R "$EV" $c-json "$BL" $c list -p "$P" --json; done
v() { jq -r ".items[$2].$3" "$EV/$1-json.stdout"; }
ST1N=$(v status 0 name); ST2N=$(v status 1 name); ST2=$(v status 1 id)
jq -r '.items[].name' "$EV/milestone-json.stdout" > "$EV/milestone-names.txt"   # Z3 で画面と照合する
TAG="[bl-verify] wi32 $(date +%Y%m%d-%H%M%S)"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"   # issue.create はない（種別は先頭、優先度は「中」（ID 3）で始まる。Work Item #122 以降）
hc send "$TT" "stty size"   # 元の大きさを record に書く
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"
```

### Z. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Z1 検索の `Tab` の順 | 課題一覧が出たら `hc keys "$TT" /`、2秒後に `z1a-open`。`tab`、`z1b-all`。`space`、`z1c-all-on`。`space`（戻す）。`tab`、`z1d-status`。`tab`、`z1e-assignee`。`tab`、`z1f-milestone`。`tab`、`z1g-keyword`。`shift+tab`、`z1h-back-milestone`。`shift+tab shift+tab shift+tab`、`z1i-back-all`、`space`、`z1j-all-on-again`。`esc`、`z1k-closed` | z1a: ダイアログの幅が本文の領域の近くまで（枠の左右の空きが数桁）、上から `キーワード:`、`全プロジェクト: [ ]`、状態・担当者・マイルストーンの3列。最下行 `文字を入力`。z1b: どの一覧にも `>` がなく、最下行が ` Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 検索 …`（全プロジェクト。Work Item #52 以降）。z1c: `全プロジェクト: [x]`。z1d/e/f: `>` が状態、担当者、マイルストーンの一覧の順に1つだけ出る。z1g: `>` がなく最下行 `文字を入力`（キーワードへ戻る）。z1h: `>` がマイルストーン。z1i/j: `>` がなく、`space` で `全プロジェクト: [x]`。z1k: 閉じて条件は変わらない（タイトルに `全プロジェクト` がない） | 画面のテキスト。`>` の列の位置で一覧を見分ける（`grep -n '││>'`。ダイアログの枠と一覧の枠の直後の `>`）。順は自動テスト `tui::state::tests::tab_follows_the_visible_order_in_search_create_and_update` も保証する |
| Z2 作成のフォームの配置と `Tab`、作成 | 5秒あけて `hc keys "$TT" c`、3秒後に `z2a-form`。`hc send "$TT" "$TAG 作成"`（貼付けの後の Enter で確認画面へ進む）、`z2b-confirm-from-enter`、`n`（入力へ戻る）。`tab`、`z2c-type`。`tab`、`z2d-priority`（種別と優先度は初期値のまま。`space` を押すと外れる）。`tab`、`z2e-assignee`。`tab`、`z2f-milestone`、`space`。`tab`、`2 0 2 6 - 1 2 - 1 0` を1文字ずつ `hc keys`、`tab`、`2 0 2 6 - 1 2 - 2 0` を同じく、`z2g-dates`。`tab`、`z2h-body`。`shift+tab shift+tab shift+tab`、`z2i-back-milestone`。`enter`、`z2j-confirm`。`y`、3秒後に `z2k-result`、`esc`、`z2l-list` | z2a: 枠のタイトル `課題の作成 $P`、上から `件名*:`、候補の上段（` 種別* `、` 優先度* `、` 担当者 ` の3列）、下段（` マイルストーン ` が1つで3列分の幅）、`開始日:` と `期限日:` の1行、`本文: なし`、2行のメッセージ欄。種別の先頭と優先度「中」（ID 3）が `[x]`（Work Item #122 以降）。25行で崩れない。z2b: 確認画面（`y で送信`。まだ送らない）。z2c/d/e: `>` が種別、優先度、担当者の順。z2f: `>` が下段のマイルストーン。z2g: `開始日: 2026-12-10`、`期限日: 2026-12-20`（日付の行に入る）。z2h: 最下行 `e editor で編集`。z2i: `>` がマイルストーン。z2j: 確認画面（`種別: <先頭>  優先度: <ID 3 の名前>`、マイルストーン、`y で送信`）。z2k: `作成しました: <キー>`。z2l: 一覧の先頭がその課題 | 画面のテキスト。作ったキーを `Z` とし、`$R "$EV" view-z0 "$BL" issue view "$Z" --json` の件名が `$TAG 作成`、マイルストーンが先頭の1つ |
| Z3 更新のフォームの配置と `Tab`、更新 | `> ` が `$Z` の行であることを `z3a-selected` で確かめ、5秒あけて `u`、3秒後に `z3b-form`。`tab` ごとに画面を読む: `z3c-type`、`z3d-priority`、`z3e-status`（ここで `j space`。`$ST2N` を選ぶ）、`z3f-resolution`、`z3g-assignee`、`z3h-milestone`、`z3i-start`、`z3j-due`、`z3k-body`。`shift+tab` を4回、`z3l-back-assignee`。`enter`、`z3m-confirm`、`y`、3秒後に `z3n-result`、`esc` | z3b: 枠のタイトル `課題の更新 $Z`。上段のタイトル行に ` 種別* `、` 優先度* `、` 状態* ` が左から、下段に ` 完了理由 `、` 担当者 `、` マイルストーン ` が左から。マイルストーンの一覧に milestone-names.txt の名前が切れずに出る（`[x] <先頭の名前>` を含む）。`開始日:`/`期限日:` の行と `本文:` の行が候補の下。z3c〜z3h: `>` が 種別 → 優先度 → 状態 → 完了理由 → 担当者 → マイルストーン の順に1つだけ出る（上段の左から右、続いて下段の左から右）。z3i/j: `>` がなく最下行 `文字を入力`。z3k: 最下行 `e editor で編集`。z3l: `>` が担当者。z3m: 変更の行は `状態: $ST1N -> $ST2N` の1行だけ。z3n: `更新しました: $Z` | 画面のテキスト。`while IFS= read -r m; do grep -qF "$m" z3b-form.screen \|\| echo "MISSING $m"; done < milestone-names.txt` が何も出さない。`$R "$EV" view-z1 "$BL" issue view "$Z" --json` の `.status.id` が `$ST2` で、件名・マイルストーンは view-z0 と同じ |
| Z4 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\"; stty rows <元> cols <元>"`、`z4-after-q` | `bl exit=0` | 画面 |
| Z5 日本語 IME（ユーザー） | ユーザーが自分の端末で `bl` を起動し、`/` のキーワードと `c` の件名に日本語 IME で文字を変換して確定の Enter を押す | 確定の Enter で検索も確認画面も走らず、確定した文字が入る。次の Enter で1回だけ走る | ユーザーの目視。Agent の確認で代替しない |
| Z6 最終受入（ユーザー） | ユーザーが自分の端末で、検索・作成・更新のダイアログを開き、`Tab` で移る | 広がったダイアログで名前が読め、`Tab` が見た目の順に移る | ユーザーの目視 |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*-json.*`、`milestone-names.txt`、`view-z*.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー Z、端末の大きさの変え方、各ケースの期待と観測（`>` の位置の並び、最下行、マイルストーンの照合の `MISSING` の有無、確認画面の行、照合の結果）、429 の有無、未確認の範囲（開発用スペースのマイルストーンの名前の長さ、Z5、Z6）を書く。

### 注意

- 開発用スペースのマイルストーンの名前が短いと、100 列で読めることは長い名前で確かめられない。そのときは record に名前の表示幅を書き、長い名前は自動テスト `tui::view::tests::update_form_lays_out_lists_in_three_columns_by_two_rows_with_readable_milestone_at_100_columns`（24 桁の日本語名）が保証する。
- 作る課題は Z の1件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- 自動テストが担う保証: `Tab`/`Shift+Tab` の順（`tui::state::tests::tab_follows_the_visible_order_in_search_create_and_update`）、更新のフォームの 3列×2段と 100 列でのマイルストーン名（上記）、作成のフォームの2段目がマイルストーン1つ（`tui::view::tests::create_form_puts_only_the_milestone_on_the_second_row`）、検索の全プロジェクトの条件（`all_projects_search_uses_only_keyword_and_myself`、`all_projects_search_without_keyword_or_myself_is_not_sent`）。

## Work Item #36: 詳細の優先度の矢印

- 担当: A1〜A4 は Agent（Worker が実行し、Root が自分で再実行して照合する）。A5（truecolor の矢印の色が Web 画面に近いこと、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の作成と期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create` で課題を優先度 高（ID 2）・中（ID 3）・低（ID 4）で1件ずつ、最大3件だけ作る（件名の先頭 `[bl-verify] wi36 <日時>`）。`bl` は GET だけ。他の課題とプロジェクトの設定は変更しない。削除はできないので課題は残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`stty size`）。100 桁を超えるときは、pane のシェルで `stty cols 100` としてから `bl` を起動し、100 列で見る。
- 準備、pane、FIFO、`HA`、`$S`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。詳細のパネルの形は Work Item #30 の節と同じ。
- 矢印（設計書「詳細のパネル」）: 属性の表の優先度が、ID 2 は `↑ <名前>`、3 は `→ <名前>`、4 は `↓ <名前>`。名前では判定しない。それ以外の ID や優先度なしは名前だけ。`NO_COLOR` では同じ文字で色なし。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
ITN=$(jq -r '.items[0].name' "$EV/issue-type-json.stdout")
TAG="[bl-verify] wi36 $(date +%Y%m%d-%H%M%S)"
: > "$EV/created.txt"
for id in 2 3 4; do
  name=$(jq -r --argjson id "$id" '.items[] | select(.id == $id) | .name' "$EV/priority-json.stdout")
  if [ -z "$name" ]; then echo "priority id $id: なし（作らない）" >> "$EV/created.txt"; continue; fi
  $R "$EV" create-p$id "$BL" issue create -p "$P" --title "$TAG P$id" --issue-type "$ITN" --priority-id "$id" --body "wi36 優先度 $id" --json
  echo "$id $(jq -r .issueKey "$EV/create-p$id.stdout") $name" >> "$EV/created.txt"   # "<ID> <キー> <名前>"
done
cat "$EV/created.txt"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

作った課題は課題一覧（更新日時の降順）の先頭に並ぶ。同じ秒に作られると順は作った順の逆にならないことがあるので、期待の並びは `$R "$EV" list-expected "$BL" issue list -p "$P" --status all --limit 5 --json` の `.items[].issueKey` から取る。期待の矢印は ID 2 `↑`、3 `→`、4 `↓`。作らなかった ID は record に書き、そのケースは「未確認（スペースに優先度がない）」とする。

### A. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| A1 一覧 | `hc send "$TT" "clear; cd $T/work && stty cols 100 && $BLT"`、4秒後に `a1-list` | 先頭の行が作った課題（作らなかった ID は除く）で、並びが list-expected と同じ。一覧の列は Work Item #37 の節のとおり（#36 では変えていない） | 画面の行のキーと list-expected、created.txt |
| A2 詳細の優先度の矢印 | 作った課題ごとに、一覧で `> ` をその課題の行へ動かし（`hc keys "$TT" down` を画面から数える）、`hc keys "$TT" enter`、3秒後に `a2-p<ID>`、`hc keys "$TT" esc`、2秒後に次へ | 詳細のパネルのタイトルがその課題キーで、属性の表の行が `優先度          ↑ <名前>`（ID 2）、`優先度          → <名前>`（ID 3）、`優先度          ↓ <名前>`（ID 4）。名前は created.txt の名前。同じ行の `担当者` の列は崩れない | `grep -F "優先度          ↑ <名前>" a2-p2.screen` など |
| A3 `NO_COLOR` | `hc keys "$TT" q`、`hc send "$TT" "clear; NO_COLOR=1 $BLT"`、4秒後に A2 と同じ操作で `a3-p<ID>` | A2 と同じ文字（矢印と名前） | 画面のテキスト。色の有無は `hc read` で見えないので、矢印の色と `NO_COLOR` で色がないことは自動テスト `tui::view::tests::priority_arrow_uses_the_priority_id_and_no_color_without_color`、`detail_panel_shows_badges_dates_attributes_then_body` が保証する |
| A4 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`a4-after-q` | `bl exit=0` | 画面 |
| A5 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、優先度 高・中・低の課題の詳細を開く | 矢印の色が Web 画面のダークの表示の矢印の色に近い。名前は通常の色 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`create-p*.*`、`created.txt`、`list-expected.*`、`*-json.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、作った課題キーと優先度の ID と名前、作らなかった ID、各ケースの期待と観測（優先度の行）、429 の有無、未確認の範囲（色、表にない ID の実データ、A5）を書く。

### 注意

- 作る課題は優先度ごとに1件、最大3件だけ。やり直すときは新しい run にし、record に前の run の課題キーを書く。
- 自動テストが担う保証: 矢印と色と `NO_COLOR`、表にない ID と優先度なし（`tui::view::tests::priority_arrow_uses_the_priority_id_and_no_color_without_color`）、詳細の表の `→ 中` の形と矢印のセルだけの色、表にない ID で名前だけ（`detail_panel_shows_badges_dates_attributes_then_body`）、応答の優先度の ID（`tui::state::tests::parse_issue_detail_takes_colors_dates_and_attributes`）。

## Work Item #37: 課題一覧の列（種別と状態のバッジ、キーの幅、件名の `…`、優先度の矢印）

- 担当: R1〜R5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。R6（truecolor のバッジがセルの幅いっぱいに塗られ名前が中央にあること、色が Web 画面に近いこと、選択行の反転でバッジが読めること、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: なし。開発用スペースに残っている `[bl-verify] wi37` の課題（優先度 高・中・低。Work Item #36 の節の準備と同じ形で作った課題）を使う。`"$BL" issue list -p "$P" --status all wi37 --json` の `total` が 0 のときだけ、Work Item #36 の節の準備で `TAG="[bl-verify] wi37 $(date +%Y%m%d-%H%M%S)"`、本文 `wi37 優先度 $id` として優先度ごとに1件、最大3件だけ作る（他の課題とプロジェクトの設定は変更しない。削除はできないので課題は残る）。`bl` は GET だけ。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`hc get "$TT" | jq .cols,.rows`）。R1〜R3 は pane のシェルで `stty rows 25 cols 100` としてから `bl` を起動し、100×25 で見る（pane が 25 行より高いと一覧に見える行が 20 より増え、R1 の並びの照合が合わなくなるため。Work Item #43 以降）。R4 は pane の実際の幅（`hc get "$TT" | jq .cols`、100 より広いこと）で起動する。`stty cols` は pane の実際の幅より広げない（端末が折り返して画面が崩れる）。pane が 100 桁しかないときは `HA do pane.resize --pane "$PANE" --direction left --px <px>` で広げる（pane が画面に出ていないと `that pane isn't on screen` で失敗する。そのときは別の pane の配置で試し、広げられなければ R4 を「未確認（pane を広げられない）」と record に書く）。
- 準備、pane、FIFO、`HA`、`$S`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。
- 一覧の列（設計書「画面構成」の課題一覧の画面）: 見出しは `種別  キー  件名  担当者  状態  優先度  更新日`。幅は 選択の記号 2、種別 10、キー 可変、件名 残り、担当者 10、状態 10、優先度 6、更新日 10、列の間 1 ずつ（6）。キーの列は表示中のページで一番長いキーの幅（4 桁以上）で、上限は件名に 25 桁残る幅（100 列で 19 桁）。件名はセルに入らなければ末尾が `…`（表示幅で数える。全角は2桁）。種別と状態は、色ありでは名前を前後の空白なしで中央に置き（セルの塗りは `hc read` では見えない）、`NO_COLOR` では `[名前]` を左に寄せる。セルより長い名前は切れる（`…` は件名だけ）。優先度は ID 2 `↑`、3 `→`、4 `↓` の矢印だけを列の中央（6 桁のセルの左に 2 桁）に置く（それ以外は名前を左寄せ）。更新日は JST の日付 `YYYY-MM-DD` だけ。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
L=$PWD/.pi/skills/verify-project/scripts/list-rows.sh
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
$R "$EV" wi37-expected "$BL" issue list -p "$P" --status all wi37 --json
jq -r '.total' "$EV/wi37-expected.stdout"   # 0 なら上の「書込み」のとおり作る
$R "$EV" list-expected "$BL" issue list -p "$P" --status all --limit 100 --json   # 一覧の1ページ目（100件）の期待
W=$(hc get "$TT" | jq -r .cols)   # R4 の幅
```

`list-rows.sh <list-json> <桁> <color|no-color>` は、一覧の JSON（1ページ目の 100 件）から、その幅での行の期待を作る。キーの幅はページ全体（JSON の全件）の一番長いキーで決め、行の期待は 25 行の端末で見える先頭 20 件だけを作る。1行目は `key_width <キーの幅> summary_width <件名の幅>`、続けて1課題1行で `<キー><TAB><ellipsis|full><TAB><grep -E の正規表現>`。正規表現は `<種別> +<キー> +<件名（入らなければ末尾 …）> +<担当者（あれば）> +<状態> +<矢印> +<更新日 JST>` の順。`ellipsis` は件名の末尾が `…` になる行。表示幅の数え方は全角の主な範囲を2桁とする近似なので、合わない文字が件名にあれば record に書く。

照合は次の形（`<case>` と `<桁>`、`<mode>` はケースごと）:

```sh
$L "$EV/list-expected.stdout" <桁> <mode> > "$EV/<case>-expected.txt"; head -1 "$EV/<case>-expected.txt"
tail -n +2 "$EV/<case>-expected.txt" | while IFS="$(printf '\t')" read -r key kind re; do
  grep -qE "$re" "$EV/<case>.screen" && echo "OK $key $kind" || echo "MISMATCH $key"; done
```

### R. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| R1 一覧の見出しと並び | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `r1-list` | 見出しの行が `種別  キー  件名  担当者  状態  優先度  更新日` の順（列の間は空白）。先頭の20件（1ページ 100 件のうち 25 行で見える行。総数が20未満ならその数）とヘッダー、最下行がすべて見える。並びが list-expected の先頭 20 件と同じ。画面に更新日時の時刻がない | `grep -E '種別 +キー +件名 +担当者 +状態 +優先度 +更新日' r1-list.screen`。`diff <(grep -oE "$P-[0-9]+" "$EV/r1-list.screen") <(jq -r '.items[:20][].issueKey' "$EV/list-expected.stdout")` が差分なし。`grep -cE '[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}'` が 0 |
| R2 行の列（100 列） | r1 の画面。`<case>`=`r1-list`、`<桁>`=100、`<mode>`=`color` で照合（期待のファイルは `r2-expected.txt` にする） | すべての行が `OK`。`[bl-verify] wi37` の課題の行に種別、キー（切れずに全部）、件名、状態、矢印（ID 2 `↑`、3 `→`、4 `↓`）、更新日が左からこの順で並ぶ（担当者なし）。`key_width` がページで一番長いキーの幅、`summary_width` が 25 以上。件名が `summary_width` に入らない課題があれば、その行（`ellipsis`）の件名の末尾が `…` | 照合の出力。`ellipsis` の行がなければ、件名の `…` は「未確認（ページに長い件名がない）」と record に書き、自動テストに任せる |
| R3 `NO_COLOR` | `hc keys "$TT" q`、`hc send "$TT" "clear; stty rows 25 cols 100 && NO_COLOR=1 $BLT"`、4秒後に `r3-no-color`。`<桁>`=100、`<mode>`=`no-color` で照合 | すべての行が `OK`。種別と状態が `[<種別>]`、`[<状態>]`（10 桁に入らない名前は切れる）で左寄せ。キー、件名、矢印、更新日は R2 と同じ文字 | 照合の出力。色の有無は `hc read` で見えないので、自動テストが保証する |
| R4 広い端末 | `hc keys "$TT" q`、`hc send "$TT" "clear; stty cols $W && $BLT"`、4秒後に `r4-wide`。`<桁>`=`$W`、`<mode>`=`color` で照合 | すべての行が `OK`。`summary_width` が R2 より `$W - 100` 桁広い（キーの幅は同じ）。R2 で `ellipsis` だった件名が、入る幅なら末尾まで出る | 照合の出力と `head -1` の比較 |
| R5 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`r5-after-q` | `bl exit=0` | 画面 |
| R6 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、課題一覧を見る。選択を動かす | 種別と状態のバッジがセルの幅いっぱいに Backlog の色で塗られ、名前が中央にある。優先度の矢印の色が Web 画面に近い。選択行の反転でもバッジが読める | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*-expected.txt`、`list-expected.*`、`wi37-expected.*`、作ったときは `create-p*.*` と `created.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、使った `[bl-verify] wi37` の課題キー（作ったときは優先度の ID と名前）、各ケースの `key_width` と `summary_width`、照合の結果、`ellipsis` の行、429 の有無、未確認の範囲（色と塗り、中央寄せ、選択行の反転、長いキー・長い種別の名前の実データでの切れ方、R6）を書く。

### 注意

- 開発用スペースに長いキー（上限 19 桁を超える）や 10 桁を超える種別・状態の名前がなければ、それらの切れ方は実データでは確かめられない。record に「未確認（実データにない）」と書き、自動テストに任せる。
- 自動テストが担う保証: 応答の読み取り（`tui::state::tests::parse_issues_takes_type_status_colors_and_priority`）、見出しと列の順、キーの幅、バッジの全幅の塗りと白い文字、矢印の色、日付だけの更新日、`NO_COLOR` で `[名前]` と色なし、1ページ 100 件のうち 20 行が 100×25 に見えること（`tui::view::tests::list_screen_fits_a_full_page_with_badges_arrows_and_dates_in_the_smallest_terminal`）、バッジの中央（空きが奇数なら右が1桁多い）と長い名前が左から出て切れること、`NO_COLOR` の左寄せ（`list_badges_fill_the_cell_and_center_the_name_or_cut_a_long_name`）、キーの幅（短い、長い、上限で切れる）、件名の `…`、100 列で件名 25 桁以上、140 列で件名が長くなる（`list_key_column_fits_the_longest_key_on_the_page_up_to_leaving_25_columns_for_the_summary`）、表示幅での `…`（`ellipsis_cuts_by_display_width_and_ends_with_an_ellipsis`）、矢印と色（`priority_arrow_uses_the_priority_id_and_no_color_without_color`）、詳細のパネルのバッジ（`badge_uses_backlog_color_and_only_brackets_without_color`。変えていない）。

## Work Item #42: 課題一覧の右端の2列の切替

- 担当: C1〜C7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。C8（最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）の `issue list --json`。実 Backlog の `default` profile。
- 書込み: なし。`bl` は GET だけ。開発用スペースに残っている `[bl-verify] wi37` の課題をそのまま使う（ないときは Work Item #37 の節の「書込み」のとおり作る）。プロジェクトの設定（カテゴリーやマイルストーンの作成）と既存の課題の値は変更しない。1ページ目の課題にカテゴリー、マイルストーン、開始日、期限日が1つもなければ、その組では空欄の確認だけになり、値がある行は「未確認（実データにない）」と record に書く（自動テストに任せる）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`hc get "$TT" | jq .cols,.rows`）。pane のシェルで `stty cols 100` としてから `bl` を起動し、100 列で見る。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。照合の形と `list-rows.sh` は Work Item #37 の節と同じ。課題の検索 API の回数の制限と 429 の扱いも同じ。
- 列の組（設計書「画面構成」の課題一覧の画面）: 右端の2列（優先度と更新日の位置）は課題一覧の画面で `]` を押すと次、`[` で前の組に変わる。組 1 `優先度  更新日`（起動時。6、10 桁）、組 2 `カテゴリー  マイルストーン`（10、14 桁。名前を `, ` でつなぐ）、組 3 `開始日  期限日`（10、10 桁。JST の日付だけ）、組 4 `登録者  登録日`（10、10 桁。登録日は JST の日付だけ）。空の値は空欄。他の列は変わらず、キーと件名の幅は Work Item #37 と同じ規則（件名に 25 桁残す）で、右端の2列の幅の分だけ変わる。`]` `[` は取得しない。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
L=$PWD/.pi/skills/verify-project/scripts/list-rows.sh
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
$R "$EV" wi37-expected "$BL" issue list -p "$P" --status all wi37 --json
jq -r '.total' "$EV/wi37-expected.stdout"   # 0 なら Work Item #37 の節の「書込み」のとおり作る
$R "$EV" list-expected "$BL" issue list -p "$P" --status all --limit 100 --json   # 一覧の1ページ目（100件）の期待
# 1ページ目に値がある件数（0 の項目は空欄の確認だけになる）
jq -r '[.items[:20][]] | "category \(map(select((.category // []) != [])) | length) milestone \(map(select((.milestone // []) != [])) | length) startDate \(map(select(.startDate != null)) | length) dueDate \(map(select(.dueDate != null)) | length)"' "$EV/list-expected.stdout" | tee "$EV/values.txt"
```

`list-rows.sh <list-json> <桁> <color|no-color> <組>` の4番目の引数で、右端の2列の期待を組ごとに作る（省略時は組 1）。右端の値が空の列は正規表現に入れない（空欄は見出しと値のある行で確かめる）。照合は Work Item #37 の節と同じ形で、`<case>`、`<桁>`=100、`<mode>`=`color` と組を渡す:

```sh
$L "$EV/list-expected.stdout" 100 color <組> > "$EV/<case>-expected.txt"; head -1 "$EV/<case>-expected.txt"
tail -n +2 "$EV/<case>-expected.txt" | while IFS="$(printf '\t')" read -r key kind re; do
  grep -qE "$re" "$EV/<case>.screen" && echo "OK $key $kind" || echo "MISMATCH $key"; done
```

### C. 操作と期待結果

見出しの確かめ方: `grep -cE '<見出しの正規表現>' "$EV/<case>.screen"` が 1。組 1 は `種別 +キー +件名 +担当者 +状態 +優先度 +更新日`、組 2 は `種別 +キー +件名 +担当者 +状態 +カテゴリー +マイルストーン`、組 3 は `種別 +キー +件名 +担当者 +状態 +開始日 +期限日`、組 4 は `種別 +キー +件名 +担当者 +状態 +登録者 +登録日`。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| C1 起動時は組 1 | `hc send "$TT" "clear; cd $T/work && stty cols 100 && $BLT"`、4秒後に `c1-set1` | 見出しが組 1。全行が組 1 の照合で `OK`（Work Item #37 の R2 と同じ） | 見出しの grep、`list-rows.sh ... 1` の照合 |
| C2 `]` で組 2 | `hc keys "$TT" ]`、1秒後に `c2-set2` | 見出しが組 2（`カテゴリー マイルストーン`）。全行が組 2 の照合で `OK`（カテゴリーとマイルストーンの名前を `, ` でつないだもの。空は空欄）。キーと件名の列の並びは同じで、件名の幅が組 1 より 8 桁狭い（`summary_width` の差。キーの上限に当たればキーが切れる）。タイトルに `取得中` が出ない | 見出しの grep、照合、`head -1` の比較、`grep -c 取得中` が 0 |
| C3 `]` で組 3 | `hc keys "$TT" ]`、1秒後に `c3-set3` | 見出しが組 3（`開始日 期限日`）。全行が組 3 の照合で `OK`（JST の日付 `YYYY-MM-DD`。空は空欄） | 見出しの grep、照合 |
| C4 `]` で組 4 | `hc keys "$TT" ]`、1秒後に `c4-set4` | 見出しが組 4（`登録者 登録日`）。全行が組 4 の照合で `OK`（登録者の名前と JST の登録日） | 見出しの grep、照合 |
| C5 `]` で組 1 へ巡回、`[` で逆 | `hc keys "$TT" ]`、1秒後に `c5a-wrap`。`hc keys "$TT" [`、1秒後に `c5b-back4`。`hc keys "$TT" [ [ [`、1秒後に `c5c-back1` | c5a: 組 1 の見出し。c5b: 組 4 の見出し。c5c: 組 1 の見出し（4 → 3 → 2 → 1）。各画面の行は c1、c4 と同じ照合で `OK` | 見出しの grep。c5b は組 4、c5a と c5c は組 1 の照合 |
| C6 組の保持と他のキー | `hc keys "$TT" ]`（組 2）。5秒あけて `hc keys "$TT" r`、3秒後に `c6a-refreshed`。総数が 101 件以上なら `hc keys "$TT" n`、3秒後に `c6b-next`、`hc keys "$TT" p`、1秒後に `c6c-prev`。続けて `hc keys "$TT" enter`、3秒後に `hc keys "$TT" ]`、`hc keys "$TT" esc`、1秒後に `c6d-after-detail` | c6a: 再取得の後も組 2 の見出し。c6b: 2ページ目でも組 2 の見出し。c6c: 1ページ目に戻って組 2。c6d: 詳細の画面で押した `]` は効かず、一覧に戻ると組 2 のまま | 見出しの grep。総数が 100 件以下なら c6b、c6c は「未確認（ページが1つ）」と record に書く |
| C7 終了と起動し直し | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`c7a-after-q`。`hc send "$TT" "clear; stty cols 100 && $BLT"`、4秒後に `c7b-restart`、`hc keys "$TT" q` | c7a: `bl exit=0`。c7b: 起動し直すと組 1 の見出し（保存しない） | 画面、見出しの grep |
| C8 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、課題一覧で `]` `[` を押す | 右端の2列が組のとおりに変わり、読める | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*-expected.txt`、`list-expected.*`、`wi37-expected.*`、`values.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、各ケースの見出しと照合の結果、組ごとの `key_width` と `summary_width`、`values.txt`（値がある件数）、値があって確かめた行の課題キー、429 の有無、未確認の範囲（値が実データにない組の値のある行、2ページ目、C8）を書く。

### 注意

- 検索のダイアログとプロジェクトの切替での組の保持は、自動テストが担う（実操作は再取得とページの移動、詳細の画面から戻ることだけ）。
- 自動テストが担う保証: `]` で 1 → 2 → 3 → 4 → 1、`[` で逆、課題一覧のフォーカス以外（ポップアップ、詳細、コメント、検索のダイアログの入力）では組が変わらない、取得しない、ページの移動、再取得、検索、プロジェクトの切替で組を保つ（`tui::state::tests::list_columns_cycle_with_brackets_only_on_the_issue_list_and_stay_across_reloads`）、応答の読み取り（複数のカテゴリーとマイルストーン、日付、登録者、値がないときの空）（`tui::state::tests::parse_issues_takes_categories_milestones_dates_and_created_user_or_leaves_them_empty`）、組ごとの見出しと値（`, ` でつなぐ、JST の日付、制御文字の無害化、空欄）とキーと件名の幅の規則（`tui::view::tests::list_right_columns_switch_headers_and_values_and_keep_the_key_and_summary_rule`）。組 1 の列は Work Item #37 の節の自動テストのまま。

## Work Item #43: 課題一覧の1ページ 100 件とスクロール

- 担当: H1〜H9 は Agent（Worker が実行し、Root が自分で再実行して照合する）。H10（利用者の端末での使い勝手、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）の `issue list --status all --limit 100 --json`。実 Backlog の `default` profile。
- 書込み: なし。`bl` は GET だけ。課題を作らない（2ページ目に要る 101 件を検証のために作らない）。総数が 100 件以下なら H8 は「未確認（ページが1つ）」と record に書く。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`hc get "$TT" | jq .cols,.rows`）。pane のシェルで `stty rows 25 cols 100` としてから `bl` を起動し、100×25（一覧に 20 行）で見る。pane の実際の幅（`hc get "$TT" | jq .cols`）は `HA do pane.resize` で 100 にそろえてから起動する（pane が 100 より広いと `stty cols 100` の画面が折り返して崩れ、照合が合わない）。1ページ目の課題が 41 件以上あると、`PageDown` と `J` が先頭の制限に当たらずに動く（少なければ下の式のとおり端で止まる）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT` は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。H1〜H7 は取得しない（起動時の取得だけ）。
- 一覧（設計書「画面構成」の課題一覧の画面）: 1ページ 100 件。タイトルは `課題 $P  ページ 1/N（M件）`（N は M ÷ 100 の切上げ）。本文の高さぶん（25 行で 20 行）の行が見え、選択に合わせてスクロールする。選択が見えている間は表示の先頭を動かさない。`PageDown`/`J` は選択と先頭を見えている行数（20）ぶん下、`PageUp`/`K` は上、`Home`/`g` はページの先頭、`End`/`G` は末尾。ページの最後の行で `↓` は止まり、取得しない。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
$R "$EV" list-expected "$BL" issue list -p "$P" --status all --limit 100 --json   # 1ページ目（100件）の期待
M=$(jq .total "$EV/list-expected.stdout"); MP=$(jq '.items|length' "$EV/list-expected.stdout")
LAST=$((MP - 1)); MAXTOP=$((MP > 20 ? MP - 20 : 0)); N=$(( (M + 99) / 100 ))
echo "M=$M MP=$MP LAST=$LAST MAXTOP=$MAXTOP N=$N" | tee "$EV/counts.txt"
# 画面の一覧の行（4〜23行目）のキーと、`> ` の行のキーを、期待（先頭 TOP、選択 SEL）と比べる。
win() {   # win <case> <TOP> <SEL>
  sed -n 4,23p "$EV/$1.screen" | awk '{print $3}' > "$EV/$1-keys.txt"
  jq -r --argjson t "$2" '.items[$t:$t+20][].issueKey' "$EV/list-expected.stdout" | diff - "$EV/$1-keys.txt" > "$EV/$1-keys.diff" \
    && echo "window OK top=$2" || echo "window MISMATCH top=$2"
  sel=$(sed -n 4,23p "$EV/$1.screen" | grep -E '^│>' | awk '{print $3}')
  want=$(jq -r --argjson s "$3" '.items[$s].issueKey' "$EV/list-expected.stdout")
  [ "$sel" = "$want" ] && echo "selected OK $sel" || echo "selected MISMATCH screen=$sel want=$want"
}
```

`win` は行の3番目の語をキーとして読む（`│`、種別、キーの順。種別の名前に空白があると合わない。そのときは record に書き、画面を目で照合する）。`MP` は1ページ目の件数（100 件か、総数が少なければその数）。下の SEL と TOP は、`MP` から計算した選択の位置と表示の先頭（0 始まり）。

### H. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| H1 起動とページ数 | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `h1-start` | タイトルが `ページ 1/$N（$M件）`。一覧に 20 行（`MP` < 20 ならその数）が見え、先頭から list-expected と同じ並び。SEL 0、TOP 0。最下行がキーの案内 | `grep -F "ページ 1/$N（$M件）"`、`win h1-start 0 0` |
| H2 `↓` でスクロール | `hc keys "$TT"` に `down` を25回、1秒後に `h2-down` | 選択が見えている最後の行を越えると、選択が最下行に来るように1行ずつ動く。SEL 25、TOP 6（`> ` が 23 行目） | `win h2-down 6 25` |
| H3 上に戻しても跳ねない | `hc keys "$TT"` に `up` を19回、1秒後に `h3-up` | 選択が見えている間は先頭が動かない。SEL 6、TOP 6（`> ` が一覧の1行目） | `win h3-up 6 6` |
| H4 `PageDown`、`J` | `hc keys "$TT" pagedown`、1秒後に `h4a-pgdn`。`hc keys "$TT" shift+j`、1秒後に `h4b-shift-j` | h4a: SEL `min(26, LAST)`、TOP `min(26, MAXTOP)`。h4b: SEL `min(46, LAST)`、TOP `min(46, MAXTOP)`（選択が見えなければ、選択が最下行に来る先頭） | `win h4a-pgdn <TOP> <SEL>`、`win h4b-shift-j <TOP> <SEL>`（値は counts.txt から計算して record に書く） |
| H5 `End`、`Home`、`G`、`g` | `hc keys "$TT" end`、1秒後に `h5a-end`。`hc keys "$TT" home`、`h5b-home`。`hc keys "$TT" shift+g`（`G`。`hc keys "$TT" G` は小文字の `g` として届くので使わない）、`h5c-shift-g`。`hc keys "$TT" g`、`h5d-g` | h5a、h5c: SEL `LAST`、TOP `MAXTOP`（`> ` が最下行）。h5b、h5d: SEL 0、TOP 0 | `win` |
| H6 `PageUp`、`K` | `hc keys "$TT" end`、続けて `hc keys "$TT" pageup`、1秒後に `h6a-pgup`。`hc keys "$TT" shift+k`、1秒後に `h6b-shift-k` | h6a: SEL `max(LAST-20, 0)`、TOP `max(MAXTOP-20, 0)`。h6b: SEL `max(LAST-40, 0)`、TOP `max(MAXTOP-40, 0)`（選択が先頭より上なら先頭は選択の位置） | `win` |
| H7 最後の行で `↓` | `hc keys "$TT" end`、`hc keys "$TT" down down down`、すぐに `h7a-last-down`、2秒後に `h7b-after` | どちらも SEL `LAST`、TOP `MAXTOP`。タイトルに `取得中` が出ず、`ページ 1/$N` のまま | `win`、`grep -c 取得中` が 0 |
| H8 2ページ目 | 総数 `M` が 101 以上のときだけ。期待 `$R "$EV" page2-expected "$BL" issue list -p "$P" --status all --offset 100 --limit 100 --json`。5秒あけて `hc keys "$TT" home down down`（SEL 2）、`hc keys "$TT" n`、3秒後に `h8a-page2`。`hc keys "$TT" p`、すぐに `h8b-back` | h8a: タイトルが `ページ 2/$N`、一覧の先頭から page2-expected の並び（`> ` が1行目）。h8b: `取得中` を経ずに `ページ 1/$N`、SEL 2、TOP 0 | h8a は `win` の jq を page2-expected に替えて照合。h8b は `win h8b-back 0 2`。`M` が 100 以下なら「未確認（ページが1つ）」と record に書く |
| H9 終了 | `hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`h9-after-q` | `bl exit=0` | 画面 |
| H10 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、課題一覧でスクロールと `PageDown` などのキーを使う | 選択と表示が自然に動き、跳ねない | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*-keys.txt`、`*-keys.diff`、`list-expected.*`、`counts.txt`、`page2-expected.*`（H8 を行ったとき）、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`counts.txt`、各ケースの期待の SEL と TOP と `win` の結果、タイトル、429 の有無、未確認の範囲（総数が 100 件以下なら H8、H10）を書く。

### 注意

- 2ページ目のためだけに課題を作らない。総数が 100 件以下のスペースでは H8 は確かめられない。ページの移動、訪問済みのページの保持、古い応答の破棄は自動テストが担う。
- 自動テストが担う保証: 移動のキー（`PageDown`/`J`/`PageUp`/`K`/`Home`/`g`/`End`/`G`）の移動と端での停止（`tui::state::tests::issue_list_page_keys_move_by_visible_rows_and_to_both_ends`）、最後の行の `↓` で止まり取得しない（`down_on_last_row_of_page_stops_without_fetching`）、選択が見えている間は先頭を動かさない、ページごとの選択と先頭の保持、見えている行数が変わったときの先頭（`issue_list_top_stays_while_selection_is_visible_and_is_kept_per_page`）、`Ctrl+F`/`Ctrl+B` が何もしない（Work Item #119 で廃止）、検索のダイアログの中ではダイアログが受け取る（`ctrl_f_and_ctrl_b_do_nothing`）、訪問済みのページで取得しない（`returning_to_visited_page_keeps_selection_without_fetching`）、古い応答の破棄（`response_for_previous_project_is_discarded_after_switching`、`new_search_discards_kept_pages_and_previous_responses`）、100×25 で 20 行が見えて選択がスクロールで見える（`tui::view::tests::list_scrolls_to_keep_selection_visible_in_the_smallest_terminal`、`list_screen_fits_a_full_page_with_badges_arrows_and_dates_in_the_smallest_terminal`）。offset（ページ番号 × 100）は `src/bin/bl.rs` の `fetch_issues` が `PAGE_SIZE` から計算する。

## Work Item #44: ヘッダーとプロジェクトのポップアップの検索

- 担当: G1〜G7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。G8（日本語 IME での絞り込み、利用者の端末での使い勝手、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）の `project list --json`。実 Backlog の `default` profile。
- 書込み: なし。`bl` は GET だけ。課題を作らない。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。pane は 100 桁 x 25 行以上（`hc get "$TT" | jq .cols,.rows`）。pane のシェルで `stty rows 25 cols 100` としてから `bl` を起動し、100 列で最下行の案内が切れないことも見る（できれば `HA do pane.resize` で幅を 100 にそろえてから起動する。Work Item #43 の節と同じ。pane が画面に出ていなくて `that pane isn't on screen` で失敗したときは `stty rows 25 cols 100` だけで起動し、画面が崩れていないことを見て record に書く）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work`、`work-bad` の設定は要らない。`$T` に作業ディレクトリの設定を置かない）。課題の検索 API の回数の制限と 429 の扱いも同じ。ポップアップを開くたびの取得は `GET /projects` で、課題の検索 API ではない。
- 画面（設計書「画面構成」のヘッダーとプロジェクトの切替）: ヘッダーの左に `<名前> (<キー>)`（未選択は `プロジェクト未選択`）、右端にスペース名。` bl ` と `（JST）` は出さない。ポップアップは一番上に `検索: ` の欄、その下に `<名前> (<キー>)` の行。文字のキーはすべて入力になり、名前かキーの部分一致（大文字と小文字を区別しない）で絞り込む。`Esc` は入力があれば消し、なければ閉じる（課題一覧がないときは閉じない）。終了は `Ctrl+C`。`Ctrl+P` で開くたびに検索の欄を空にして一覧を取り直す（取得中はタイトルに `（取得中）`）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
$R "$EV" projects "$BL" project list --json
N=$(jq -r '.items[0].name' "$EV/projects.stdout")        # 先頭のプロジェクト（$P）の名前
Q=$(printf '%s' "$P" | cut -c1-2 | tr '[:upper:]' '[:lower:]')   # キーの先頭2文字を小文字で
# 絞り込みの期待: 名前かキーに $Q を含む（大文字と小文字を区別しない）プロジェクトの行、取得の順
jq -r --arg q "$Q" '.items[] | select((.name | ascii_downcase | contains($q)) or (.projectKey | ascii_downcase | contains($q))) | "\(.name) (\(.projectKey))"' "$EV/projects.stdout" > "$EV/filter-expected.txt"
jq -r '.items | length' "$EV/projects.stdout" > "$EV/project-count.txt"
```

名前に ASCII 以外の大文字・小文字がある場合、`ascii_downcase` と `bl` の `to_lowercase` で結果が違いうる。期待と画面が合わないときは、名前を見て record に書く。

### G. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| G1 起動時のポップアップ | `hc send "$TT" "clear; cd $T && stty rows 25 cols 100 && $BLT"`、4秒後に `g1-start` | 1行目の左が `プロジェクト未選択`、右端（100 桁目の手前）にスペース名。` bl ` と `（JST）` がない。中央の「プロジェクト」の枠の一番上に `検索: `（空）、その下に `$N ($P)` の行と、取得したプロジェクトの数だけの行、先頭に `> `。最下行が ` 文字で絞り込み ↑↓選択 Enter開く Esc消す Ctrl+C終了` で切れない | `head -1`、`grep -c ' bl '` と `grep -c '（JST）'` が 0、`grep -F "$N ($P)"`、最下行 |
| G2 起動時は `Esc` で閉じず、`q` は入力 | `hc keys "$TT" q`、1秒後に `g2a-q-typed`。`hc keys "$TT" esc`、`g2b-esc-cleared`。`hc keys "$TT" esc`、`g2c-esc-stays` | g2a: 終了せず、`検索: q`（一覧は `q` を含むプロジェクトだけ。なければ空）。g2b: `検索: `（空）に戻り、全部の行。g2c: ポップアップが開いたまま（課題一覧がないので閉じない） | 画面のテキスト。pane にシェルのプロンプトが出ていないこと |
| G3 確定とヘッダー | `hc keys "$TT" enter`、4秒後に `g3-list` | ポップアップが閉じ、1行目の左が ` $N ($P)`、右端にスペース名。` bl `、`プロジェクト: `、`（JST）` がない。課題一覧のパネルのタイトルは `課題 $P  ページ 1/…（…件）` のまま | `head -1` と grep |
| G4 `Ctrl+P` で開くと取り直す | `hc keys "$TT" ctrl+p`、すぐに `g4a-fetching`、2秒後に `g4b-popup` | g4a: タイトルに `（取得中）`（取得が速いと見えない。見えなければ record に「画面では見えず」と書く）。g4b: `（取得中）` が消え、`検索: `（空）、`> ` が表示中の `$N ($P)`。最下行が ` 文字で絞り込み ↑↓選択 Enter開く Esc消す/閉じる Ctrl+C終了` で切れない | 画面のタイトル、最下行。開くたびに `GET /projects` を1回出すことは自動テストが保証する |
| G5 小文字で絞り込み | `$Q` を1文字ずつ `hc keys "$TT" <文字>`、1秒後に `g5-filtered` | `検索: $Q`。枠の中の行が filter-expected.txt と同じ（`$P` の行を含む）。先頭の行に `> ` | `grep -oE '│(> )?[^│]* \([^)]*\) *│'` で行を取り、filter-expected.txt と比べる（枠の幅で切れた行は record に書く） |
| G6 `Esc` の2段 | `hc keys "$TT" esc`、`g6a-cleared`。`hc keys "$TT" esc`、`g6b-closed` | g6a: `検索: `（空）、全部の行（project-count.txt の数）、ポップアップは開いたまま。g6b: 閉じて課題一覧の画面（最下行が課題一覧の案内） | 画面のテキスト |
| G7 ポップアップの `q`、`r`、`s` は入力 | `hc keys "$TT" ctrl+p`、2秒後に `hc keys "$TT" q r s`、1秒後に `g7a-typed`。`hc keys "$TT" esc esc`、`g7b-closed`。`hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""`、`g7c-after-q` | g7a: 終了せず、editor も開かず、`検索: qrs`（一致がなければ一覧は空で検索の欄だけ）。g7b: 課題一覧の画面。g7c: 課題一覧の画面の `q` で終了し `bl exit=0` | 画面のテキスト |
| G8 日本語 IME と利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、`Ctrl+P` のポップアップで日本語の名前の一部を IME で打って絞り込み、開く | 確定した文字で絞り込まれ、確定の Enter で余計な操作が起きない。ヘッダーが読みやすい | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`projects.*`、`filter-expected.txt`、`project-count.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$Q`、各ケースの期待と観測（1行目、ポップアップの行と filter-expected.txt の比較、最下行、`（取得中）` が見えたか）、429 の有無、未確認の範囲（`GET /projects` の回数、日本語の絞り込み、G8）を書く。プロジェクトキーとスペース名は証拠には残してよい（スペース URL ではない）。

### 注意

- 開発用スペースのプロジェクトが1つなら、絞り込みで行が減ることは画面では見えにくい（`q` や `qrs` など一致しない入力で空になることで見る）。
- 自動テストが担う保証: ヘッダーの左右と未選択、` bl ` と `（JST）` がない、名前の解決の前のキー、ポップアップの案内（`tui::view::tests::header_shows_project_name_and_key_left_and_space_name_right`、`project_popup_lists_projects_over_the_list_screen`、`list_screen_fits_a_full_page_with_badges_arrows_and_dates_in_the_smallest_terminal`）、名前かキーの部分一致、大文字と小文字、日本語、一致なしで `Enter` が何もしない（`tui::state::tests::project_popup_filters_by_name_or_key_ignoring_case`）、`Enter` が絞り込んだ行を開く、入力で選択が先頭へ（`project_popup_enter_opens_the_selected_row_of_the_filtered_list`）、文字のキーが入力になり終了・取得・設定・列の組の切替にならない、`Esc` の2段、課題一覧がないと閉じない、`Ctrl+C` で終了（`project_popup_takes_letter_keys_as_input_and_esc_clears_then_closes`）、開くたびに `FetchProjects` 1回と空の検索の欄（`project_popup_fetches_projects_each_time_it_opens_with_an_empty_filter`）、取得の後の選択の位置（`projects_loaded_keeps_the_cursor_on_the_filtered_list`）、貼付けで改行が空白（`paste_into_project_popup_filter_turns_newlines_into_spaces`）、再取得の失敗でエラーを出し成功で消す（`successful_project_refetch_clears_previous_error`）。

## Work Item #45: 最後に選んだプロジェクトで起動する

- 担当: S1〜S7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。S8（利用者の端末での使い勝手、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）の `project list --json`。実 Backlog の `default` profile。
- 書込み: Backlog にはなし（`bl` は GET だけ。課題を作らない）。ファイルの書込みは隔離した `$T/state/backlog/state.json` だけ。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。SKILL.md 手順2の `export XDG_STATE_HOME=$T/state` と、pane のシェルへの `XDG_STATE_HOME=$T/state` の export（#6 の節）が必須（ないと利用者の状態ファイルを書く）。pane のシェルで `stty rows 25 cols 100` としてから起動する（#44 の節と同じ）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ（各起動で課題一覧の取得が1回。起動の間は5秒以上あける）。
- 動作（設計書「設定」の状態ファイルと「画面構成」のプロジェクトの切替）: 起動時のプロジェクトは作業ディレクトリの `project` → `$XDG_STATE_HOME/backlog/state.json` の `lastProject.<profile>` → ポップアップ。ポップアップで選び、名前の解決に成功したときだけ `{"lastProject": {"default": "<キー>"}}` を書く。作業ディレクトリの `project` や覚えたプロジェクトで開いたときは書かない。ファイルがなければ何も言わずにポップアップ、壊れていればポップアップと最下行の知らせ（次のキーで消える）、覚えたプロジェクトを開けなければポップアップと最下行のエラー。壊れたファイルは上書きせず、選んだときに最下行に知らせる。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
SF=$T/state/backlog/state.json
$R "$EV" projects "$BL" project list --json
N=$(jq -r '.items[0].name' "$EV/projects.stdout")                       # $P の名前
P2=$(jq -r '.items[1].projectKey // empty' "$EV/projects.stdout")       # 2つ目のプロジェクト（なければ空）
mkdir -p "$T/work/.backlog"
WP=${P2:-$P}; jq -n --arg p "$WP" '{project:$p}' > "$T/work/.backlog/settings.json"   # 作業ディレクトリの project
U=${XDG_STATE_HOME_USER:-$HOME/.local/state}/backlog                      # 利用者の状態ファイルの場所（触らない）
{ ls -la "$U" 2>&1; [ -f "$U/state.json" ] && shasum "$U/state.json"; } > "$EV/user-state-before.txt"
cp "$T/work/.backlog/settings.json" "$EV/work-settings-before.json"; shasum "$T/xdg/backlog/config.json" > "$EV/config-before.txt"
```

`U` は SKILL.md 手順2の前の利用者の `XDG_STATE_HOME` を使う（手順2の前に `XDG_STATE_HOME_USER=${XDG_STATE_HOME:-}` と控えておく。空なら `~/.local/state`）。`$P2` がない（プロジェクトが1つ）ときは S3 で `$T/work` と状態ファイルが同じキーになるので、画面では見分けず、状態ファイルの内容と mtime が変わらないことで見る（record に書く）。

### S. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| S1 ファイルなし | `[ ! -e "$SF" ] && echo NO_STATE`。`hc send "$TT" "clear; cd $T && stty rows 25 cols 100 && $BLT"`、4秒後に `s1-no-state` | `NO_STATE`。ポップアップが開き（`検索: `、`$N ($P)` の行）、1行目の左が `プロジェクト未選択`。最下行はポップアップの案内（` 文字で絞り込み ↑↓選択 Enter開く Esc消す Ctrl+C終了`）で、知らせやエラーはない | 画面のテキスト、最下行 |
| S2 ポップアップで選ぶと保存し、次の起動はそのプロジェクト | `$P` の行で `hc keys "$TT" enter`、4秒後に `s2a-list`、`hc keys "$TT" q`。`jq -c . "$SF" > "$EV/s2-state.json"`。5秒あけて `hc send "$TT" "clear; cd $T && $BLT"`、4秒後に `s2b-restart`、`hc keys "$TT" q` | s2a: 課題一覧（1行目の左が ` $N ($P)`）。s2-state.json が `{"lastProject":{"default":"$P"}}`。s2b: ポップアップを経ずに課題一覧から始まり、1行目の左が ` $N ($P)`、タイトルが `課題 $P  ページ 1/…`、最下行が課題一覧の案内 | `jq -e --arg p "$P" '. == {lastProject:{default:$p}}' "$SF"`、画面 |
| S3 作業ディレクトリの `project` が優先、保存しない | `cp "$SF" "$EV/s3-state-before.json"; stat -f %m "$SF" > "$EV/s3-mtime-before.txt"`。5秒あけて `hc send "$TT" "clear; cd $T/work && $BLT"`、4秒後に `s3-workdir`、`hc keys "$TT" q`。`stat -f %m "$SF" > "$EV/s3-mtime-after.txt"` | 1行目の左が `($WP)` で終わり、タイトルが `課題 $WP`（`$P2` があれば `$P` ではない）。状態ファイルの内容と mtime が変わらない（`$P` のまま） | 画面、`cmp "$SF" "$EV/s3-state-before.json"`、mtime の比較 |
| S4 壊れたファイル | `cd` は Pi 側のまま `printf '{' > "$SF"`。5秒あけて `hc send "$TT" "clear; cd $T && $BLT"`、4秒後に `s4a-broken`。`hc keys "$TT" down`、1秒後に `s4b-next-key`。`hc keys "$TT" up enter`（`$P` の行を開く）、4秒後に `s4c-chosen`、`hc keys "$TT" q` | s4a: ポップアップが開き、最下行に `状態ファイルが壊れています（<理由>）: <$SF>`（エラーの色ではない知らせ。100 列では末尾のパスが切れる）。s4b: 知らせが消え、最下行がポップアップの案内。s4c: 課題一覧が出て、最下行に `状態ファイルが壊れています（…）` のエラー（上書きしないため）。状態ファイルは `{` のまま | 画面の最下行、`[ "$(cat "$SF")" = "{" ]` |
| S5 覚えたプロジェクトが開けない | `jq -n '{lastProject:{default:"BLVERIFYNOSUCH"}}' > "$SF"`。5秒あけて `hc send "$TT" "clear; cd $T && $BLT"`、4秒後に `s5a-gone`。`hc keys "$TT" esc`、1秒後に `s5b-esc` | s5a: ポップアップが開いた状態で、最下行に `最後に選んだプロジェクト BLVERIFYNOSUCH を開けません: API エラー: ...`。1行目の左が `プロジェクト未選択`。s5b: `Esc` で閉じない（課題一覧がない）。状態ファイルは変わらない | 画面の最下行、`jq -r .lastProject.default "$SF"` |
| S6 開けなかった後にポップアップで選ぶと保存 | 続けて `$P` の行で `hc keys "$TT" enter`、4秒後に `s6-chosen`、`hc keys "$TT" q`、`hc send "$TT" "echo \"bl exit=\$?\""` | 課題一覧（` $N ($P)`）、エラーが消える。状態ファイルが `{"lastProject":{"default":"$P"}}`。`bl exit=0` | 画面、`jq -c . "$SF"` |
| S7 利用者のファイルと設定を触らない | `{ ls -la "$U" 2>&1; [ -f "$U/state.json" ] && shasum "$U/state.json"; } > "$EV/user-state-after.txt"`、`cmp "$T/work/.backlog/settings.json" "$EV/work-settings-before.json"`、`shasum -c "$EV/config-before.txt"` | user-state-before.txt と after が同じ（なかったなら作られていない）。作業ディレクトリの設定と隔離した共通設定が変わらない | `diff "$EV/user-state-before.txt" "$EV/user-state-after.txt"` |
| S8 利用者の端末（ユーザー） | ユーザーが自分の端末で、作業ディレクトリの設定のない場所で `bl` を起動し、ポップアップで選んで終了し、起動し直す | 選んだプロジェクトの課題一覧から始まる。`~/.local/state/backlog/state.json` ができる | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`unset XDG_CONFIG_HOME XDG_STATE_HOME`、`rm -rf "$T"`。状態ファイルは `$T` の下にあるので一緒に消える）。

### 証拠

`*.screen`、`projects.*`、`s2-state.json`、`s3-state-before.json`、`s3-mtime-*.txt`、`user-state-before.txt`、`user-state-after.txt`、`work-settings-before.json`、`config-before.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$P2` の有無、各ケースの期待と観測（1行目、タイトル、最下行、状態ファイルの内容）、429 の有無、未確認の範囲（保存の失敗のうち書けないディレクトリ、S8）を書く。証拠の状態ファイルの `$SF` のパスは `$T` の一時ディレクトリで、利用者の情報ではない。

### 注意

- 状態ファイルを書けない（権限がない）ときの知らせは、実端末では作らない（利用者の環境を変えない）。自動テストが担う。
- 自動テストが担う保証: 状態ファイルのパス（`XDG_STATE_HOME`、空や未設定で `HOME/.local/state`、どちらもないとエラー。`state_file::tests::state_path_uses_xdg_state_home_then_home`）、読み（ない、他の profile だけ、`read_last_project_by_profile`。壊れている、`read_last_project_reports_broken_file`）、書き（ディレクトリを作る、他の profile を残す、一時ファイルを残さない、`write_last_project_creates_directory_and_keeps_other_profiles`。壊れたファイルを上書きしない、`write_last_project_does_not_overwrite_broken_file`）、起動時の優先順位（`tui::state::tests::startup_project_prefers_workdir_then_remembered_then_popup`）、ポップアップで選んで解決に成功したときだけ保存し、作業ディレクトリや覚えたプロジェクトでは保存しない（`last_project_is_saved_only_when_chosen_in_popup_and_resolved`）、開けないときポップアップとエラーで `Esc` で閉じない（`remembered_project_that_cannot_be_opened_leaves_the_popup_open_with_error`）、壊れたファイルでポップアップと1回の知らせ（`unreadable_state_file_starts_with_popup_and_a_notice_once`）、保存の失敗を出して操作を続ける（`failed_save_of_last_project_is_shown_and_the_list_keeps_working`）。

## Work Item #52: ダイアログとフォームのキー（候補の回り込み、列の左右移動、Shift+英字）

- 担当: K1〜K4 は Agent（Worker が実行し、Root が自分で再実行して照合する）。K5（利用者の端末で Shift+英字と `h`/`l` が使えること）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。
- 書込み: なし。課題を作らず、更新も送らない（`Enter` で確認画面へ進まない）。フォームは `Esc` で閉じ、破棄の確認が出たら `y`。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに課題が1件以上、状態が2つ以上、マイルストーンが1つ以上ある。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。端末の大きさ（`stty rows 25 cols 100`）、フォーカスの見分け方（`>` の位置と最下行）は Work Item #32 の節と同じ。課題の検索 API の回数の制限と 429 の扱いも同じ（`u` と `c` は課題の検索 API を使わない）。
- 動作（README の「検索のダイアログのキー」「作成、更新、コメントの追加と編集のフォームのキー」）: 候補の一覧で `j`/`k` は端で反対の端へ回る。`l`/`h`（`→`/`←`）は `Tab` の順の隣の候補の一覧へ移り、端で回る。候補の一覧・全プロジェクト・本文で Shift+英字（`K` キーワード、`P` 全プロジェクト/優先度、`T` 件名、`I` 種別、`S` 状態、`R` 完了理由、`A` 担当者、`M` マイルストーン、`B` 開始日、`D` 期限日、`E` 本文、`F` 添付）でその項目へ移る。その画面にない項目のキーは何もしない。文字を入れる項目では大文字の入力になる。項目名の後ろに `(S)` の形でキーが出る。最下行の候補の案内は ` ↑↓/jk 候補  ←→/hl 列  Space 選択  Tab/Shift+Tab/Shift+英字 項目  …`。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
$R "$EV" status-json "$BL" status list -p "$P" --json
jq -r '.items | length' "$EV/status-json.stdout" > "$EV/status-count.txt"   # 検索の状態の一覧は この数 + 1 行（最後が「完了以外」）
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
hc send "$TT" "stty size"   # 元の大きさを record に書く
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"
```

`hc keys` で大文字は `shift+s` の形で送る（`S` で届くかは端末による。届き方は自動テストが印あり・なしの両方を保証する）。`>` の位置は Work Item #32 の節と同じく `grep -n '>'` で行と列を見て、どの一覧の枠の中かで見分ける（枠のタイトルに `(S)` などが出る）。

### K. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| K1 検索の回り込みと列の左右 | 課題一覧が出たら（4秒）`hc keys "$TT" /`、2秒後に `k1a-open`。`tab tab`、`k1b-status`。`k`、`k1c-status-last`。`j`、`k1d-status-first`。`l`、`k1e-assignee`。`l`、`k1f-milestone`。`l`、`k1g-status-again`。`h`、`k1h-milestone-again` | k1a: 項目名 `キーワード (K): `、`全プロジェクト (P): `、枠のタイトル ` 状態 (S) `、` 担当者 (A) `、` マイルストーン (M) `。最下行 `文字を入力`。k1b: `>` が状態の一覧の先頭、最下行が ` ↑↓/jk 候補  ←→/hl 列  Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 検索  Esc 取消  Ctrl+C 終了` で切れない。k1c: `>` が状態の一覧の最後の行 `完了以外`（先頭で `k` を押して一番下へ回った）。k1d: `>` が状態の一覧の先頭へ戻る。k1e/f/g: `>` が 担当者 → マイルストーン → 状態 の一覧に1つだけ。k1g の状態の一覧の `>` は k1d と同じ先頭の行（選択位置は前回のまま）。k1h: `>` がマイルストーン | 画面のテキスト。`>` の行の文字（`完了以外` など）と、`>` のある枠。状態の一覧の行数は status-count.txt + 1 |
| K2 検索の Shift+英字 | 続けて `shift+a`、`k2a-assignee`。`shift+p`、`k2b-all`。`shift+m`、`k2c-milestone`。`shift+k`、`k2d-keyword`。`shift+s`、`k2e-typed`。`esc`、`k2f-closed` | k2a: `>` が担当者。k2b: どの一覧にも `>` がなく、最下行が ` Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 検索 …`（全プロジェクト。`←→/hl 列` は出ない）。k2c: `>` がマイルストーン。k2d: `>` がなく最下行 `文字を入力`（キーワードへ移った）。k2e: `キーワード (K): S`（キーワードでは `S` が文字として入り、状態へ移らない）。k2f: 閉じて課題一覧の条件は変わらない（タイトルに `「S」` がない） | 画面のテキスト |
| K3 更新のフォームの列の左右と Shift+英字 | 5秒あけて課題一覧で `u`、3秒後に `k3a-form`。`tab`、`k3b-type`。`l` を1回ずつ6回押し、そのたびに `k3c-l1` 〜 `k3h-l6`。`shift+t`、`k3i-summary`。`shift+d`（件名では文字になるので、先に `tab` で種別へ戻ってから `shift+d`）、`k3j-due`。`tab`（期限日の次は本文）、`k3k-body`。`shift+t`、`k3l-from-body`。`esc`（変更があれば破棄の確認、`y`）、`k3m-closed` | k3a: 項目名 `件名* (T): `、枠のタイトル ` 種別* (I) `、` 優先度* (P) `、` 状態* (S) `、` 完了理由 (R) `、` 担当者 (A) `、` マイルストーン (M) `、`開始日 (B): `、`期限日 (D): `、`本文 (E): `。最下行 `文字を入力`（件名で開く）。k3b: `>` が種別。最下行が ` ↑↓/jk 候補  ←→/hl 列  Space 選択  Tab/Shift+Tab/Shift+英字 項目  Enter 確認  Esc 取消  Ctrl+C 終了` で切れない。k3c〜k3h: `>` が 優先度 → 状態 → 完了理由 → 担当者 → マイルストーン → 種別 の順（3列×2段を回って種別へ戻る）。k3i: `>` がなく最下行 `文字を入力`、件名は変わらない。k3j: 最下行 `文字を入力`、カーソルが期限日の行。k3k: 最下行 ` e editor で編集  Tab/Shift+Tab/Shift+英字 項目 …`。k3l: 本文から `T` で件名へ（最下行 `文字を入力`）。k3m: 課題一覧へ戻り、課題は更新されていない | 画面のテキスト。期限日へ移ったことは `hc read` のカーソル位置が見えないので、k3j で `2` を1つ `hc keys` して `期限日 (D): <元の値>2` になることで見て、`Backspace` で消してから進む |
| K4 作成のフォームでない項目のキー | 5秒あけて `c`、3秒後に `k4a-form`。`tab`（種別）、`k4b-type`。`shift+s`、`k4c-s`。`shift+r`、`k4d-r`。`esc`（変更があれば `y`）、続けて `q`、`hc send "$TT" "echo \"bl exit=\$?\"; stty rows <元> cols <元>"`、`k4e-after-q` | k4a: 枠のタイトル ` 種別* (I) `、` 優先度* (P) `、` 担当者 (A) `、` マイルストーン (M) `（状態と完了理由の枠はない）。k4b/k4c/k4d: 画面が同じ（`>` が種別のまま。エラーや案内も出ない）。k4e: `bl exit=0` | `diff k4b-type.screen k4c-s.screen` と `diff k4b-type.screen k4d-r.screen` が何も出さない |
| K5 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、`/` と `u` で、候補の一覧で `h`/`l` と Shift+英字（`S`、`A`、`E` など）を押す | 端末から届く Shift+英字と `h`/`l` で項目が移る。最下行の案内が `Ctrl+C 終了` まで切れずに出る（矢印を2桁で描く端末では切れることがある） | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`status-json.*`、`status-count.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、端末の大きさの変え方、各ケースの期待と観測（`>` の位置の並び、最下行、項目名のキー、`diff` の結果）、`hc keys` で大文字を送った形（`shift+s`）、429 の有無、未確認の範囲（端末ごとの Shift の届き方、コメントの追加のフォーム（自動テストだけ）、K5）を書く。

### 注意

- 書込みはしない。`Enter` で確認画面へ進まない。もし確認画面が出たら `n` か `Esc` で戻る（`y` は押さない）。
- 自動テストが担う保証: 回り込み（`tui::state::tests::candidate_lists_wrap_around_at_both_ends_in_search_and_forms`）、列の左右の順と端での回り込み、選択位置の保持、検索とコメントの追加の順（`left_and_right_move_between_candidate_lists_in_tab_order_and_wrap`）、文字入力・本文・全プロジェクトで `h`/`l`/`←`/`→` が変わらない（`left_and_right_keep_focus_in_text_inputs_and_the_body`）、Shift+英字の割り当て、Shift の印あり・なし、ない項目のキー、文字入力での大文字の入力（`shift_letters_jump_to_fields_from_lists_and_the_body`）、Ctrl や Alt 付きで移らない（`shift_letters_with_ctrl_or_alt_do_not_jump`）、項目名のキーと最下行の案内が 100x25 で出る（`tui::view::tests::search_dialog_shows_field_keys_and_list_key_hints_at_the_smallest_terminal`、`update_form_shows_field_keys_and_list_key_hints_at_the_smallest_terminal`）、`Tab` の順は変わらない（`tab_follows_the_visible_order_in_search_create_and_update`）。

## Work Item #54: Markdown の本文の見た目（コードブロック以外）

- 担当: M1〜M6 は Agent（Worker が実行し、Root が自分で再実行して照合する）。M7（truecolor の端末で見出しの色と読みやすさ、引用・表・リンクの色の目視、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題とコメントの作成、期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: 準備で `bl-cli issue create --body-file` で課題 M を1件（件名 `[bl-verify] wi54 <日時>`）と、`bl-cli issue comment add "$M" --body-file` で同じ本文のコメントを1件だけ作る（2026-12-06 の改訂で本文を足したので、改訂より前の run の課題は使わず、改訂後に1回だけ新しく作る。リストの Work Item はこの課題とコメントを再利用する）。`bl` は GET だけ。他の課題とプロジェクトの設定は変更しない。削除はできないので課題とコメントは残る。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（違えば BLOCKED。Agent はプロジェクトの設定を変えない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは Work Item #52 の節と同じく `stty rows 25 cols 100` で固定する（詳細の本文の領域は 98 桁 x 9 行、コメントのパネルにフォーカスがあるときの本文は 98 桁 x 6 行。詳細とコメントの `PgDn` は 10 行進む）。
- 動作（設計書「本文の表示」>「Markdown の見た目（2026-12-05 決定、2026-12-06 改訂）」）: 段落・引用・リストの中の改行は改行になる。見出しは `#` を出さずレベルごとの色と太字（`NO_COLOR` では `#` が残る）。深さ 0 の区切り線は本文の領域の幅いっぱいの `─`（`NO_COLOR` でも同じ）。引用の `>`、表の罫線、リンクの `文字 (URL)` は形を保って色だけ変わる。参照リンクは解決せず、`[参照][r]` と定義の行 `[r]: URL` が文字のまま出る。自動リンク（前後が空白の URL・メールと、課題キーと `[[KEY-1]]`）は色だけで文字は変わらない。課題キーは #60 の後、取得済みのプロジェクトのキー + `-` + 数字だけで、前後の文字を問わない（設計書の課題キーの規則）。表の直後の `[タイトル]` の行は表の罫線の外（下）に出る。`||` は空のセル。リストは今の表示（`- `。自前の描画はリストの Work Item。#56 の後は #56 の節の形で、この節の期待のうちリストの形は #56 の節に委ねる）。コードブロック（リストの中を含む）は Work Item #54 では今の表示（```` ``` ```` の行で囲む）。#55 の後は、一番外のコードブロックは色ありで背景・余白・言語名の行の形（#55 の節）になり、この節の期待のうちコードブロックの形は #55 の節に委ねる（リストの中のコードと `NO_COLOR` は今の表示のまま）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
cat > "$T/wi54-body.md" <<'MD'
# wi54 見出し1

段落の一行目
段落の二行目
段落の三行目

## wi54 見出し2

> 引用の一行目
> 引用の二行目
> 引用の三行目

### wi54 見出し3

- リストの項目
  ```
  let in_list = 1;
  ```
- 二つ目の項目

| 名前 | 状態 |
| --- | --- |
| 日本語の名前 | 未対応 |
| ascii | done |
[wi54 表のタイトル]

| 列1 | 列2 | 列3 |
| --- | --- | --- |
| 結合 || 右 |

自動リンク https://example.com/auto と wi54@example.com と BLG-104 と [[BLG-104]] の行
日本語に続くBLG-104 と `https://example.com/code` の行

インライン [文字](https://example.com/a) と参照 [参照][r] の段落

---

```rust
fn main() { let long_line = "wi54 長い行 0123456789 0123456789 0123456789 0123456789 0123456789 0123456789 末尾"; }
```

制御文字: &#x1b;[1m 終わり

- 箇条書き1

  段落1
  - 箇条書き2

    段落2
    - 箇条書き2-1
    - 箇条書き2-2

      段落2-2

1. 箇条書き1
2. 箇条書き2
   1. 箇条書き2-1
      1. 箇条書き2-1-1

- スクロール確認の行 01
- スクロール確認の行 02
- スクロール確認の行 03
- スクロール確認の行 04
- スクロール確認の行 05
- スクロール確認の行 06
- スクロール確認の行 07
- スクロール確認の行 08
- スクロール確認の行 09
- スクロール確認の行 10

[r]: https://example.com/r

wi54 最後の行
MD
cp "$T/wi54-body.md" "$EV/wi54-body.md"
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
TAG="[bl-verify] wi54 $(date +%Y%m%d-%H%M%S)"
$R "$EV" create-m "$BL" issue create -p "$P" --title "$TAG" --issue-type "$(jq -r '.items[0].name' "$EV/issue-type-json.stdout")" \
  --priority "$(jq -r '.items[0].name' "$EV/priority-json.stdout")" --body-file "$T/wi54-body.md" --json
M=$(jq -r .issueKey "$EV/create-m.stdout")
$R "$EV" comment-m "$BL" issue comment add "$M" --body-file "$T/wi54-body.md" --json
$R "$EV" view-m "$BL" issue view "$M" --json
jq --rawfile b "$T/wi54-body.md" '.description == $b' "$EV/view-m.stdout"   # true
jq --rawfile b "$T/wi54-body.md" '.content == $b' "$EV/comment-m.stdout"    # true
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

`stty rows 25 cols 100` の前に pane の実際の桁が 100 以上あること（`stty size`）を確かめ、足りなければ M6 と同じく `pane.resize --direction left` で広げる（実際の幅より大きく `stty` すると画面が崩れる。2026-12-06 は分割直後が 49 桁で、左へ 600px で 100 桁）。制御文字は文字参照 `&#x1b;` で入れる（Backlog は保存時に ESC を落とすが、文字参照の文字列は残る。整形で ESC に戻ったものを `bl` がもう一度無害化する）。M は作ったばかりなので課題一覧の先頭にある。本文は 100 列で約 80 行（98 桁の整形で 80 行。区切り線は 42 行目）になり、詳細の本文の領域（9 行）を超える。

画面の本文の行は、`sed -n 11,19p <詳細の画面>`（詳細の本文の領域）、`sed -n 18,23p <コメントの画面>`（コメントにフォーカスがあるときの本文）で取り出し、`sed 's/^│//; s/ *│$//'` で罫線を外して比べる。区切り線の `─` の数は `grep '^│─*│$' <画面> | sed 's/^│//; s/│$//' | grep -o '─' | wc -l`（行ごとに数える。詳細のパネルの属性の表の下の線も同じ形なので、本文の区切り線はその次の行）。

### M. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| M1 詳細の本文（色あり、100 列） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `m1a-list`（先頭行が `$M`）。`hc keys "$TT" enter`、3秒後に `m1b-detail`。続けて `pageup` を8回（先頭へ）、`m2-top`。`down` を9回ずつ送るたびに 0.8 秒後に `m2-step1` 〜 `m2-step9` を保存し、本文の領域の行をつないで `m2-detail-body-all.txt` にする | 見出しの行が `wi54 見出し1`、`wi54 見出し2`、`wi54 見出し3`（`# `、`## `、`### ` で始まる行がない）。`段落の一行目`、`段落の二行目`、`段落の三行目` が別の行。引用の3行が `> ` で始まる。表が罫線（`┌`、`│ 名前 … │ 状態 … │`、`├…┼…┤`、`└`）で `\| --- \|` の行がない。`インライン 文字 (https://example.com/a) と参照 [参照][r] の段落` と `[r]: https://example.com/r` の行（参照リンクは解決せず文字のまま）。`[wi54 表のタイトル]` が1つ目の表の `└` の行の後（空行を挟んだ次の行）に出て、罫線の中にない。2つ目の表の行が `│ 結合 │     │ 右  │`（`||` は空のセル）。`自動リンク https://example.com/auto と wi54@example.com と BLG-104 と [[BLG-104]] の行` と `日本語に続くBLG-104 と https://example.com/code の行` が原文の文字のまま（色は自動テスト）。リストは今の表示（`- 箇条書き1`、字下げのない `段落1`、`    - 箇条書き2`、`1. 箇条書き1` など `tui-markdown` の形。#56 の後は #56 の節の形）。深さ 0 の区切り線が `─` だけの行で、数が 98（本文の領域の幅）。リストの中のコードとコードブロックは今の表示（```` ``` ```` と `let in_list = 1;`、```` ```rust ```` の行と、98 桁で折り返す長い行。#55 の後は一番外の ```` ```rust ```` のブロックは #55 の節の C1 の形）。`制御文字: \u{1b}[1m 終わり` | 画面のテキスト。`grep -hE '^│#{1,3} ' m1b-detail.screen m2-*.screen` が何も出さない。区切り線の `─` の数 |
| M2 詳細の本文を最後まで | `m1b-detail` の後、`hc keys "$TT" pagedown` を1回ずつ9回、そのたびに 0.6 秒後に `m2-pd1` 〜 `m2-pd9` | 本文が 10 行ずつ進み、`wi54 最後の行` が本文の領域の最下行（`sed -n 19p`）に出た後は、`pagedown` を送っても画面が変わらない | `sed -n 19p m2-pd<n>.screen` と、最後の2つの画面の `diff` が何も出さない |
| M3 コメントの本文 | `hc keys "$TT" tab`、0.8 秒後に `m3-comment-top`。`down` を5回ずつ16回送り、そのたびに `m3-cstep<n>` を保存して本文の行をつなぐ（`m3-comment-body-all.txt`）。`pagedown pagedown`、`m3-comment-end` | コメントのパネルの1行目が `<自分の名前>  <登録日時 JST>`、空行の後に M1 と同じ本文（`#` のない見出し、段落の改行、`> `、罫線の表、`文字 (…)`、文字のままの `[参照][r]` と `[r]: …`、表の下の `[wi54 表のタイトル]`、自動リンクの行、98 個の `─`、今の表示のコードブロック、`\u{1b}[1m`）。最後に `wi54 最後の行` がパネルの最下行に出て、それより進まない | 画面のテキスト（M1 と同じ照合） |
| M4 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`m4-after-q` | `bl exit=0` | 画面 |
| M5 `NO_COLOR` | `hc send "$TT" "clear; NO_COLOR=1 $BLT"`、4秒後に `enter`、3秒後に `m5a-no-color`。`pagedown` を1回ずつ2回（`m5-pd1`、`m5-pd2`）。`pagedown` をもう2回（区切り線が見えるまで）進めて `m5b-no-color-rule`（`q` で終えて起動し直したなら `pagedown` 4回）。`q`、`echo "bl exit=$?"` | 1行目が `[<種別>] $M …`（色なし）。見出しが `# wi54 見出し1`、`## wi54 見出し2`、`### wi54 見出し3`。区切り線は `─` が 98 個。他の行は M1 と同じ。`bl exit=0` | 画面のテキスト。`grep -hE '^│#{1,3} ' m5*.screen` が3つの見出しを出す |
| M6 広い pane | `HA do pane.resize --direction left --pane "$PANE" --px 400`（右に分割した `$PANE` の左の境界を動かして広げる）、`hc send "$TT" "clear; stty size"` で桁を見て、140 を超えたら `--direction right --px <差の px>` で戻す（2026-12-05 の初回は 400px で 159 桁、`right` 138px で 140 桁）。ウィンドウが狭く resize で 140 桁に届かないときは、`HA do pane.zoom --pane "$PANE"`（自分の pane だけを表示。pane を閉じると戻る。2026-12-06 は 101 桁が上限で、zoom で 213 桁）で広げてから `stty` で 140 桁にする。`hc send "$TT" "clear; stty rows 25 cols 140; stty size; $BLT"`（`$T/work` で）、4秒後に `enter`、3秒後に `pagedown` 4回、`m6a-wide-rule`。`pagedown` 4回、`m6b-wide-detail-end`。`tab` と `pagedown` 8回、`m6c-wide-comment-end`。`q`、`echo "bl exit=$?"` | m6a: 区切り線の `─` が本文の領域の幅（140 桁なら 138）と同じ数。長いコードの行が折り返さずに1行に入る。m6b/m6c: `wi54 最後の行` が最下行。`bl exit=0`。140 桁にできなければ取れた幅で、`─` の数が幅 − 2 と一致することを見て、幅を record に書く | `stty size` の桁と `─` の数 |
| M7 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、Markdown の本文の課題（M）の詳細とコメントを読む。`NO_COLOR=1 bl` でも開く | 見出しの色（レベルごとに違う）と太字が読みやすい。引用（灰色）、表の罫線と見出し、リンクに色がある。自動リンクの行の URL・メールにリンクと同じ色があり、コードの中の URL にはない。課題キーの色は `BLG` が取得済みのプロジェクトのキーにあるときだけ、裸の `BLG-104`・`[[BLG-104]]`・`日本語に続くBLG-104` のどれにも付く（`BLG` がキーになければどれにも付かない。#60 の後）。`NO_COLOR` では色がない。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる。M6 で広げた幅は pane と一緒に消える）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`m2-detail-body-all.txt`、`m3-comment-body-all.txt`、`wi54-body.md`、`text-formatting-rule.txt`、`create-m.*`、`comment-m.*`、`view-m.*`、`*-json.*`、`pane.txt`（M6 の resize の値と桁）、`source.txt`、`record.md`。`record.md` に、課題キー M、各ケースの期待と観測（`#` の有無、区切り線の `─` の数と本文の領域の幅、リンクの行、制御文字の表記、最後の行の位置、`bl exit=`）、M6 の幅、429 の有無、未確認の範囲（色、M7）を書く。

### 注意

- 作る課題は M の1件、コメントは1件だけ（2026-12-06 の改訂後に1回）。やり直すときは改訂後に作った同じ M を使い（新しい run でも作り直さない。準備の `create-m`/`comment-m` を飛ばして `M=<キー>` とし、`view-m` で本文が今の `wi54-body.md` と一致することを確かめる）、record に前の run と課題キーを書く。
- 色は `hc read` で見えない。見出しのレベルごとの色と太字、引用・表・リンクの色、`NO_COLOR` で色がないことは、自動テスト（`tui::view::tests::markdown_headings_hide_marker_with_color_and_keep_it_without`、`markdown_quote_table_and_link_keep_their_marks_and_are_colored`）が保証する。他の自動テスト: 改行（`markdown_line_breaks_inside_blocks_are_kept`）、区切り線（`markdown_top_level_rule_fills_width_and_nested_rules_stay`。リストと引用の中の区切り線は今の `---`）、参照リンクを解決しない（`markdown_reference_links_are_not_resolved`、ラベルの中の改行は `markdown_shortcut_and_collapsed_labels_keep_line_breaks_inside`）、自動リンクの色と対象外と `NO_COLOR`（`markdown_autolinks_are_colored_like_links`。課題キーの規則は `tui::markdown::tests::autolink_ranges_*`、取得済みのプロジェクトのキーでの色は `issue_keys_of_fetched_projects_are_colored_in_detail_and_comment_bodies`）、表のタイトルと `||`（`markdown_table_title_is_shown_below_the_table`）、無害化（`markdown_project_body_is_formatted`）、Backlog 記法の原文（`backlog_notation_project_body_is_shown_as_is`）。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #56: Markdown の本文の一番外のリスト

- 担当: L1〜L5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。L6（truecolor の端末で leaf と見比べる目視、番号の色、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。課題の本文の確認は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: なし。Work Item #54 の節で作った課題 M とそのコメントを再利用し、新しく作らない。M のキーは Map に書かず、実行時に `M=<キー>` で指定する（キーは #54 の節の run の `record.md`。git 管理外）。`bl` と `bl-cli` は GET だけ。
- 前提: Work Item #54 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key、先頭のプロジェクトの `textFormattingRule` が `markdown`。なければ BLOCKED。tmux で代用しない。Agent はプロジェクトの設定を変えない）。M の本文が今の `wi54-body.md` と一致しなければ BLOCKED（課題を作り直さず、理由を record に書く）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。端末の大きさと本文の領域の行の取り出し方は Work Item #54 の節と同じ（`stty rows 25 cols 100`。詳細の本文は 98 桁 x 9 行で `sed -n 11,19p`、コメントにフォーカスがあるときの本文は `sed -n 18,23p`。`PgDn` は 10 行進む）。
- 動作（設計書「本文の表示」>「Markdown の見た目」のリスト）: 一番外のリストは記号 `●`（深さ 1）`○`（深さ 2）`▸`（深さ 3 以上）と番号 `N.`（原文の開始番号から。番号だけ色付き）で描く。項目の続きの行・段落・入れ子・幅での折り返しは、記号・番号の幅によらず 2 桁ずつ字下げする（番号付きも同じ。2 行目以降が 1 行目の本文より左になる）。空行は `tui-markdown` の規則（項目の間と入れ子のリストの前には入らず、項目の中の段落の間に入る）。項目の中のコードブロックは今の表示（```` ``` ````）のまま字下げされる。引用の中のリストは今の表示。`NO_COLOR` では同じ形で色なし。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて、Work Item #54 の節のヒアドキュメントから `$T/wi54-body.md` を作る（課題の作成とコメントの追加の行は実行しない）:

```sh
awk '/^cat > "\$T\/wi54-body.md" <<.MD.$/{f=1;next} f&&/^MD$/{exit} f' .pi/skills/verify-project/references/feature-map.md > "$T/wi54-body.md"
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
cp "$T/wi54-body.md" "$EV/wi54-body.md"
M=<#54 の節の run の record.md にある課題キー>
$R "$EV" view-m "$BL" issue view "$M" --json
$R "$EV" comments-m "$BL" issue comment list "$M" --json
jq --rawfile b "$T/wi54-body.md" '.description == $b' "$EV/view-m.stdout"                     # true
jq --rawfile b "$T/wi54-body.md" '[.items[] | select(.content == $b)] | length' "$EV/comments-m.stdout"   # 1
awk '{ print length($0) }' "$T/wi54-body.md" | sort -n | tail -1   # リストの項目に 98 桁を超えるものがないこと（長い行はコードブロックの中だけ）
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

M が課題一覧の先頭にないとき（他の課題が後で更新されたとき）は、課題一覧で M の行まで `down` で選ぶ（`m1a-list` で行の位置を見る）。

### L. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| L1 詳細の本文（色あり、100 列） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && stty size && $BLT"`、4秒後に `l1a-list`。M を選んで `enter`、3秒後に `l1b-detail`。`pagedown` を1回ずつ送り、そのたびに 0.8 秒後に `l1-pd<n>`（次の `pagedown` で画面が変わらなくなるまで。10 回まで）。続けて `pageup` を8回（先頭へ）、`l1-top`。`down` を9回ずつ送るたびに 0.8 秒後に `l1-step<n>` を保存し（画面が変わらなくなるまで）、本文の領域の行をつないで `l1-detail-body-all.txt` にする（`pagedown` は 10 行進み本文の領域は 9 行なので、`pagedown` の画面をつなぐと1行ずつ抜ける） | 手本の例が次の形（空行は自動テスト `markdown_top_level_list_is_drawn_with_bullets_and_indent` の手本の位置）: `● 箇条書き1`、`  段落1`、`  ○ 箇条書き2`、`    段落2`、`    ▸ 箇条書き2-1`、`    ▸ 箇条書き2-2`、`      段落2-2`、`1. 箇条書き1`、`2. 箇条書き2`、`  1. 箇条書き2-1`、`    1. 箇条書き2-1-1`（番号付きも 2 桁の字下げ）。`### wi54 見出し3` の後のリストが `● リストの項目`、字下げした ```` ``` ````・`let in_list = 1;`・```` ``` ````、`● 二つ目の項目`。`● スクロール確認の行 01` 〜 `● スクロール確認の行 10`。`- ` で始まる行がない。`wi54 最後の行` が本文の領域の最下行（`sed -n 19p`）に出た後は画面が変わらない | 画面のテキスト（`sed -n 11,19p`、`sed 's/^│//; s/ *│$//'`）。最後の2つの画面の `diff` が何も出さない |
| L2 コメントの本文 | `hc keys "$TT" tab`、0.8 秒後に `l2-comment-top`。`down` を6回ずつ送り、そのたびに 0.8 秒後に `l2-cstep<n>` を保存して本文の行をつなぐ（画面が変わらなくなるまで。20 回まで。`l2-comment-body-all.txt`）。`pagedown pagedown`、`l2-comment-end` | L1 と同じリストの形。最後に `wi54 最後の行` がパネルの最下行に出て、それより進まない | 画面のテキスト（`sed -n 18,23p`） |
| L3 広い pane（140 列） | `hc keys "$TT" q`。pane を 140 桁以上にする（Work Item #54 の節の M6 と同じ。`pane.resize` か `pane.zoom`）。`hc send "$TT" "clear; stty rows 25 cols 140; stty size; $BLT"`、4秒後に `enter`、3秒後に `l3a-wide`。`pagedown` を1回ずつ送って `l3-pd<n>`（画面が変わらなくなるまで）。`pageup` を10回、`l3-top`。L1 と同じく `down` 9回ずつで `l3-step<n>` をつないで `l3-detail-body-all.txt`。`q` | L1 と同じリストの形（140 桁でも字下げの桁は同じ 2 桁ずつ）。`wi54 最後の行` が最下行 | `stty size` の桁と画面のテキスト |
| L4 `NO_COLOR` | `hc send "$TT" "clear; stty rows 25 cols 100; NO_COLOR=1 $BLT"`、4秒後に `enter`、3秒後に `l4a-no-color`。L1 と同じく `down` 9回ずつで `l4-step<n>` をつないで `l4-detail-body-all.txt`（画面が変わらなくなるまで） | 1行目が `[<種別>] $M …`（色なし）。L1 と同じリストの形（`●`/`○`/`▸`、`1.`、2 桁ずつの字下げ） | 画面のテキスト |
| L5 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`l5-after-q` | `bl exit=0` | 画面 |
| L6 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、M の詳細とコメントを leaf の同じ本文と見比べる。`NO_COLOR=1 bl` でも開く | 記号と箇条書きの字下げは leaf と同じ形で読みやすい。番号付きの字下げは leaf と違い箇条書きと同じ 2 桁にしたので、その形で読みやすいかを見る。番号に色（緑）があり、記号は色なし。`NO_COLOR` では色がない。最終受入 | ユーザーの目視。Agent の確認で代替しない |

長い項目の折り返し: `wi54-body.md` のリストには 98 桁（140 列では 138 桁）を超える項目がないので、折り返した行の字下げは実端末では確かめない（課題を新しく作らない）。自動テスト `markdown_long_list_items_wrap_with_indent`（全角を含む長い項目と入れ子の項目の折り返し）、`markdown_long_numbered_list_items_wrap_with_two_column_indent`（`9.`・`10.` の長い項目の 1 行目が幅に収まり、続きの行が 2 桁）と `detail_body_scrolls_to_the_last_line_of_a_long_wrapped_list`（折り返しを含めたスクロールの上限）が保証する。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる。L3 で広げた幅は pane と一緒に消える）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`l1-detail-body-all.txt`、`l2-comment-body-all.txt`、`l3-detail-body-all.txt`、`l4-detail-body-all.txt`、`wi54-body.md`、`text-formatting-rule.txt`、`view-m.*`、`comments-m.*`、`pane.txt`（L3 の幅）、`source.txt`、`record.md`。`record.md` に、課題キー M と、それを作った #54 の run、本文の一致の結果、各ケースの期待と観測（手本の例の行、コードブロックの字下げ、スクロール確認の行、最後の行の位置、`bl exit=`）、L3 の幅、429 の有無、未確認の範囲（色、長い項目の折り返し、L6）を書く。

### 注意

- 課題とコメントは作らない。M の本文が `wi54-body.md` と違うときは BLOCKED として止まり、作り直さない。
- 色は `hc read` で見えない。番号の色、記号が無色、`NO_COLOR` で色がないこと、項目の中の自動リンクの色は自動テストが保証する: `tui::view::tests::markdown_top_level_list_is_drawn_with_bullets_and_indent`、`markdown_list_numbers_are_colored_and_start_from_the_source_number`、`markdown_list_items_keep_tasks_loose_lazy_code_and_tables`、`markdown_long_list_items_wrap_with_indent`、`markdown_long_numbered_list_items_wrap_with_two_column_indent`、`markdown_lists_inside_quotes_stay_and_autolinks_are_colored_in_items`、`markdown_footnotes_resolve_across_lists`、`detail_body_scrolls_to_the_last_line_of_a_long_wrapped_list`。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #55: Markdown の本文のコードブロック

- 担当: C1〜C6 と C8 は Agent（Worker が実行し、Root が自分で再実行して照合する）。C7（truecolor の端末で背景色・見出しの色と leaf に近い読みやすさ、TS・TSX・C# のコードの色の目視、Plan 全体の最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。課題の本文の確認は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: Work Item #54 の節で作った課題 M を再利用し、新しい課題は作らない。M のキーは Map に書かず、実行時に `M=<キー>` で指定する（キーは #54・#56・#55 の節の run の `record.md`。git 管理外）。再計画 3（2026-12-07）で、M に下の `wi55-comment.md` のコメントを `bl-cli issue comment add "$M" --body-file` で1件だけ足す（M のコメントが `wi54-body.md` の1件だけのときだけ。足した後の run では足さない）。`bl` は GET だけ。
- 前提: Work Item #56 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key、先頭のプロジェクトの `textFormattingRule` が `markdown`、M の本文が今の `wi54-body.md` と一致。なければ BLOCKED。tmux で代用しない。課題を作り直さない）。M のコメントは古い順に2件で、1件目が `wi54-body.md`、2件目が `wi55-comment.md` と一致する（コメントを足す前は1件目だけ）。違えば BLOCKED。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末、端末の大きさと本文の領域の行の取り出し方は Work Item #56 の節と同じ（`stty rows 25 cols 100`。詳細の本文は 98 桁 x 9 行で `sed -n 11,19p`、コメントにフォーカスがあるときの本文は `sed -n 18,23p`。`PgDn` は 10 行進む）。
- 動作（設計書「本文の表示」>「Markdown の見た目」のコードブロック）: 一番外のコードブロックは、色ありのとき本文の幅いっぱいに背景を塗り、左右 1 桁の余白、上の行に言語名（なければ背景だけの行）、下に背景だけの行 1 行を出す。長い行は余白と背景を保って文字の位置で折り返す（表示幅で数える）。言語名は info string の最初の語を別名の表（`csharp` → C#。大文字小文字を区別しない。表はこの 1 つだけ）で置き換えてから、two-face の文法の集合（bat の文法。TypeScript・TSX・C# を含む）で探し、見つかれば syntect で前景を色付けする。言語名の行には原文の語を出す。`NO_COLOR` では今と同じ ```` ``` ```` の行で囲む。リストと引用の中のコードは今の表示。初めてコードブロックを描くときに文法と配色を読み、色付けの結果は保持する。

`wi54-body.md` の一番外のコードブロックは ```` ```rust ```` の1行（表示幅 115 桁）。100 列（本文 98 桁、中身 96 桁）では2行に折り返す: 1行目 `fn main() { let long_line = "wi54 長い行 0123456789 0123456789 0123456789 0123456789 0123456789`、2行目 `0123456789 末尾"; }`。140 列（本文 138 桁、中身 136 桁）では折り返さない。

### 準備

Work Item #56 の節の準備のうち、`$T/wi54-body.md` を Map から作り、`M=<キー>`、`view-m` で本文の一致を確かめるところまで同じ（`comments-m` の確かめ方は下で置き換える）。続けて:

```sh
cat > "$T/wi55-comment.md" <<'MD'
wi55 TypeScript と C# のコードブロック

```ts
const count: number = 1; // ts
export function greet(name: string): string { return "hi " + name; }
```

```tsx
const App = () => <div className="app">{count}</div>; // tsx
export default App;
```

```csharp
public class Greeter { // csharp
    public string Greet(string name) => $"hi {name}";
}
```

```cs
public static int Twice(int n) { return n * 2; } // cs
```

wi55 最後の行
MD
cp "$T/wi55-comment.md" "$EV/wi55-comment.md"
$R "$EV" comments-before "$BL" issue comment list "$M" --order asc --json
N=$(jq '.items | length' "$EV/comments-before.stdout")
C1=$(jq --rawfile b "$T/wi54-body.md" '.items[0].content == $b' "$EV/comments-before.stdout")
# コメントが wi54-body.md の1件だけなら1件だけ足す。2件なら足さない（前の run で足した）
if [ "$N" = 1 ] && [ "$C1" = true ]; then $R "$EV" comment-add "$BL" issue comment add "$M" --body-file "$T/wi55-comment.md" --json; fi
$R "$EV" comments-m "$BL" issue comment list "$M" --order asc --json
jq --rawfile a "$T/wi54-body.md" --rawfile b "$T/wi55-comment.md" \
  '(.items | length) == 2 and .items[0].content == $a and .items[1].content == $b' "$EV/comments-m.stdout"   # true（でなければ BLOCKED）
```

コメントを足すと M の更新日時が変わり、M は課題一覧の先頭に来る（他の課題が後で更新されたときは `down` で選ぶ）。詳細を開くとコメントのパネルは最新の `コメント 2/2`（`wi55-comment.md`）を出す。`wi54-body.md` のコメント（`コメント 1/2`）へは、コメントのパネルで `←` で移る。

### C. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| C1 詳細のコードブロック（色あり、100 列） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && stty size && $BLT"`、4秒後に `c1a-list`。M を選び、`hc keys "$TT" enter` の直前と、詳細の本文（`wi54 見出し1`）が画面に出た時刻を 0.1 秒ごとの `hc read` で記録する（`c1-open-time.txt`。起動後の初回の詳細を開くときの遅れ。API の取得を含む）。`c1b-detail`。続けてコメントのパネルのタイトルが `コメント 2/2` になるまで 0.1 秒ごとに `hc read` で待ち、その時間を `c1-comment-time.txt` に記録して `c1c-comment-loaded`（debug build では TS のコメントの最初の色付けが数秒かかり、その間は画面が止まるので、待たずに `down` を送ると step が進まない）。`down` を9回ずつ送るたびに 0.8 秒後に `c1-step<n>` を保存し（画面が変わらなくなるまで）、本文の領域の行をつないで `c1-detail-body-all.txt` | 区切り線の `─` の行の後、空行を挟んで: `│ rust`（左の余白 1 桁の言語名の行）、`│ fn main() { let long_line = "wi54 長い行 0123456789 0123456789 0123456789 0123456789 0123456789`、`│ 0123456789 末尾"; }`（折り返した行も左の余白 1 桁）、背景だけの行（罫線を外すと空）、空行、`制御文字: \u{1b}[1m 終わり`。```` ```rust ```` の行がない。リストの中のコードは今の表示（`  ```` ``` ````、`  let in_list = 1;`、`  ```` ``` ````）。`wi54 最後の行` が本文の領域の最下行に出た後は画面が変わらない。初回の詳細を開く時間（enter から本文が出るまで）を record に書く（目安: 1 秒以内。C5 の `NO_COLOR` と比べる） | 画面のテキスト（`sed -n 11,19p`、罫線の `│` の直後の空白の数で余白を見る）。`c1-open-time.txt` |
| C2 コメントのコードブロック | C8 の後、`hc keys "$TT" left`（`コメント 1/2` へ）、0.8 秒後に `c2-comment-top`。`down` を6回ずつ送り、そのたびに `c2-cstep<n>`（画面が変わらなくなるまで。20 回まで。`c2-comment-body-all.txt`）。`pagedown pagedown`、`c2-comment-end` | パネルのタイトルが `コメント 1/2`。C1 と同じコードブロックの形。最後に `wi54 最後の行` がパネルの最下行に出て、それより進まない | 画面のテキスト（`sed -n 18,23p`）。`grep -c "コメント 1/2" c2-comment-top.screen` |
| C3 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`c3-after-q` | `bl exit=0` | 画面 |
| C4 広い pane（140 列） | pane を 140 桁以上にする（Work Item #54 の節の M6 と同じ。`pane.resize` か `pane.zoom`）。`hc send "$TT" "clear; stty rows 25 cols 140; stty size; $BLT"`、4秒後に `enter`、C1 と同じく `コメント 2/2` が出るまで待って `c4a-wide`（`c4-comment-time.txt`）。C1 と同じく `down` 9回ずつで `c4-step<n>` をつないで `c4-detail-body-all.txt`。`q` | `│ rust` の行、`│ fn main() { let long_line = "wi54 長い行 … 0123456789 末尾"; }` が1行（折り返さない）、その下に背景だけの行。`wi54 最後の行` が最下行。背景が 138 桁いっぱいかは `hc read` で見えない（自動テストとユーザーの目視） | `stty size` の桁と画面のテキスト |
| C5 `NO_COLOR` | `hc send "$TT" "clear; stty rows 25 cols 100; NO_COLOR=1 $BLT"`、4秒後に、C1 と同じく enter から本文が出るまでの時刻を記録（`c5-open-time.txt`）、`c5a-no-color`。`down` 9回ずつで `c5-step<n>` をつないで `c5-detail-body-all.txt`。`q`、`echo "bl exit=$?"`（`c5-after-q`） | 一番外のコードブロックが今の表示: ```` ```rust ````、98 桁で折り返す長い行（`fn main() { let long_line = …` の後、続きが列 0 から）、```` ``` ````。言語名だけの行と余白がない。`bl exit=0` | 画面のテキスト |
| C6 描き直しの追従 | C1 の `c1-step<n>` の取得（`down` 9回を連打し 0.8 秒後に読む）で、毎回の画面が 9 行ずつ進んでいる（キーが落ちたり遅れたりしない） | 連続する step の本文の領域が 9 行ずれて重なる | `c1-detail-body-all.txt` の行の並び |
| C8 TypeScript と C# のコメント（再計画 3） | C1 の後、`hc keys "$TT" tab`、0.8 秒後に `c8-comment-top`。`down` を6回ずつ送り、そのたびに `c8-cstep<n>`（画面が変わらなくなるまで。20 回まで。`c8-comment-body-all.txt`） | パネルのタイトルが `コメント 2/2`。`wi55 TypeScript と C# のコードブロック` の後、4 つのコードブロックが順に、左の余白 1 桁の言語名の行（` ts`、` tsx`、` csharp`、` cs`。原文の語のまま）、左の余白 1 桁のコードの行（` const count: number = 1; // ts` など、原文の行のまま）、背景だけの行（罫線を外すと空）で出て、ブロックの間に空行。```` ``` ```` の行がない。最後に `wi55 最後の行` がパネルの最下行に出て、それより進まない。色（TS・TSX・C# の複数の前景色、`csharp` と `cs` で同じ色）は `hc read` で見えないので自動テストが保証する | 画面のテキスト（`sed -n 18,23p`）。`grep -c "コメント 2/2" c8-comment-top.screen` |
| C7 利用者の端末（ユーザー） | ユーザーが truecolor の端末で `bl` を起動し、M の詳細とコメントを読む（leaf の同じ本文と見比べる）。`j`/`↓` を連打してスクロールする。`NO_COLOR=1 bl` でも開く | コードブロックの背景色が本文と見分けられ、文字が読める。言語名の行と下の空行、余白、折り返した行の背景が幅いっぱい。`rust` のコードと、`コメント 2/2` の TS・TSX・C#（`csharp` と `cs`）のコードに色があり読める。見出しの色と全体が leaf に近く読みやすい。スクロールが遅れない。`NO_COLOR` では ```` ``` ```` で色がない。Plan 全体の最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる。C4 で広げた幅は pane と一緒に消える）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`c1-detail-body-all.txt`、`c2-comment-body-all.txt`、`c4-detail-body-all.txt`、`c5-detail-body-all.txt`、`c8-comment-body-all.txt`、`c1-open-time.txt`、`c1-comment-time.txt`、`c4-comment-time.txt`、`c5-open-time.txt`、`wi54-body.md`、`wi55-comment.md`、`text-formatting-rule.txt`、`view-m.*`、`comments-before.*`、`comment-add.*`（足した run だけ）、`comments-m.*`、`pane.txt`（C4 の幅）、`source.txt`、`record.md`。`record.md` に、課題キー M と、それを作った #54 の run、本文の一致の結果、各ケースの期待と観測（言語名の行、余白、折り返し位置、背景だけの行、リストの中のコード、`NO_COLOR` の ```` ``` ````、最後の行の位置、初回の詳細を開く時間、`bl exit=`、C8 の言語名の行と余白）、コメントを足したか（足した run とコメントの ID）、C4 の幅、429 の有無、未確認の範囲（色と背景、C7）を書く。

### 注意

- 課題は作らない。コメントは準備の条件のときだけ1件足す（再計画 3 の1回だけ）。M の本文とコメントが準備の期待と違うときは BLOCKED として止まり、作り直さない。コメントを足した後は、#54 の節の M3 と #56 の節の L2（コメントのパネル）は最新の `コメント 2/2` から始まるので、`wi54-body.md` のコメントは `←` で `コメント 1/2` に移って見る。
- 色と背景は `hc read` で見えない（背景だけの行と行末の空白は空に見える）。背景が幅いっぱいで全セルに付くこと、左右の余白、言語名の行と下の空行、長い行・全角・タブの折り返し、言語名ありで複数の前景色・なしで単色、`NO_COLOR` で ```` ``` ```` と色なし、リストと引用の中は今の表示、制御文字の無害化、色付けの保持で表示が変わらないこと、スクロールの上限は自動テストが保証する: `tui::view::tests::markdown_top_level_code_block_has_background_margins_language_and_blank_line`、`markdown_code_block_wraps_long_wide_and_tab_lines_inside_margins`、`markdown_code_block_is_highlighted_only_for_a_known_language`、`markdown_code_block_is_highlighted_for_typescript_and_csharp`（`ts`・`typescript`・`tsx`・`cs`・`c#`・`csharp`・`CSharp` で複数の前景色、`csharp` と `cs` で同じ色、言語名の行は原文の語）、`markdown_code_block_highlighting_is_the_same_when_kept`、`markdown_code_block_without_color_keeps_fences_and_no_style`、`markdown_code_blocks_inside_lists_and_quotes_keep_the_current_display`、`markdown_code_block_sanitizes_control_characters_before_wrapping`、`detail_body_scrolls_to_the_last_line_of_a_long_wrapped_code_block`。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #61: 本文のリンクの一覧（`l`）から課題をたどり、URL をブラウザで開く

- 担当: K1〜K12 と K14・K15（Work Item #62。詳細の画面の `c` と `Ctrl+P`）は Agent（Worker が実行し、Root が自分で再実行して照合する）。K13（一覧からの移動と戻り、URL が既定のブラウザで実際に開くこと、詳細の画面の `Ctrl+P` と `c`）はユーザー。別のプロジェクトの課題を開いている間の `c` の禁止と `Ctrl+P` の切替は、開発用スペースのプロジェクトが 1 つなので実 Backlog では確かめず、自動テスト（「注意」）で保証する。
- Work Item #62 だけを確かめるときは、準備の G と L を再利用して（作らない、書込みしない）K14・K15 だけを行う。準備は Work Item #6 の節の準備と pane、`G=<キー> L=<キー>`（前の run の `record.md`）と `$T/work/.backlog/settings.json` だけ（`$SHIM`・`create-*`・`update-l`・`comment-l` は要らない）。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題とコメントの作成、期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。URL を開く操作は Work Item #7 の節の `open` の shim（`$SHIM`）で引数だけを見る（ブラウザは開かない）。
- 書込み: 準備で `bl-cli issue create --body-file` で行き先の課題 G（件名 `[bl-verify] wi61 行き先 <日時>`）と、リンクを並べた本文の課題 L（件名 `[bl-verify] wi61 リンク <日時>`）を1件ずつ、`bl-cli issue comment add "$L" --body-file` で L と同じ本文のコメントを1件だけ作る。K11 だけは既存の動作の確認として、詳細の画面の `c` でフォームが開くことを見て `Esc` で閉じる（送信しない）。`bl` は GET だけ。他の課題とプロジェクトの設定は変更しない。削除はできないので課題とコメントは残る。やり直すときは同じ G と L を再利用し（`G=<キー> L=<キー>`。キーは前の run の `record.md`）、作り直さない。L の本文は実行時の `spaceUrl` と G のキーを含むので、再利用するときは `view-l` で本文が今の `$T/wi61-body.md` と一致することを確かめる（違えば `bl-cli issue update "$L" --body-file` で直し、record に書く。コメントは作り直さない）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（違えば BLOCKED。Agent はプロジェクトの設定を変えない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。`$SHIM` は Work Item #7 の節と同じ。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは Work Item #54 の節と同じく `stty rows 25 cols 100` で固定する（足りなければ #54 の節と同じく `pane.resize --direction left` で広げる）。
- 動作（設計書「TUI」>「リンクをたどる」）: 詳細の画面で `l` を押すと、フォーカスのある側（詳細なら課題の本文、コメントなら表示中のコメントの本文）のリンクを「リンク」のポップアップで出す。行き先が同じものは1件、本文に出た順。課題キー・`[[KEY-1]]`・同じスペースの課題の URL（`<spaceUrl>/view/<キー>`、後ろが終わりか `#`・`?`）は同じ課題で、課題キーで出す。`[文字](URL)` と裸の同じ URL は1件で `文字 (URL)`。開いている課題自身、メールアドレス、コードの中の課題キー、`ISO-9001` は出ない。`Enter` で課題は `bl` の中で開き（取得の成功後、フォーカスは詳細、本文は先頭、コメントは最新）、URL は `open` に1つの引数で渡す。`Backspace` で1つ前の課題、`Esc` で元の課題一覧（選択の行はそのまま）。取得できない課題ではエラーを出して今の課題の表示を保ち、履歴を増やさない。最下行の案内は詳細とコメントのフォーカスで `lリンク`、履歴があるときだけ `BS戻る`。ポップアップの案内は `↑↓選択 Enter開く Esc閉じる Ctrl+C終了`（Work Item #85 以降は `↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`。ポップアップはリンク・親子・関連のタブ（#100 以降は添付も）になり、リンクは `リンク` のタブ）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）と Work Item #7 の節の `$SHIM` に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
U=$(jq -r .profiles.default.spaceUrl "$XDG_CONFIG_HOME/backlog/config.json"); U=${U%/}   # 表示しない
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
TYPE=$(jq -r '.items[0].name' "$EV/issue-type-json.stdout"); PRIO=$(jq -r '.items[0].name' "$EV/priority-json.stdout")
NOW=$(date +%Y%m%d-%H%M%S)
printf 'wi61 行き先の課題の本文（リンクなし）\n' > "$T/wi61-target.md"
$R "$EV" create-g "$BL" issue create -p "$P" --title "[bl-verify] wi61 行き先 $NOW" --issue-type "$TYPE" --priority "$PRIO" --body-file "$T/wi61-target.md" --json
G=$(jq -r .issueKey "$EV/create-g.stdout")
$R "$EV" create-l "$BL" issue create -p "$P" --title "[bl-verify] wi61 リンク $NOW" --issue-type "$TYPE" --priority "$PRIO" --body-file "$T/wi61-target.md" --json
L=$(jq -r .issueKey "$EV/create-l.stdout")
# 本文（L 自身のキー、spaceUrl を含むので L を作った後に組み立てる）
cat > "$T/wi61-body.md" <<MD
wi61 リンクの一覧

裸の $G と括弧の [[$G]] と日本語に続く課題${G}を参照、重複の $G
自分自身の $L と存在しない番号 $P-99999999 と ISO-9001 と [[ISO-9001]]
[資料](https://example.com/wi61/doc) と裸の https://example.com/wi61/doc と https://example.com/wi61/other
メールアドレス wi61@example.com とコードの \`$P-88888888\` と \`https://example.com/wi61/code\`

同じスペースの課題の URL $U/view/$G#comment-1 と $U/view/$P-77777777
MD
$R "$EV" update-l "$BL" issue update "$L" --body-file "$T/wi61-body.md" --json
$R "$EV" comment-l "$BL" issue comment add "$L" --body-file "$T/wi61-body.md" --json
$R "$EV" view-l "$BL" issue view "$L" --json
jq --rawfile b "$T/wi61-body.md" '.description == $b' "$EV/view-l.stdout"   # true
jq --rawfile b "$T/wi61-body.md" '.content == $b' "$EV/comment-l.stdout"    # true
$R "$EV" view-g "$BL" issue view "$G" --json
sed "s#$U#https://<host>#g" "$T/wi61-body.md" > "$EV/wi61-body.md"   # 証拠には host を伏せて残す
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

`create-l` は先に仮の本文で作り、自分のキー `$L` と `spaceUrl` を入れた本文で `update-l` する（課題キーは作るまで分からない）。`update-l`・`comment-l`・`view-l` の `.stdout` は `spaceUrl` を含むので、手順 4 の確かめで host を伏せる（`sed -i '' "s#$U#https://<host>#g"`）。

期待のポップアップ（L の詳細で `l`。`$P-77777777` は一覧にあるプロジェクトの同じスペースの課題の URL なので課題として出る）の行は、上から次の順で、これだけ:

1. `$G`（裸、`[[ ]]`、日本語に続く形、重複、`$U/view/$G#comment-1` が1件にまとまる）
2. `$P-99999999`
3. `資料 (https://example.com/wi61/doc)`（裸の同じ URL と1件）
4. `https://example.com/wi61/other`
5. `$P-77777777`

出ないもの: `$L`（開いている課題）、`ISO-9001`、`wi61@example.com`、`$P-88888888`、`https://example.com/wi61/code`。ポップアップの行は `grep -E '^│ *│(> |  )[^ ]' <画面>` で取り出し（Work Item #85 以降はポップアップの高さが本文の高さ（最大 20 行）に固定で、行の下に空の行が続くので、`> ` か空白 2 つの後ろが空白の行を除く）、`sed -E 's/^│ *│(> |  )//; s/ *│ *│$//'` で罫線を外して比べる。

### K. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| K1 一覧（詳細） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && PATH=$SHIM:\$PATH $BLT"`、4秒後に `k1a-list`（先頭行が `$L`、2行目が `$G`）。`hc keys "$TT" enter`、3秒後に `k1b-detail`。`hc keys "$TT" l`、1秒後に `k1c-popup` | k1b: 「詳細 $L」、最下行が `lリンク` を含み `BS戻る` を含まない。k1c: 「リンク」のポップアップに上の期待の5行がその順で、先頭に `> `。出ないものがない。最下行が ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`（Work Item #85 以降。枠の上は ` リンク - 親子 - 関連 `、Work Item #100 以降は ` リンク - 親子 - 関連 - 添付 `） | 画面のテキスト。ポップアップの行と期待の比較 |
| K2 課題をたどる | `hc keys "$TT" enter`（1行目の `$G`）、3秒後に `k2-followed` | 「詳細 $G」、件名が `[bl-verify] wi61 行き先 …`、本文が `wi61 行き先の課題の本文（リンクなし）`。コメントのパネルは `コメントはありません`。最下行に `BS戻る`。ヘッダーと課題一覧のプロジェクトは変わらない | 画面のテキスト |
| K3 リンクのない課題 | `hc keys "$TT" l`、1秒後に `k3-no-links`。`hc keys "$TT" esc` | ポップアップが開き（Work Item #85 以降。それ以前は開かずに最下行に ` リンクがありません`）、リンクのタブに `ありません` の 1 行。最下行はポップアップの案内（` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`）で、知らせはない。前の K1 で最後に見たタブがリンクのタブでなければそのタブから開くので、`[` で `リンク` のタブへ移ってから見る | 画面のテキストと最下行 |
| K4 `Backspace` | `hc keys "$TT" backspace`、3秒後に `k4a-back`。もう一度 `backspace`、1秒後に `k4b-back-empty` | k4a: 「詳細 $L」（本文の先頭 `wi61 リンクの一覧`）、最下行に `BS戻る` がない。k4b: 変わらない | 画面のテキスト |
| K5 存在しない番号 | `hc keys "$TT" l down enter`（2行目の `$P-99999999`）、3秒後に `k5-not-found`。`hc keys "$TT" backspace`、1秒後に `k5b-no-history` | k5: 「詳細 $L」と本文、コメントのパネルの表示はそのまま。最下行に `API エラー:` で始まるエラー（課題がない）。k5b: 何も変わらない（履歴が増えていない） | 画面のテキスト |
| K6 URL を開く | `hc keys "$TT" l down down enter`（3行目の `資料 (…)`）、1秒後に `k6-open`。`cp "$SHIM/argv.txt" "$EV/k6-argv.txt"` | `k6-argv.txt` が `1` と `https://example.com/wi61/doc` の2行（引数が1つ）。最下行にエラーがない。表示は「詳細 $L」のまま | ファイルの内容 |
| K7 同じスペースの課題の URL | 準備の本文の `$U/view/$G#comment-1` は K1 で `$G` にまとまっている（`$G` の行が1つだけで URL の行がない）。`hc keys "$TT" l down down down down enter`（5行目の `$P-77777777`）、3秒後に `k7-space-url` | k7: `open` は呼ばれない（`$SHIM/argv.txt` が K6 のまま）。最下行に `API エラー:`（存在しない番号の課題として `bl` の中で開こうとした）、表示は「詳細 $L」のまま | 画面と `argv.txt` |
| K8 コメントのフォーカス | `hc keys "$TT" tab`、1秒後に `hc keys "$TT" l`、1秒後に `k8-comment-popup`。`hc keys "$TT" esc` | ポップアップの行が K1 と同じ5行（コメントの本文は L と同じ）。`esc` でポップアップが閉じ、コメントのフォーカスのまま | 画面のテキスト |
| K9 `Esc` で一覧へ、選択の行 | `hc keys "$TT" shift+tab l enter`（`$G` へ）、3秒後に `hc keys "$TT" esc`、1秒後に `k9-list` | 課題一覧で選択（`> `）が先頭の `$L` の行（たどった `$G` ではない）。ページと件数は k1a と同じ | 画面の `> ` の行 |
| K10 `c` は今のまま | `hc keys "$TT" enter`（`$L` を開く）、3秒後に `hc keys "$TT" c`、2秒後に `k10-create`、`hc keys "$TT" esc` | 作成のフォームが開く（課題一覧のプロジェクト）。`esc` で閉じる（送信しない） | 画面のテキスト |
| K11 `q` で終了 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`k11-after-q` | `bl exit=0` | 画面 |
| K12 `NO_COLOR` | `hc send "$TT" "clear; NO_COLOR=1 PATH=$SHIM:\$PATH $BLT"`、4秒後に `enter`、3秒後に `l`、1秒後に `k12-no-color-popup`。`hc keys "$TT" esc q`、`echo "bl exit=$?"` | ポップアップの行が K1 と同じ5行。`bl exit=0` | K1 と同じ比較 |
| K13 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、L の詳細で `l` から G へたどり、`Backspace` と `Esc` で戻る。URL を選んで既定のブラウザで開く。詳細の画面で `Ctrl+P` を開いて `Esc` で戻り、`c` を押す。自分のスペースで別のプロジェクトの課題へたどり、`c` を押し、`Ctrl+P` を開いて `Enter` を押す | 移動と戻りが期待どおり。URL がブラウザで開く。`Ctrl+P` のポップアップの下に詳細の画面が残り、`Esc` で詳細の画面へ戻る。同じプロジェクトの課題なら `c` で作成のフォームが開く。別のプロジェクトの課題では `c` で禁止の文（プロジェクトが違うので作成できません…）が出て、`Ctrl+P` のカーソルがその課題のプロジェクトにあり、`Enter` でそのプロジェクトの課題一覧へ切り替わる。最終受入 | ユーザーの目視。Agent の確認で代替しない |
| K14 たどった先の `c`（#62） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に一覧で `$L` の行を選んで `enter`（行の位置は画面から数える）、3秒後に `hc keys "$TT" l enter`（1行目の `$G` へ）、3秒後に `k14a-followed`。`hc keys "$TT" c`、2秒後に `k14b-create`。`hc keys "$TT" esc`、1秒後に `k14c-closed` | k14a: 「詳細 $G」と `BS戻る`。k14b: 「課題の作成 $P」のフォームが開き、最下行に `プロジェクトが違う` の文がない。k14c: フォームが閉じ「詳細 $G」に戻る（送信しない。何も入力していないので破棄の確認は出ない） | 画面のテキスト |
| K15 詳細の画面の `Ctrl+P`（#62） | K14 の続き（詳細のフォーカス）。`hc keys "$TT" ctrl+p`、3秒後に `k15a-popup-detail`。`hc keys "$TT" esc`、1秒後に `k15b-back-detail`。`hc keys "$TT" tab ctrl+p`、3秒後に `k15c-popup-comments`。`hc keys "$TT" esc`、1秒後に `k15d-back-comments`。`hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`k15e-after-q` | k15a/k15c: 「プロジェクト」のポップアップが開き、カーソル（`> `）が `($P)` の行。ポップアップの外に「詳細 $G」のパネルとコメントのパネルが残る（課題一覧の「課題 $P」の枠は出ない）。最下行が ` 文字で絞り込み ↑↓選択 Enter開く Esc消す/閉じる Ctrl+C終了`。k15b: ポップアップが閉じ「詳細 $G」、最下行が詳細の案内（`Tab切替`、`BS戻る`）。k15d: コメントのフォーカスの案内（`Tab切替`、`BS戻る`。Work Item #78 以降）。k15e: `bl exit=0` | 画面のテキスト |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4（`spaceUrl` の host が証拠にないこと。`update-l`・`comment-l`・`view-l` の `.stdout` と `.cmd` は手順の中で伏せる）、手順 5。

### 証拠

`*.screen`、`wi61-body.md`（host を伏せたもの）、`text-formatting-rule.txt`、`create-g.*`、`create-l.*`、`update-l.*`、`comment-l.*`、`view-l.*`、`view-g.*`、`*-json.*`、`k6-argv.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー G と L、各ケースの期待と観測（ポップアップの行、たどった課題の詳細のタイトル、`BS戻る` の有無、エラーの文、`argv` の形、一覧の選択の行、`bl exit=`）、429 の有無、未確認の範囲（色、実際のブラウザ、別のプロジェクトの課題、書込みの後の選択の行、古い応答）を書く。

### 注意

- 作る課題は G と L の2件、コメントは L に1件だけ。やり直すときは同じ G と L を使う。
- 画面では観測できない保証は自動テストが担う: リンクの抽出とまとめ方（`tui::markdown::tests::body_links_*`。Backlog 記法のプロジェクトは自動テストだけ）、状態の遷移（`tui::state::tests::link_popup_*`、`following_an_issue_link_opens_it_after_the_detail_arrives_and_backspace_goes_back`、`issue_that_cannot_be_fetched_keeps_the_current_issue_and_history`、`old_responses_do_not_replace_the_shown_issue_after_following`、`following_links_keeps_the_issue_list_and_esc_returns_to_the_row_it_was_opened_from`、`write_after_following_reselects_the_row_the_issue_list_opened`、`search_and_project_switch_discard_the_history`、`choosing_a_url_link_opens_it_in_the_browser`）、描画（`tui::view::tests::link_popup_*`、`detail_footer_shows_links_and_back_only_with_history_within_100_columns`）。Work Item #62 の別のプロジェクトの課題を開いている間の `c` の禁止と `Ctrl+P` の切替（実 Backlog では未確認）: `tui::state::tests::create_on_detail_screen_is_refused_while_the_opened_issue_is_in_another_project`、`project_popup_on_detail_screen_points_at_the_opened_issue_project_and_switches`、`esc_in_project_popup_opened_on_detail_screen_returns_to_the_previous_focus`、`issue_list_refetched_during_project_popup_on_detail_screen_keeps_the_opened_row`、`project_popup_switches_project_or_closes_for_the_shown_one`、描画 `tui::view::tests::project_popup_opened_on_detail_screen_is_drawn_over_the_detail_screen`。
- 本文の `$U`（`spaceUrl`）は画面にも出ない（ポップアップは同じスペースの課題の URL を課題キーで出す）。出たら host を伏せる。

## Work Item #67: リンクの一覧（`l`）の画像の行と、`Enter` でブラウザで開く

- 担当: M1〜M5・M7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。M8（ブラウザで実際に画像が出ること）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。画像を開く操作は Work Item #7 の節の `open` の shim（`$SHIM`）で引数だけを見る（ブラウザは開かない）。
- 書込み: なし。読取りだけ（課題・コメント・添付は作らない。Agent は添付をアップロードできない）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`perl`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（違えば BLOCKED）。新しい 100 件に「`attachments` があり、`description` がいずれかの添付の `name` を `![…][name]` か `![…](name)` で参照する課題」がある（なければ、ユーザーに画像を貼った課題の用意を頼んで BLOCKED）。既存のリンクの行の比較（M5）には Work Item #61 の節の課題 L と G（件名 `[bl-verify] wi61 リンク …`・`[bl-verify] wi61 行き先 …`）を使う（なければ M5 は未確認と record に書く。作らない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、`$BLT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。`$SHIM` は Work Item #7 の節と同じ。host を伏せる手順とポップアップの行の取り出しは Work Item #61 の節と同じ。端末の大きさは `stty rows 25 cols 100` で固定する。`GET /issues/:key` を課題ごとに連打すると 429 になるので、課題を探すのは一覧の応答（`issue list --json`）だけで行う。
- 動作（設計書「TUI」>「本文の画像」の「リンクの一覧（`l`）に出す」）: Markdown のプロジェクトで、課題の本文と表示中のコメントの本文の画像を、他のリンクと同じく本文の順に、課題の添付（名前が `attachments[].name` と一致。#110 以降は NFC に揃えて比べる。大文字と小文字は区別）は `画像: <ファイル名>`、外部の `http`・`https` の画像は `画像: <URL>` の行で出す。同じ添付は 1 件。添付にない名前の画像とコードの中の画像は出ない。`Enter` で、添付は `<spaceUrl>/ViewAttachmentImage.action?attachmentId=<id>`、外部はその URL を `open` に 1 つの引数で渡す。コメントの画像も開いている課題の添付から引く。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）と Work Item #7 の節の `$SHIM` に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
U=$(jq -r .profiles.default.spaceUrl "$XDG_CONFIG_HOME/backlog/config.json"); U=${U%/}   # 表示しない
# bl は本文と添付の名前を NFC に揃えて比べる（#110）。jq は揃えられないので、比べる前の JSON を揃える
nfc() { perl -MUnicode::Normalize -CSD -pe '$_ = NFC($_)'; }
"$BL" issue list -p "$P" --status all --limit 100 --json | nfc > "$T/list.json"   # spaceUrl を含みうるので $EV に置かない
# 本文 $d の画像の行き先を本文の順に、添付の名前 $names と一致するものは名前、http(s) は URL で出す（重複は最初だけ）
IMG='def imgs($d; $names): [$d | scan("!\\[[^\\]]*\\](?:\\[([^\\]]+)\\]|\\(([^)\\s]+)\\))") | (.[0] // .[1])] | map(select(. as $x | ($names | index($x)) or test("^https?://"))) | reduce .[] as $x ([]; if index([$x]) then . else . + [$x] end);'
I=$(jq -r "$IMG"' [.items[] | (.description // "") as $d | select(imgs($d; [(.attachments // [])[].name]) | length > 0)][0].issueKey // empty' "$T/list.json")
[ -n "$I" ] || echo BLOCKED   # 画像を参照する課題がない
IDX=$(jq -r --arg i "$I" '[.items[].issueKey] | index($i)' "$T/list.json")   # 課題一覧での行（0 始まり）
jq -r --arg i "$I" "$IMG"' .items[] | select(.issueKey==$i) | imgs(.description // ""; [(.attachments // [])[].name]) | .[] | "画像: \(.)"' "$T/list.json" > "$EV/m1-expected.txt"
jq -r --arg i "$I" "$IMG"' .items[] | select(.issueKey==$i) | (.attachments // []) as $a | imgs(.description // ""; [$a[].name])[0] as $n | $a[] | select(.name==$n) | .id' "$T/list.json" > "$T/m2-id.txt"   # 1行目の添付の id
"$BL" issue comment list "$I" --json | nfc > "$T/comments.json"   # 最新が先頭（bl のコメントのパネルが最初に出す 1 件）
jq -r --arg i "$I" "$IMG"' ([.items[] | select(.issueKey==$i) | (.attachments // [])[].name]) as $n | input | .items[0].content // "" | imgs(.; $n) | .[] | "画像: \(.)"' "$T/list.json" "$T/comments.json" > "$EV/m4-expected.txt"   # 空ならコメントの画像は未確認
L=$(jq -r '[.items[] | select(.summary | startswith("[bl-verify] wi61 リンク "))][0].issueKey // empty' "$T/list.json")
G=$(jq -r '[.items[] | select(.summary | startswith("[bl-verify] wi61 行き先 "))][0].issueKey // empty' "$T/list.json")
LIDX=$(jq -r --arg l "$L" '[.items[].issueKey] | index($l)' "$T/list.json")
printf '%s\n' "$G" "$P-99999999" "資料 (https://example.com/wi61/doc)" "https://example.com/wi61/other" "$P-77777777" > "$EV/m5-expected.txt"   # Work Item #61 の節の期待の 5 行
echo "I=$I IDX=$IDX L=$L G=$G LIDX=$LIDX" >> "$EV/record.md"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
# ポップアップの行（「リンク」の枠の上端と下端の間）。Work Item #61 の節の grep は、左の罫線の桁に本文の文字（`!` など）が
# 重なる行と、本文の全角の文字がポップアップの左の罫線を潰した行（`│裸  資料 …`）を落とすので、枠の間の行を取って左を外す。
# Work Item #85 以降はポップアップの高さが固定（本文の高さ、最大 20 行）で行の下に空の行が続くので、`> ` か空白 2 つの後ろが空白の行は出さない
rows() { awk '/┌ リンク /{f=1;next} /└─/{f=0} f' "$1" | sed -nE 's/^│([^│]?│|[^ │])(> |  )([^ ])/\3/p' | sed -E 's/ *│[ ─]*│$//'; }
downs() { n=0; while [ "$n" -lt "$1" ]; do printf 'down '; n=$((n+1)); done; }   # `down` を n 回（macOS の `seq 1 0` は逆順に数えるので使わない）
```

`rows` は `.screen` の 1 つのポップアップだけを対象にする（ポップアップを開いた画面で使う）。行は幅（100 桁では 92 桁）に入らなければ末尾が `…` になる。そのときは、期待の行の先頭が `…` の前と一致すればよい（`m1-expected.txt` と `rows` の出力を 1 行ずつ比べる）。

### M. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| M1 本文の画像の行 | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && PATH=$SHIM:\$PATH $BLT"`、4秒後に `hc keys "$TT" $(downs $IDX) enter`、3秒後に `m1a-detail`。`hc keys "$TT" l`、1秒後に `m1b-popup` | m1a: 「詳細 $I」。本文は今の文字表示のまま（`![image][…]` の文字。画像を取得しない）。m1b: 「リンク」のポップアップに、`m1-expected.txt` の行がその順で（画像以外のリンクがあればその間に本文の順で）、同じ添付は 1 件、先頭に `> ` | `rows "$EV/m1b-popup.screen" \| grep '^画像: '` と `m1-expected.txt` の比較 |
| M2 添付の画像を開く | ポップアップの 1 行目（`m1-expected.txt` の 1 行目）が選ばれた状態で `hc keys "$TT" enter`、1秒後に `m2-open`。`sed -E 's#^https://[^/]+/#https://<host>/#' "$SHIM/argv.txt" > "$EV/m2-argv.txt"` | `m2-argv.txt` が `1` と `https://<host>/ViewAttachmentImage.action?attachmentId=<id>` の 2 行。id は `$T/m2-id.txt` と同じ。host は `$U` と同じ。`apiKey` を含まない。最下行にエラーがなく、表示は「詳細 $I」のまま | `[ "$(sed -n 2p "$SHIM/argv.txt")" = "$U/ViewAttachmentImage.action?attachmentId=$(cat "$T/m2-id.txt")" ] && echo URL_MATCH`（値は表示しない）、`grep -c apiKey "$SHIM/argv.txt"` が 0 |
| M3 `NO_COLOR` | `hc keys "$TT" q`、`hc send "$TT" "clear; NO_COLOR=1 PATH=$SHIM:\$PATH $BLT"`、4秒後に M1 と同じキー、`l`、1秒後に `m3-no-color-popup` | ポップアップの行が m1b と同じ | `diff <(rows m1b-popup.screen) <(rows m3-no-color-popup.screen)` |
| M4 コメントの画像 | `hc keys "$TT" esc tab l`、1秒後に `m4-comment-popup`。`hc keys "$TT" esc` | `m4-expected.txt` が空でなければ、ポップアップの `画像: ` の行がそれと同じ（コメントの画像も課題の添付から引く）。空なら「コメントに添付の画像がなく未確認」と record に書く（作らない） | M1 と同じ比較 |
| M5 既存のリンクの行 | `$L` が空なら未確認と record に書いて飛ばす。`hc keys "$TT" q`、`hc send "$TT" "clear; PATH=$SHIM:\$PATH $BLT"`、4秒後に `hc keys "$TT" $(downs $LIDX) enter`、3秒後に `l`、1秒後に `m5-links-popup` | ポップアップの行が `m5-expected.txt` の 5 行と同じ（画像の行はない。Work Item #61 の K1 と同じ） | `diff <(rows m5-links-popup.screen) m5-expected.txt` |
| M7 `q` で終了 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`m7-after-q` | `bl exit=0` | 画面 |
| M8 利用者の端末（ユーザー） | ユーザーが自分の端末で画像を貼った課題の詳細で `l` を押し、`画像: …` の行で `Enter` | 既定のブラウザで添付の画像が開く（ブラウザのログインを使う）。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4（`spaceUrl` の host と API key が証拠にないこと）、手順 5（`$T` を消すので `list.json`・`comments.json`・`m2-id.txt` も消える）。

### 証拠

`*.screen`、`text-formatting-rule.txt`、`m1-expected.txt`、`m4-expected.txt`、`m5-expected.txt`、`m2-argv.txt`（host を伏せたもの）、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$I`・`$L`・`$G`、各ケースの期待と観測（ポップアップの行、`URL_MATCH`、argv の行数、期待の id と一致したか（id は `record.md` に残してよい）、`bl exit=`）、429 の有無、未確認の範囲（外部の画像、コメントの画像がなければその旨、実際のブラウザ）を書く。

### 注意

- 書込みはしない。データは実行時に一覧の応答から探し、課題キーと添付の id はこの節に書かない。
- 外部の画像は実 Backlog では確かめず（書込みをしない）、自動テスト `choosing_an_image_link_opens_the_attachment_image_or_the_external_url`、`body_links_mixes_images_with_links_in_body_order_and_lists_an_attachment_once` で保証する。
- 画面では観測できない保証は自動テストが担う: 抽出（`tui::markdown::tests::body_links_mixes_images_with_links_in_body_order_and_lists_an_attachment_once`、`body_links_keeps_other_references_unresolved_and_matches_names_case_sensitively`、`body_links_picks_images_in_lists_quotes_and_sentences_but_not_in_code`、`body_links_of_backlog_notation_pick_no_images`）、添付の読取り（`tui::state::tests::parse_issue_detail_takes_attachments`）、`Enter` の URL（`choosing_an_image_link_opens_the_attachment_image_or_the_external_url`）、行の形（`tui::view::tests::link_popup_shows_images_as_image_lines_sanitized_and_cut_to_the_width`）。

## Work Item #68: リンクの一覧（`l`）の画像を `d` で保存する

- 担当: D1〜D6 は Agent（Worker が実行し、Root が自分で再実行して照合する）。D7（利用者の `~/Downloads` に保存され、画像として開けること）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: Backlog への書込みはなし（読取りだけ。課題・コメント・添付は作らない）。ファイルは隔離した `HOME`（`$T/home`）の `Downloads` にだけ書く。利用者の `~/Downloads` には書かない。
- 前提: Work Item #67 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key、先頭のプロジェクトが `markdown`、添付の画像を本文で参照する課題 `$I`。なければ BLOCKED。tmux で代用しない）。`cmp` と `shasum` がある。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、`$BLT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。`$I`・`$IDX`・`m1-expected.txt`・`rows`・`downs` は Work Item #67 の節の準備をそのまま使う（`$SHIM`、`m4`・`m5` の行は要らない）。端末の大きさは `stty rows 25 cols 100` で固定する。
- 隔離: pane のシェルで `HOME=$T/home` にしてから `bl` を起動する（`XDG_CONFIG_HOME`・`XDG_STATE_HOME` は Work Item #6 の節のとおり `$T` の下のまま。`HOME` を変えても設定と状態ファイルの場所は変わらない）。
- 動作（設計書「TUI」>「本文の画像」の `d`）: ポップアップで選んだ行が添付の画像のときだけ、`d` で `$HOME/Downloads` に添付の名前の最後の部分（`/` より後ろ）で保存し、ポップアップを開いたまま最下行に ` 保存しました: <パス>` を出す。同じ名前があれば上書きせず `名前 (1).拡張子` と番号を付ける。`$HOME/Downloads` がなければ作らずにエラー。ほかの行の `d` は何もしない。ポップアップの案内は添付の画像の行の選択時だけ ` ↑↓選択 []タブ Enter開く dダウンロード y記述をコピー Esc閉じる Ctrl+C終了`、ほかの行では ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`（`[]タブ` は Work Item #85 以降。関連のタブの `d` は #89 以降は解除、添付のタブの `d` は #100 以降は保存。`y記述をコピー` は #117 以降）。

### 準備

Work Item #67 の節の準備（`$I`、`$IDX`、`m1-expected.txt`、`rows`、`downs`、`$T/work/.backlog/settings.json`）に続けて:

```sh
mkdir -p "$T/home/Downloads"
NAME=$(sed -n 1p "$EV/m1-expected.txt" | sed 's/^画像: //')   # ポップアップで最初の画像の行の名前（添付の名前）
FILE=${NAME##*/}
case "$FILE" in *.*) NUM="${FILE%.*} (1).${FILE##*.}" ;; *) NUM="$FILE (1)" ;; esac   # 先頭のドットだけの名前は扱わない（あれば record に書いて手で決める）
SIZE=$(jq -r --arg i "$I" --arg n "$NAME" '.items[] | select(.issueKey==$i) | .attachments[] | select(.name==$n) | .size' "$T/list.json")
# ポップアップの行のうち最初の画像の行の位置（0 始まり）と、画像でない行の位置（なければ空）。行の並びは D1 の画面から取る
printf 'NAME=%s NUM=%s SIZE=%s\n' "$NAME" "$NUM" "$SIZE" >> "$EV/record.md"
hc send "$TT" "export HOME=$T/home; cd $T/work; echo HOME=\$HOME"
```

ポップアップの行の位置は、D1 の画面で `rows "$EV/d1-popup.screen" | grep -n '^画像: '` の最初の行番号 − 1 を `$DI`、`grep -vn '^画像: '` の最初の行番号 − 1 を `$DO`（なければ空）とする。

### D. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| D1 案内 | `hc send "$TT" "clear; stty rows 25 cols 100 && $BLT"`、4秒後に `hc keys "$TT" $(downs $IDX) enter`、3秒後に `hc keys "$TT" l`、1秒後に `d1-popup`。`$DI` を決め、`hc keys "$TT" $(downs $DI)`、1秒後に `d1b-image-row` | d1b: 選択（`> `）が `画像: $NAME` の行で、最下行が ` ↑↓選択 []タブ Enter開く dダウンロード y記述をコピー Esc閉じる Ctrl+C終了` | 画面の `> ` の行と最下行 |
| D2 保存 | `hc keys "$TT" d`、3秒後に `d2-saved`。`ls -l "$T/home/Downloads" > "$EV/d2-ls.txt"` | 最下行が ` 保存しました: $T/home/Downloads/$FILE`（100 桁に入らなければ途中で切れるので、最下行が ` 保存しました: ` で始まり、期待の文の先頭と一致すればよい）、ポップアップは開いたまま（`┌ リンク ` がある）。`$T/home/Downloads/$FILE` ができ、大きさが `$SIZE` と同じ。`$T/home/Downloads` にほかのファイルがない（書きかけなし） | `stat -f %z "$T/home/Downloads/$FILE"` と `$SIZE`、`ls` の件数が 1 |
| D3 2 回目は番号付き | `shasum "$T/home/Downloads/$FILE" > "$EV/d3-before.sha"`。`hc keys "$TT" d`、3秒後に `d3-saved-again` | 最下行が ` 保存しました: $T/home/Downloads/$NUM`（D2 と同じく切れてよい）。`$NUM` ができ、`$FILE` と同じ内容（`cmp` が 0）。`$FILE` の `shasum` が d3-before.sha と同じ（上書きしていない）。ファイルは 2 つだけ | `cmp`、`shasum -c "$EV/d3-before.sha"`、`ls` の件数が 2 |
| D4 画像でない行 | `$DO` が空なら「画像でない行がなく未確認」と record に書いて飛ばす。`hc keys "$TT" up`（notice を消す）を `$DI` 回と、`$(downs $DO)`、1秒後に `d4a-other-row`。`hc keys "$TT" d`、2秒後に `d4b-other-d` | d4a: 最下行が ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`（`dダウンロード` と `y記述をコピー` がない）。d4b: 画面が d4a と同じ（エラーも `保存しました` もない）。ファイルは 2 つのまま | 最下行、`diff` d4a と d4b、`ls` の件数 |
| D5 保存先がない | `hc keys "$TT" esc q`、`hc send "$TT" "clear; rm -rf $T/home2; mkdir -p $T/home2; HOME=$T/home2 $BLT"`、4秒後に D1 と同じキーで `$I` のポップアップを開き、`$(downs $DI)` の後 `d`、3秒後に `d5a-no-dir`。`hc keys "$TT" esc`、1秒後に `d5b-continue` | d5a: 最下行が ` 保存できませんでした: 保存先がありません（$T/home2/Downloads）`（エラーの色。D2 と同じく切れてよい）、ポップアップは開いたまま。`$T/home2` が空のまま（`Downloads` を作らない）。d5b: ポップアップが閉じ「詳細 $I」に戻る（操作を続けられる。エラーは今の他のエラーと同じく次の操作まで残る） | 最下行、`ls -A "$T/home2"` が空 |
| D6 `q` で終了 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`d6-after-q` | `bl exit=0` | 画面 |
| D7 利用者の端末（ユーザー） | ユーザーが自分の端末で画像を貼った課題の詳細で `l` を押し、`画像: …` の行で `d` | `~/Downloads` に保存され、下の行に保存先が出る。保存したファイルが画像として開ける。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4（`spaceUrl` の host と API key が証拠にないこと）、手順 5（`$T` を消すので `$T/home`・`$T/home2` の保存したファイルも消える）。

### 証拠

`*.screen`、`m1-expected.txt`、`d2-ls.txt`、`d3-before.sha`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$I`、`$NAME`・`$NUM`・`$SIZE`、各ケースの期待と観測（最下行、保存したファイルの大きさ、`cmp` と `shasum -c` の結果、ファイルの件数、`bl exit=`）、429 の有無、未確認の範囲（画像でない行がなければその旨、途中で切れた通信、名前の `/`・`..`、実際の `~/Downloads`）を書く。

### 注意

- Backlog への書込みはしない。課題キーと添付の id はこの節に書かない。
- 画面では観測できない保証は自動テストが担う: 名前の決め方（`download_file_name_uses_only_the_last_part`、`download_file_name_rejects_empty_dot_and_dot_dot`、`numbered_file_name_puts_the_number_before_the_extension`）、保存（`save_new_file_writes_the_content_and_numbers_instead_of_overwriting`、`save_new_file_does_not_create_a_missing_directory`、`save_new_file_removes_the_partial_file_on_failure`、`save_new_file_rejects_a_name_outside_the_directory`。いずれも `src/attachment.rs`）、本体を読む口（`api::tests::download_writes_the_body_as_is`、`download_error_status_is_api_error_with_message`、`download_does_not_follow_redirect`）、状態の遷移（`tui::state::tests::d_on_an_attachment_image_downloads_it_and_keeps_the_popup_open`）、案内（`tui::view::tests::link_popup_shows_images_as_image_lines_sanitized_and_cut_to_the_width`）。

## Work Item #69: 本文の中の画像（`images` の設定、kitty graphics）

- 担当: V1〜V7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。V8（端末が実際に画像を描くこと）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: Backlog への書込みはなし（読取りだけ。課題・コメント・添付は作らない。Agent は添付をアップロードできない）。共通設定の `images` と `editor` は隔離設定（`$T/xdg/backlog/config.json`）だけを `jq` で書き換える。
- 前提: Work Item #67 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`perl`、API key、先頭のプロジェクトが `markdown`。なければ BLOCKED。tmux で代用しない）。新しい 100 件に「本文の一番外の行に画像だけがあり（`![…][名前]` か `![…](名前)` だけの行）、その名前が添付の `name` と一致し、拡張子が `png`・`jpg`・`jpeg`・`gif`（大文字小文字を問わない）、`size` が 10 MiB（10485760 バイト）以下の課題」がある（なければ、ユーザーに画像を貼った課題の用意を頼んで BLOCKED）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、`$BLT`、`downs`、後始末は Work Item #6・#67 の節と同じ（`work-bad`、`$SHIM` は要らない）。端末の大きさは `stty rows 25 cols 100` で固定する（本文の幅は 98 桁）。
- 観測: `hc read` は kitty graphics の画像の行を、kitty の Unicode placeholder（U+10EEEE）の並びで返す（画像の幅のセル数だけ並び、先頭のセルに結合文字で画像の中の行・列・id の上位が付く）。最新のコメントに画像があれば、コメントの枠の中にも画像の行が出うる（Work Item #102 以降）ので、V の期待は「詳細」の枠の中の行だけで見る。`scripts/image-rows.sh <screen>` でその行を、画像ごとに `<画面の行番号> IMG cells=<個数> row=U+<画像の中の行> col=<桁> id=U+<id>` に要約する。画像の中身（ピクセル）と、端末が実際に描いたかは見えない。`off`・`auto` で添付の本体を取得しないこと、幅の変更で通信しないことは画面では観測できない（「注意」の自動テスト）。
- 動作（設計書「TUI」>「本文の画像」）: 共通設定の `images` が `kitty`（か `auto` で画像を出せる端末）のとき、Markdown の課題の本文の段落・見出し・リスト・引用・表の中にある添付の画像を、取得・変換が済んだら、その行を画像の高さに広げて行の中に重ねる（#111 以降。前後に空行を入れない。文の途中の画像は Work Item #111、リスト・引用・表の中の画像は #112 の節）。この節の課題は、行に画像だけがあるもので確かめる。`off` と、画像を出せない端末の `auto`（herdr の pane の中）は今の文字のまま。`NO_COLOR` でも出す。ほかの値は設定エラー。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）に続けて:

```sh
IR=$PWD/.pi/skills/verify-project/scripts/image-rows.sh
CFG=$T/xdg/backlog/config.json
setcfg() { jq "$1" "$CFG" > "$CFG.tmp" && mv "$CFG.tmp" "$CFG"; }   # 隔離設定だけを書き換える
P=$("$BL" project list --json | jq -r '.items[0].projectKey')
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
"$BL" issue list -p "$P" --status all --limit 100 --json > "$T/list.json"   # spaceUrl を含みうるので $EV に置かない
# 本文 $d の一番外の行に画像だけがある、対象の添付（拡張子と大きさの上限）
BIMG='def bimgs($d; $a): [$a[] | select((.name | test("\\.(png|jpe?g|gif)$"; "i")) and .size <= 10485760) | .name as $n | select([$d | split("\n")[] | select(test("^!\\[[^\\]]*\\](\\[[^\\]]+\\]|\\([^)\\s]+\\))\\s*$")) | capture("^!\\[[^\\]]*\\](\\[(?<r>[^\\]]+)\\]|\\((?<u>[^)\\s]+)\\))") | (.r // .u)] | index($n))];'
# `[bl-verify] inline-image`（Work Item #110）は本文の最初の画像が小さく、V3 のスクロールの期待に合わないので除く
I=$(jq -r "$BIMG"' [.items[] | select(.summary | startswith("[bl-verify] inline-image") | not) | select(bimgs(.description // ""; .attachments // []) | length > 0)][0].issueKey // empty' "$T/list.json")
[ -n "$I" ] || echo BLOCKED
IDX=$(jq -r --arg i "$I" '[.items[].issueKey] | index($i)' "$T/list.json")
echo "I=$I IDX=$IDX" >> "$EV/record.md"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
AFTERQ="echo \"bl exit=\$?\"; echo SHELL_OK; stty -a | grep -oE -- '-?(icanon|echo|isig) ' | tr -d '\n'; echo"
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && tty > $T/tty.txt"
```

正規表現は一番外の段落の判定を近似する（リスト・引用・コードの中の行は `!` で始まらないので外れる）。課題の本文の行を Map に書かない。本文の画像の後ろに文章があるかを `jq -r --arg i "$I" '.items[] | select(.issueKey==$i) | .description' "$T/list.json"` で見て record に書く（端末には出してよい。証拠には残さない）。

各起動の終了: `hc keys "$TT" q`、1秒後に `hc send "$TT" "$AFTERQ"`、1秒後に `"$S" "$EV" <ケース>-after-q "$TT"`。期待は `bl exit=0`、`SHELL_OK`、`icanon isig echo` で、送った行の前に問い合わせの応答の文字が付かずにそのまま実行されること（応答が入力に残ると行が壊れる）。

### V. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| V1 `off` | `setcfg '.images="off"'`。`hc send "$TT" "clear; $BLT"`、4秒後に `hc keys "$TT" $(downs $IDX) enter`、5秒後に `v1-off`。終了（`v1b-off-after-q`） | 「詳細 $I」の本文の画像の行が今と同じ文字（`![image][…]`）のまま。`"$IR"` が何も出さない。終了の期待（上） | 画面、`"$IR" "$EV/v1-off.screen"` |
| V2 `auto` | `setcfg '.images="auto"'`。V1 と同じ操作で `v2-auto`、終了（`v2b-auto-after-q`） | herdr の pane は kitty graphics と判別されないので、1 行目（スペース名）以外が v1-off と同じ。終了の期待 | `diff <(sed 1d v1-off.screen) <(sed 1d v2-auto.screen)` |
| V3 `kitty` | `setcfg '.images="kitty"'`。V1 と同じ操作（取得を待って 6 秒後）で `v3a-kitty`。`hc keys "$TT" j`、1秒後に `v3b-kitty-j`。`pagedown`、`v3c-kitty-pagedown`。`pagedown` を 6 回、`v3d-kitty-end`。`pageup` を 8 回、`v3e-kitty-top`。`l`、1秒後に `v3f-kitty-popup`。`esc`、1秒後に `v3g-kitty-popup-closed`。終了（`v3h-kitty-after-q`） | v3a: 画像の行の文字が消え、同じ画面の行から画像の行（`IMG cells=98`、`row` が U+0305 から順に）が枠の下端まで続く。前の文章は変わらない。本文の画像の後ろに文章があれば、その文章が画像の高さ分下にずれる。v3b: 画像の行が 1 行上がる。v3c: 枠の上端で切れ、最初の画像の行の `row` が U+0305 でない。v3d: 枠の最下行が画像の最後の行（`off` で本文が枠に収まっていても、画像の高さを数えてスクロールする）。v3e: v3a と同じ位置。v3f: 「リンク」のポップアップが出て、ポップアップと重なる行は左右の端のセルだけ `IMG`、それ以外の画像の行は 98 セルのまま。v3g: v3e と同じ画面。終了の期待 | `"$IR"` の行番号・セル数・`row`、`diff v3e-kitty-top.screen v3g-kitty-popup-closed.screen` |
| V4 `s` からの戻り | `setcfg '.editor=["true"]'`（即終了する editor）。V3 と同じ起動で `v4a-kitty-before-s`。`hc keys "$TT" s`、4秒後に `v4b-kitty-after-s`。終了（`v4c-kitty-after-q`） | v4b: 最下行が ` 設定ファイルの変更は次回の起動から反映します`。画像の行は v4a と同じ位置・行数・セル数で、`id` が変わる（変換済みを捨てて作り直し、送り直した） | `"$IR"` の比較、`diff` が最下行と placeholder の行だけ |
| V5 `NO_COLOR` | `hc send "$TT" "clear; NO_COLOR=1 $BLT"`、V1 と同じキーで `v5-nocolor-kitty`。終了（`v5b-nocolor-after-q`） | 画像の行が v3a と同じ位置・行数・セル数（`id` は違ってよい） | `"$IR"` |
| V6 幅の変更 | V3 と同じ起動（`$T/tty.txt` が pane の tty）で `v6a-kitty-width-before`。`stty -f "$(cat "$T/tty.txt")" cols 120`、3秒後に `v6b-kitty-width-120`。`cols 100`、3秒後に `v6c-kitty-width-100`。終了（`v6d-after-q`） | v6b: 画像の行が `cells=118`（本文の幅）で `id` が変わる。v6c: `cells=98`、`id` が変わる。罫線と最下行が崩れない | `"$IR"`。herdr の `pane.resize` は `stty` で固定した大きさを変えないので使わない |
| V7 誤った値 | `mkdir -p "$T/bad-images/backlog"; jq '.images="sixel"' "$CFG" > "$T/bad-images/backlog/config.json"`。Pi 側で `XDG_CONFIG_HOME=$T/bad-images $R "$EV" v7-bad-images "$BLT"`。pane でも `hc send "$TT" "clear; XDG_CONFIG_HOME=$T/bad-images $BLT; echo \"bl exit=\$?\"; echo SHELL_OK"`、2秒後に `v7b-bad-images-pane` | 終了 1。端末を切り替えず、標準エラーに `設定エラー:` で始まる 1 行（`sixel` と `auto`、`kitty`、`off` を含む）。標準出力は空。pane では `bl exit=1`、`SHELL_OK` | `.exit`、`.stderr`、`.stdout` が 0 バイト |
| V8 利用者の端末（ユーザー） | ユーザーが Ghostty 直で `images` を省略（`auto`）し、herdr の中で `"kitty"` にして、画像を貼った課題の詳細を開く。`j`/`k`・PageDown/PageUp で端にかけ、端末の幅を変え、`l` を開いて閉じ、`s` で editor を開いて戻り、フォームの本文の `e` から戻る。`l` から画像を開く・`d` で保存する。`NO_COLOR=1` と `"off"` でも開く。終了後に shell を使う | 画像が本文の位置に出る。端にかかっても崩れず、残像がない。幅を変えても崩れない。ポップアップを閉じる・editor から戻ると画像が出ている。`NO_COLOR` でも出る、`off` では文字のまま。終了後、端末が普通に使える。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4（`spaceUrl` の host と API key が証拠にないこと）、手順 5（`$T` を消すので隔離設定の `images`・`editor` の書き換えと `list.json` も消える）。

### 証拠

`*.screen`、`text-formatting-rule.txt`、`v7-bad-images.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$I`、本文の画像の後ろに文章があるか、各ケースの期待と観測（`"$IR"` の出力の要約、`diff` の結果、`bl exit=`、設定エラーの文）、429 の有無、未確認の範囲（画像の後ろの文章がなければそのずれ、端末が実際に描くこと、`off`・`auto` で取得しないこと、幅の変更で通信しないこと、フォームの `e`、JPEG・GIF・上限超え・decode の失敗の実データ、Ghostty 直の `auto`、iTerm2・Sixel）を書く。

### 注意

- Backlog への書込みはしない。課題キーと添付の id、本文の行はこの節に書かない。
- V3・V5・V6 の `cells=98`・`cells=118`・「98 セルのまま」は、画像の元の大きさ（セル数。セルの大きさは端末が起動時に答える値で変わる）が本文の幅以上のときの値で、画像は拡大しないので、元の大きさが本文の幅より小さい環境では全ケースで同じ元のセル数になり、V6 は `id` の変化だけを見て、幅への追従は未確認と record に書く。幅への追従は、本文の幅いっぱいの画像を使う Work Item #111 の節の R で確かめる。
- 画面では観測できない保証は自動テストが担う: 対象の画像と要求（`tui::state::tests::body_images_are_requested_once_for_target_attachments_when_the_detail_is_shown`、`body_images_are_not_requested_when_disabled_or_in_backlog_notation`、`body_images_wait_for_the_body_width_before_requesting`）、古い応答と違う幅の応答（`body_image_responses_for_another_issue_or_width_are_discarded`）、editor からの戻り（`returning_from_the_editor_discards_and_rebuilds_the_shown_body_images`）、保持の上限（`body_images_over_the_limit_drop_only_those_the_shown_body_does_not_use`）、本文の中の位置と行数（`tui::markdown::tests::markdown_text_adds_no_blank_line_around_an_image_alone_on_a_line`、`markdown_text_keeps_the_blank_line_between_blocks_around_images`、`markdown_text_keeps_other_images_as_text`）、描画（`tui::view::tests::detail_body_draws_a_ready_image_between_the_words_of_its_line`、`detail_body_image_start_counts_wrapped_rows_and_is_clipped_by_scroll`、`body_and_comment_keep_an_undrawn_image_as_text_while_a_popup_is_open`）、decode と縮小（`src/bin/bl.rs` の `decode_image_reads_by_content_and_fails_on_broken_data`、`body_image_shrinks_to_the_width_keeping_the_ratio_and_does_not_enlarge`）、設定（`config::tests::images_defaults_to_auto_and_takes_the_three_values`、`images_rejects_other_values`）。

## Work Item #73: 本文のチェック項目を `☐` / `☑` で描く

- 担当: C1〜C5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。C6（`☐` と `☑` の見分けやすさ、色の読みやすさ（引用の中も）、文字の始まる位置、`NO_COLOR`、Web 画面のチェックボックスの範囲との一致（`[x]続き` を除く））はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。準備の課題の本文の更新と期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。対象外の行は、変更前の版（`git archive HEAD` を一時ディレクトリに展開して build した `bl`。`$BLB`）の同じ課題の画面と比べる。
- 書込み: 確認用の課題 C（件名 `[bl-verify] wi73 <日時>`）を再利用する（`C=<キー>`。キーは前の run の `record.md` か `create-c.stdout`）。本文が今の `$T/wi73-body.md` と違うときだけ、`bl-cli issue update --body-file` で 1 回だけ更新する（変更履歴が 1 件増える）。C がなければ同じ本文で `bl-cli issue create --body-file` で 1 件だけ作る。`bl` は GET だけ。他の課題（Web 画面の実例の課題を含む）とプロジェクトの設定は変更しない。削除はできないので課題は残る。Work Item #74（`t` のポップアップ）でも同じ C を使う（#74 の送信で本文の 2 行が反転するので、#74 の節の始める前の確認に従う。作り直さない）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（違えば BLOCKED。Agent はプロジェクトの設定を変えない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の作成は Work Item #61 の節の形。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは Work Item #54 の節と同じく `stty rows 25 cols 100` で固定する（詳細の本文の領域は 98 桁 x 9 行で `sed -n 11,19p`。足りなければ #54 の節と同じく `pane.resize --direction left` で広げる）。
- 動作（設計書「TUI」>「本文のチェックリスト」の対象と見た目）: Markdown の課題の本文の箇条書きのチェック項目は、一番外のリストとその入れ子では記号の代わりに未 `☐` + 空白 1 つ、済み（`[x]`・`[X]`）`☑` + 空白 1 つで描き、原文の `[ ]`・`[x]` と後ろの空白は出さない（文字は 3 桁目から）。番号付きの項目の中の箇条書きも同じ（`  ☑ 子`）。引用の中は引用の表示のまま印の位置に記号を出す（`> - ☐ …`、`> - ☑ …`）。番号付きの項目に直接付いた印（引用の中も）、チェック項目でない項目、コードの中、`[x]続き` は #73 より前の表示。入れ子と折り返しは 2 桁ずつの字下げ。`NO_COLOR` でも同じ行。色（`☑` の緑、済みの文字の灰色）は画面のテキストに出ないので、自動テストとユーザーの目視で確かめる。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
cat > "$T/wi73-body.md" <<'MD'
wi73 チェックリストの確認

- [ ] 未の項目
- [x] 済みの項目
- [X] 大文字の済みの項目
- 普通の項目

1. [ ] 番号付きの一
2. [x] 番号付きの二

番号付きの項目の中の箇条書き:

1. 手順
   - [x] 番号付きの項目の中の子

- [ ] 親の項目
  - [x] 子の項目
    - [ ] 孫の項目

* [ ] 空行で区切った一

* [x] 空行で区切った二

> - [ ] 引用の中の項目
> - [x] 引用の中の済み

> 1. [ ] 引用の中の番号

```
- [ ] コードの中の項目
```

+ [ ] 同じ文の項目
+ [ ] 同じ文の項目
+ [ ] 幅を超える長い項目です。この項目は本文の領域の幅を超えるので、二桁の字下げで次の行に折り返されることを確かめるための文です。
+ [x]続きは文字のまま

wi73 最後の行
MD
cp "$T/wi73-body.md" "$EV/wi73-body.md"
C=<前の run の課題キー>                               # 再利用（前の run の record.md か create-c.stdout）
$R "$EV" view-c-before "$BL" issue view "$C" --json
jq --rawfile b "$T/wi73-body.md" '.description == $b' "$EV/view-c-before.stdout"   # false のときだけ次の更新を 1 回
$R "$EV" update-c "$BL" issue update "$C" --body-file "$T/wi73-body.md" --json
# C がない（view-c-before が失敗する）ときだけ、update-c の代わりに Work Item #61 の節の形で作る:
#   $R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json; $R "$EV" priority-json "$BL" priority list --json
#   $R "$EV" create-c "$BL" issue create -p "$P" --title "[bl-verify] wi73 $(date +%Y%m%d-%H%M%S)" --issue-type "$(jq -r '.items[0].name' "$EV/issue-type-json.stdout")" \
#     --priority "$(jq -r '.items[0].name' "$EV/priority-json.stdout")" --body-file "$T/wi73-body.md" --json; C=$(jq -r .issueKey "$EV/create-c.stdout")
$R "$EV" view-c "$BL" issue view "$C" --json
jq --rawfile b "$T/wi73-body.md" '.description == $b' "$EV/view-c.stdout"   # true
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
# 変更前の版の bl（対象外の行の比較に使う。$T の下に置き、後始末で消える）
mkdir "$T/base"; git archive HEAD | tar -x -C "$T/base"; (cd "$T/base" && cargo build --locked --bin bl -q); BLB=$T/base/target/debug/bl
git diff --quiet HEAD -- src || echo "HEAD は変更前の版"   # 実装が未コミットのときだけ HEAD が変更前。コミット後は HEAD~ など変更前の commit を archive する
# 詳細の本文を先頭から読み、本文の領域の 9 行の後は `down` を 1 回ずつ送って最下行を足していく（最後のスクロールで行が
# 重ならないように 1 行ずつ。画面が変わらなくなるまで。<接頭辞>-step<n>.screen を保存し、<接頭辞>-body-all.txt を作る）
body_all() {
  i=1; "$S" "$EV" "$1-step$i" "$TT" > /dev/null
  sed -n 11,19p "$EV/$1-step$i.screen" | sed 's/^│//; s/ *│$//' > "$EV/$1-body-all.txt"
  while [ "$i" -lt 60 ]; do
    hc keys "$TT" down > /dev/null; sleep 0.6
    i=$((i+1)); "$S" "$EV" "$1-step$i" "$TT" > /dev/null
    cmp -s "$EV/$1-step$((i-1)).screen" "$EV/$1-step$i.screen" && break
    sed -n 19p "$EV/$1-step$i.screen" | sed 's/^│//; s/ *│$//' >> "$EV/$1-body-all.txt"
  done
}
```

C は本文を更新した直後なら課題一覧の先頭にある（先頭にないときは `down` で選ぶ）。本文は本文の領域（9 行）を超えるので `body_all` でつなぐ。

### C. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| C1 詳細の本文（色あり、100 列） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && stty size && $BLT"`、4秒後に `c1a-list`（`$C` の行に `> `）。`hc keys "$TT" enter`、3秒後に `c1b-detail`。`body_all c1` | `c1-body-all.txt` に次の行がこの順で（間の空行は自動テストの規則どおり）: `☐ 未の項目`、`☑ 済みの項目`、`☑ 大文字の済みの項目`、`● 普通の項目`、`1. [ ] 番号付きの一`、`2. [x] 番号付きの二`、`1. 手順`、`  ☑ 番号付きの項目の中の子`、`☐ 親の項目`、`  ☑ 子の項目`、`    ☐ 孫の項目`、`☐ 空行で区切った一`、`☑ 空行で区切った二`、`> - ☐ 引用の中の項目`、`> - ☑ 引用の中の済み`、引用の中の番号の行（C2 で変更前と同じ）、`☐ 同じ文の項目` が 2 行、`☐ 幅を超える長い項目です。…` と、続きの行が 2 桁の字下げ、`● [x]続きは文字のまま`、`wi73 最後の行`。`[ ]`・`[x]`・`[X]` は番号付き・引用の中の番号・コードの行のほかに出ない。どの行も 98 桁以内 | `c1-body-all.txt` の `grep -nE '☐\|☑\|^ *[●○▸]\|^[0-9]+\. '`、`grep -n '\['` |
| C2 変更前の版との違い | `hc keys "$TT" q`。`hc send "$TT" "clear; $BLB"`（`$T/work` で。同じ大きさ）、4秒後に `enter`、3秒後に `body_all c2`。`q` | `diff c2-body-all.txt c1-body-all.txt` の違いが対象のチェック項目の行（記号と印。引用の中の 2 行と番号付きの項目の中の子を含む。長い項目の折り返しの位置）だけで、番号付きに直接付いた印の行（`1. [ ] 番号付きの一`、`2. [x] 番号付きの二`）、`1. 手順`、引用の中の番号の行、コードブロックの行（`- [ ] コードの中の項目` を含む 3 行）、`● 普通の項目`、`● [x]続きは文字のまま`、1 行目と最後の行は同じ | `diff` |
| C3 `NO_COLOR` | `hc send "$TT" "clear; NO_COLOR=1 $BLT"`、4秒後に `enter`、3秒後に `c3a-no-color`、`body_all c3` | 1行目が `[<種別>] $C …`（色なし）。C1 と同じチェック項目の行（`☐`/`☑`/引用の中/番号付きの中/入れ子/折り返し）。違うのはコードブロックの表示だけ（`NO_COLOR` では ```` ``` ```` の行で囲む。今と同じ） | `diff c1-body-all.txt c3-body-all.txt` がコードブロックの行だけ |
| C4 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`c4-after-q` | `bl exit=0` | 画面 |
| C5 コメントの本文と色 | 実 Backlog では確かめない（コメントを作らない。色は画面のテキストに出ない） | コメントの本文のチェック項目は文字のまま（`● [ ] …`、`>[x]  - …`）。色ありで `☑` が緑、済みの文字が灰色、`NO_COLOR` で色なし | 自動テスト（「注意」） |
| C6 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し C の詳細を読む。同じ課題を Web 画面で開く。`NO_COLOR=1 bl` でも開く | `☐` と `☑` が見分けやすく、色（`☑` の緑、済みの文字の灰色。引用の中も）が読みやすく、文字の始まる位置が揃う。`NO_COLOR=1` でも読める。Web 画面でチェックボックスになる項目と `bl` の `☐`/`☑` の項目が `[x]続き` を除いて合う（合わなければ報告して設計に戻る）。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`$T` を消すので変更前の版の build も消える）。

### 証拠

`*.screen`、`c1-body-all.txt`、`c2-body-all.txt`、`c3-body-all.txt`、`wi73-body.md`、`text-formatting-rule.txt`、`view-c-before.*`、`update-c.*`（または `create-c.*`）、`view-c.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー C（再利用か作成か）と書込みの回数、本文の一致、各ケースの期待と観測（チェック項目の行、`diff` の結果、`bl exit=`）、429 の有無、未確認の範囲（色、コメントの本文、C6）を書く。

### 注意

- 書込みは C の本文の更新 1 回（C がなければ作成 1 件）だけ。やり直すときは本文が一致していれば更新しない。
- 色は `hc read` で見えない。`☑` の緑、済みの項目の文字の灰色（リンクと課題キーも。太字は残る）、未の項目と済みの親の下の未の子と本文に元からある `☑` に色がないこと、引用の中の色、`NO_COLOR` で色がないこと、コメントの本文で描かないこと、対象外（番号付きに直接、引用の中の番号付き、脚注の定義・コードの中、`\[ ]`、2 つ目の印、本文に元からある U+E000）、折り返しの幅は自動テストが保証する: `tui::view::tests::markdown_task_list_items_are_drawn_with_check_symbols`、`markdown_task_list_items_color_checked_marks_and_done_text`、`markdown_long_task_list_items_wrap_with_two_column_indent`、`markdown_list_items_keep_tasks_loose_lazy_code_and_tables`。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #74: `t` のポップアップから本文のチェックを切り替えて送る

- 担当: B1〜B9 は Agent（Worker が実行し、Root が自分で再実行して照合する）。B10（`t` → `Space` → `Enter` の操作感、ポップアップの色、送信の後に本文と変更履歴が出ること）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値と送信の結果の確認は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: `bl` の `t` の送信 1 回だけ（C の本文が変わり、変更履歴が 1 件増える）。C は Work Item #73 の節の確認用の課題（`C=<キー>`。前の run の `record.md`）を再利用し、作らない。本文の準備の更新もしない。チェック項目のない課題 N は既存の課題（下の準備で選ぶ）で、書き換えない。他の課題（Web 画面の実例の課題を含む）とプロジェクトの設定は変更しない。やり直すごとに変更履歴が 1 件増える。
- 期待は実行時の本文から作る: 送信で C の本文は「#73 の `wi73-body.md`」と「その `- [ ] 未の項目` と `> - [x] 引用の中の済み` の 2 行の印を反転した本文」を行き来する（毎回この 2 行を反転して送る）。始める前の本文がこの 2 つのどちらでもなければ BLOCKED（作り直さず、C の本文を直さない）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの `textFormattingRule` が `markdown`（違えば BLOCKED）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは Work Item #54 の節と同じく `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「本文のチェックリスト」の操作・送る内容・送信の後）: 詳細の画面（詳細でもコメントのフォーカスでも）の `t` で「チェック」のポップアップに課題の本文のチェック項目（#73 で `☐`/`☑` で描く項目。引用の中も）を本文の順に出す。行は選択の記号 `> `、切り替えた行の `* `（でなければ空白 2 つ）、入れ子の字下げ（1 段 2 桁）、切替後の `☐ `/`☑ `、項目の原文（入らなければ末尾 `…`）。`Space` で切替、タイトルは `チェック（変更 N 件）`。`Esc` で捨てて閉じ、変更なしの `Enter` は「変更がありません（送信しません）」。`Enter` で `description` だけの課題更新を 1 回送り、成功で閉じて一覧・詳細・コメントを取り直す。チェック項目のない課題では「チェック項目がありません」。ポップアップの案内は ` ↑↓選択 Space切替 Enter送信 Esc捨てて閉じる Ctrl+C終了`、詳細のフォーカスの案内に `tチェック`。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）と、Work Item #73 の節の `wi73-body.md`（同じ本文を `$T/wi73-body.md` に書き、`$EV` に写す）に続けて:

```sh
"$BL" project list --json | jq -r --arg p "$P" '.items[] | select(.projectKey==$p) | .textFormattingRule' | tee "$EV/text-formatting-rule.txt"   # markdown でなければ BLOCKED
C=<前の run の課題キー>                               # #73 の節の C（前の run の record.md）
# 2 行の印を反転した本文（毎回送る形）。
flip() { sed -e 's/^- \[ \] 未の項目$/- [X_] 未の項目/; s/^- \[x\] 未の項目$/- [ ] 未の項目/; s/^- \[X_\] 未の項目$/- [x] 未の項目/' \
             -e 's/^> - \[x\] 引用の中の済み$/> - [ _] 引用の中の済み/; s/^> - \[ \] 引用の中の済み$/> - [x] 引用の中の済み/; s/^> - \[ _\] 引用の中の済み$/> - [ ] 引用の中の済み/'; }
flip < "$T/wi73-body.md" > "$T/wi74-flipped.md"; cp "$T/wi74-flipped.md" "$EV/"
$R "$EV" view-c-before "$BL" issue view "$C" --json
jq -r .description "$EV/view-c-before.stdout" > "$EV/body-before.md"   # 末尾の改行は jq -r が足す（比較は jq の == で行う）
jq --rawfile a "$T/wi73-body.md" --rawfile b "$T/wi74-flipped.md" '.description == $a or .description == $b' "$EV/view-c-before.stdout" | tee "$EV/body-start-ok.txt"   # true でなければ BLOCKED
jq --rawfile a "$T/wi73-body.md" '.description == $a' "$EV/view-c-before.stdout" > "$EV/body-start-is-wi73.txt"   # true なら送る前は wi73-body.md
# 期待の本文（送る前の本文の 2 行を反転）
jq -j .description "$EV/view-c-before.stdout" | flip > "$EV/body-expected.md"
$R "$EV" comments-before "$BL" issue comment list "$C" --json --limit 100
jq '.items | length' "$EV/comments-before.stdout" > "$EV/comments-before-count.txt"
# チェック項目のない課題 N: 一覧の先頭 20 件で、C 以外で本文に `[ ]`・`[x]`・`[X]` がない一番新しい課題
N=$("$BL" issue list -p "$P" --json --limit 20 | jq -r --arg c "$C" '[.items[] | select(.issueKey != $c and ((.description // "") | test("\\[[ xX]\\]") | not))][0].issueKey'); echo "$N" > "$EV/n.txt"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
```

C は課題一覧の先頭付近にある（`> ` が C の行に来るまで `down`）。ポップアップの行は画面の 4〜21 行目あたり（本文の領域の中央）で、`grep -E '[☐☑]'` と `grep 'チェック'` で拾う。

### B. 操作と期待結果

送る前の本文が `wi73-body.md`（`body-start-is-wi73.txt` が true）のときの期待を書く。反転した本文で始めたときは、`☐ 未の項目` と `☑ 引用の中の済み` の状態（B1）と、切替後の状態（B3、B6）が逆になる。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| B1 詳細のフォーカスで `t` | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && stty size && $BLT"`、4秒後に `b1a-list`。C の行まで `down`、`hc keys "$TT" enter`、3秒後に `b1b-detail`。`hc keys "$TT" t`、1秒後に `b1c-popup` | b1b: 最下行が ` ↑↓移動 Tab切替 lリンク tチェック Esc一覧 u更新 a追加 oブラウザ yコピー ?ヘルプ q終了`（100 列に収まる。Work Item #78 以降）。b1c: 枠のタイトル ` チェック `。行がこの順で 14 行: `>   ☐ 未の項目`、`☑ 済みの項目`、`☑ 大文字の済みの項目`、`  ☑ 番号付きの項目の中の子`、`☐ 親の項目`、`  ☑ 子の項目`、`    ☐ 孫の項目`、`☐ 空行で区切った一`、`☑ 空行で区切った二`、`☐ 引用の中の項目`、`☑ 引用の中の済み`、`☐ 同じ文の項目` が 2 行、`☐ 幅を超える長い項目です。…`（枠の右端の前が `…`）。`番号付きの一`・`番号付きの二`・`引用の中の番号`・`コードの中の項目`・`続きは文字のまま`・`普通の項目` の行は出ない。最下行が ` ↑↓選択 Space切替 Enter送信 Esc捨てて閉じる Ctrl+C終了` | `grep -E '[☐☑]' b1c-popup.screen`、`grep -c` |
| B2 コメントのフォーカスからも開く | `hc keys "$TT" esc tab t`、1秒後に `b2-popup-comments`。`hc keys "$TT" esc shift+tab`（詳細のフォーカスへ戻す） | b2: B1 と同じ 14 行のポップアップ（コメントのフォーカスのまま。ポップアップの外のコメントの枠がフォーカスの表示） | 画面 |
| B3 `Space` と `Esc` | `hc keys "$TT" t space`、1秒後に `b3a-toggled`。`hc keys "$TT" esc`、1秒後に `b3b-closed`。Pi 側で `$R "$EV" view-c-after-esc "$BL" issue view "$C" --json`、`$R "$EV" comments-after-esc "$BL" issue comment list "$C" --json --limit 100` | b3a: タイトル ` チェック（変更 1 件） `、1 行目が `> * ☑ 未の項目`。b3b: ポップアップが閉じ、詳細の案内に戻る。`view-c-after-esc` の description が `view-c-before` と同じ、コメントの件数が `comments-before-count.txt` と同じ | 画面、`jq` の比較 |
| B4 変更なしの `Enter` | `hc keys "$TT" t space space enter`、1秒後に `b4-no-change`。Pi 側で `$R "$EV" comments-after-no-change "$BL" issue comment list "$C" --json --limit 100` | ポップアップが閉じ、最下行が ` 変更がありません（送信しません）`。コメントの件数が変わらない | 画面、`jq '.items \| length'` |
| B5 長い項目と端 | `hc keys "$TT" t`、`up`、1秒後に `b5a-top`（選択が 1 行目のまま）。`down` を 20 回、1秒後に `b5b-bottom`（選択が最後の行 `☐ 幅を超える…` のまま）。`hc keys "$TT" esc` | b5a: `> ` が 1 行目。b5b: `> ` が最後の行 | 画面 |
| B6 2 つ切り替えて送る（書込み 1 回） | `hc keys "$TT" t space`、`down` を 10 回（11 行目 `引用の中の済み`）、`space`、1秒後に `b6a-before-send`。`hc keys "$TT" enter`、4秒後に `b6b-after-send`。Pi 側で `$R "$EV" view-c-after "$BL" issue view "$C" --json`、`$R "$EV" comments-after "$BL" issue comment list "$C" --json --limit 100` | b6a: タイトル ` チェック（変更 2 件） `、`  * ☑ 未の項目`、`> * ☐ 引用の中の済み`。b6b: ポップアップが閉じ、詳細の本文の先頭付近に `☑ 未の項目`（取り直した本文）。`view-c-after` の description が `body-expected.md` と一致し、`view-c-before` との違いがその 2 行だけ。`comments-after` の件数が送る前 + 1 で、増えた 1 件（`.items[0]`）の `content` が null、`changeLog` が `field == "description"` の 1 件だけ | `jq --rawfile e body-expected.md '.description == $e'`、`diff`、`jq '.items[0] \| {content, changeLog: [.changeLog[].field]}'` |
| B7 コメントのパネルに変更履歴 | B6 の後、3秒後に `hc keys "$TT" tab`、1秒後に `b7-comments` | コメントのパネルのタイトルの件数が 1 増え、最新の項目に `詳細` の行と、`-`/`+` の差分の行（`- [ ] 未の項目`→`- [x] 未の項目` の形）が出る | 画面 |
| B8 チェック項目のない課題 | `hc keys "$TT" esc`、N の行まで `down`/`up`、`enter`、3秒後に `t`、1秒後に `b8-no-items` | ポップアップが出ず、最下行が ` チェック項目がありません` | 画面 |
| B9 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`b9-after-q` | `bl exit=0` | 画面 |
| B10 利用者の端末（ユーザー） | ユーザーが自分の端末で C を開き、`t` → `Space` → `Enter` を試す | 操作感、ポップアップの色（`☑` の緑、済みの文字の灰色）、送信の後に本文と変更履歴が出る。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`wi73-body.md`、`wi74-flipped.md`、`text-formatting-rule.txt`、`view-c-before.*`、`body-before.md`、`body-start-ok.txt`、`body-start-is-wi73.txt`、`body-expected.md`、`comments-before*`、`view-c-after-esc.*`、`comments-after-esc.*`、`comments-after-no-change.*`、`view-c-after.*`、`comments-after.*`、`n.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、C と N、書込みの回数（1 回）、送る前の本文がどちらだったか、送信後の本文（`view-c-after` の description）、各ケースの期待と観測、429 の有無、未確認の範囲（色、未実施・結果不明・実施済み、古い応答、B10）を書く。

### 注意

- 書込みは B6 の送信 1 回だけ。B3・B4・B5 で `Enter` を押さない（B4 は切り替えて戻してから押す）。失敗してやり直すときは、C の本文が 2 つの形のどちらかであることを確かめてから最初からやり直す（変更履歴はやり直すごとに増える）。
- 色、未実施（`Write::NotPerformed`）・結果不明・実施済みの表示、送信中の入力の無視と案内、古い世代の応答、取得中の `t`（「取得中です」）、Backlog 記法のプロジェクト、抽出と書き換えのバイト単位の一致は、実 Backlog で起こせないか画面に出ないので自動テストが保証する: `tui::markdown::tests::body_tasks_*`、`toggled_body_replaces_only_the_three_bytes_of_the_toggled_markers`、`tui::state::tests::checklist_*`、`issue_updated_for_the_form_is_not_taken_by_the_checklist_popup`、`tui::view::tests::checklist_popup_*`、`detail_footer_shows_links_and_back_only_with_history_within_100_columns`。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #77: `y` / `Y` で課題キー（と件名）をコピーする

- 担当: Y1〜Y8 は Agent（Worker が実行し、Root が自分で再実行して照合する）。Y9（実際のクリップボードの 2 形式と、貼り付け先ごとの結果）はユーザー。Agent の確認で代替しない（利用者のクリップボードを書き換えるため）。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。実 Backlog の `default` profile。
- 書込み: なし（`bl` は GET だけ。コピーは API を呼ばない）。課題は作らず、更新しない。
- コピーの観測: 本物の `osascript` は呼ばない。引数をファイルに書くだけの `osascript` の shim（`$#` と全引数を 1 つずつ別のファイルに書く。`$SHIM/fail` があれば exit 1 の失敗版、なければ exit 0 の成功版）を PATH の先頭に置いて `bl` を起動する。起動の前に、pane のシェルで `PATH=$SHIM:$PATH command -v osascript` が shim を指すことを確かめる。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは Work Item #54 の節と同じく `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「コピー」）: 課題一覧の画面では選択中の課題、詳細の画面（詳細とコメントのどちらのフォーカスでも）では開いている課題について、`y` は argv が `-l` `JavaScript` `-e` `<script>` `<html>` `<text>` の 6 個で、text は `KEY`、html は `<a href="<spaceUrl>/view/KEY">KEY</a>`。`Y` は text が `KEY 件名`、html が `<a href="<spaceUrl>/view/KEY">KEY</a> 件名`。キーと件名は html の中で `&` `<` `>` `"` をエスケープする。成功で最下行に ` コピーしました: <text>`、失敗で ` コピーできませんでした: osascript が失敗しました（exit status: 1）`。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
# 課題一覧の先頭の課題（作業ディレクトリの設定は project だけなので、状態で絞らない一覧と同じ並び）
"$BL" issue list -p "$P" --status all --limit 1 --json > "$T/first.json"
Y1=$(jq -r '.items[0].issueKey' "$T/first.json"); echo "$Y1" > "$EV/y1.txt"
"$BL" issue view "$Y1" --json > "$T/y1-view.json"
jq -e --slurpfile a "$T/first.json" '.summary == $a[0].items[0].summary' "$T/y1-view.json"   # 一覧と詳細の件名が同じ（true）
# 期待（host を含むので $T に置く。$EV には host を伏せて写す）。macOS のファイル名は大文字と小文字を区別しないので、`y` と `Y` で名前を分けない
U=$(jq -r .profiles.default.spaceUrl "$XDG_CONFIG_HOME/backlog/config.json"); U=${U%/}
esc() { jq -j 'gsub("&";"&amp;") | gsub("<";"&lt;") | gsub(">";"&gt;") | gsub("\"";"&quot;")'; }
KH=$(jq -n --arg v "$Y1" '$v' | esc); SH=$(jq '.summary' "$T/y1-view.json" | esc)
printf '%s' "$Y1" > "$T/exp-key.text"
printf '<a href="%s/view/%s">%s</a>' "$U" "$Y1" "$KH" > "$T/exp-key.html"   # キーは英数字と - だけなので、パスの組み立ては変わらない
jq -j --arg k "$Y1" '"\($k) \(.summary)"' "$T/y1-view.json" > "$T/exp-summary.text"
{ cat "$T/exp-key.html"; printf ' %s' "$SH"; } > "$T/exp-summary.html"
unset U
# osascript の shim
SHIM=$(mktemp -d -t bl-osascript)
cat > "$SHIM/osascript" <<SH
#!/bin/sh
d=$SHIM/out; rm -rf "\$d"; mkdir -p "\$d"
printf '%s\n' "\$#" > "\$d/argc"; i=0
for a in "\$@"; do i=\$((i+1)); printf '%s' "\$a" > "\$d/arg\$i"; done
[ -e $SHIM/fail ] && exit 1
exit 0
SH
chmod +x "$SHIM/osascript"
```

各ケースの観測（`<case>` はケース名。shim の出力を `$EV` に写すときは host を伏せる。`$SHIM/out` は `$EV` に写さない）:

```sh
check() {   # check <case> <key|summary>（`y` の期待は key、`Y` の期待は summary）
  o=$SHIM/out; c=$1
  cat "$o/argc" > "$EV/$c.argc"
  for i in 1 2 3; do cat "$o/arg$i"; echo; done > "$EV/$c.args123"   # -l JavaScript -e
  cp "$o/arg4" "$EV/$c.script"
  sed -E 's#https://[^/"]+/#https://<host>/#' "$o/arg5" > "$EV/$c.html"
  cp "$o/arg6" "$EV/$c.text"
  { cmp -s "$o/arg5" "$T/exp-$2.html" && echo HTML_MATCH || echo HTML_DIFF
    cmp -s "$o/arg6" "$T/exp-$2.text" && echo TEXT_MATCH || echo TEXT_DIFF; } | tee "$EV/$c.match"
}
```

### Y. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Y0 shim | `hc send "$TT" "clear; cd $T/work && PATH=$SHIM:\$PATH command -v osascript"`、1秒後に `y0-shim` | `$SHIM/osascript` のパスが出る（`/usr/bin/osascript` ではない） | 画面。違えば以降を行わない |
| Y1 一覧で `y` | `hc send "$TT" "clear; stty rows 25 cols 100 && PATH=$SHIM:\$PATH $BLT"`、4秒後に `y1a-list`（先頭の行が `$Y1` で `> ` が付く）。`hc keys "$TT" y`、1秒後に `y1b-copied`、`check y1 key` | `argc` が `6`、`args123` が `-l` `JavaScript` `-e`、`script` に `function run(argv)` と `NSPasteboard`、`HTML_MATCH`、`TEXT_MATCH`。最下行が ` コピーしました: $Y1` | `$EV/y1.*`、画面の最下行 |
| Y2 一覧で `Y` | `hc keys "$TT" shift+y`、1秒後に `y2-copied`、`check y2 summary` | Y1 と同じ形で、`HTML_MATCH`、`TEXT_MATCH`（`Y` の期待）。最下行が ` コピーしました: $Y1 <件名>`（件名が長ければ右端で切れる） | 同上。件名に制御文字がありうるので、画面は `grep -F " コピーしました: $Y1"` で見る |
| Y3 詳細のフォーカスで `y` | `hc keys "$TT" enter`、3秒後に `y3a-detail`（詳細のタイトルが `$Y1`）。`hc keys "$TT" y`、1秒後に `y3b-copied`、`check y3 key` | Y1 と同じ | 同上 |
| Y4 詳細のフォーカスで `Y` | `hc keys "$TT" shift+y`、1秒後に `y4-copied`、`check y4 summary` | Y2 と同じ（件名は詳細から） | 同上 |
| Y5 コメントのフォーカスで `y` | `hc keys "$TT" tab`、1秒後に `hc keys "$TT" y`、1秒後に `y5-copied`、`check y5 key` | Y1 と同じ（コメントのフォーカスのまま） | 同上 |
| Y6 コメントのフォーカスで `Y` | `hc keys "$TT" shift+y`、1秒後に `y6-copied`、`check y6 summary` | Y2 と同じ | 同上 |
| Y7 失敗 | Pi 側で `touch "$SHIM/fail"`。`hc keys "$TT" y`、1秒後に `y7-failed`。`rm "$SHIM/fail"` | 最下行が ` コピーできませんでした: osascript が失敗しました（exit status: 1）`。`bl` は動いたまま | 画面の最下行 |
| Y7b 失敗の後の成功 | Y7 の後（`fail` を消した後）に `hc keys "$TT" y`、1秒後に `y7b-recovered`、`check y7b key` | 前のエラーが消え、最下行が ` コピーしました: $Y1`。Y1 と同じ `HTML_MATCH`、`TEXT_MATCH` | 画面の最下行、`$EV/y7b.*` |
| Y8 `q` で終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`y8-after-q` | `bl exit=0` | 画面 |
| Y9 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、`y` と `Y` でコピーして貼る | (1) Slack か Google Docs などのリッチテキストの欄ではキーがリンクになり、件名がテキストで続く。(2) エディタやターミナルではテキストだけ（`KEY` / `KEY 件名`）。(3) Backlog の入力欄（素の textarea）ではテキストだけ | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4、手順 5（`$T` の期待のファイルも消える）。

### 証拠

`*.screen`、`y1.txt`、`y1`〜`y6` の `.argc`、`.args123`、`.script`、`.html`（host を伏せたもの）、`.text`、`.match`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、`$Y1`、各ケースの期待と観測（argc、`HTML_MATCH` / `TEXT_MATCH`、最下行）、429 の有無、未確認の範囲（実際のクリップボード、貼り付け先、未取得の `Y`、ポップアップの中、エスケープ）を書く。

### 注意

- 読取りだけで Backlog に書き込まない。利用者のクリップボードを書き換えないよう、`bl` は必ず shim を PATH の先頭に置いて起動する（Y0 で確かめる）。
- 自動テストが担う保証: テキストと HTML の形・エスケープ（`&` `<` `>` `"`）・`spaceUrl` の末尾の `/`（`bin/bl.rs` の `copy_payload_*`）、対象の課題と件名（`tui::state::tests::copy_on_issue_list_targets_selected_issue_and_its_row_summary`、`copy_on_detail_screen_targets_opened_issue_in_both_focuses`）、詳細が未取得のときの `Y` の「取得中です」（`copy_with_summary_waits_for_the_detail_and_copy_of_key_does_not`。実 Backlog では取得が速く、画面で作りにくい）、リンク・チェックのポップアップ・検索・フォーム・プロジェクトのポップアップの中で課題をコピーしないこと（#117 以降、`l` のポップアップの `y` は画像の記述のコピー。Work Item #117 の節。`copy_keys_are_not_taken_in_popups_search_or_forms`）、結果の表示（`copied_result_is_shown_as_notice_or_error`）。件名に `"` `<` `&` を含む課題は作らない（エスケープは自動テストで保証する。たまたま含む課題なら、ここの比較でも確かめられる）。
- 実際の `osascript` が NSPasteboard に 2 形式を書くことは Agent は確かめない（Y9）。スクリプトの形は `script` の証拠で見る。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。
- `stty rows 25 cols 100` は、詳細の画面へ移ったあたりで pane の実際の大きさに戻ることがある（画面のテキストの行数が増える）。コピーの観測（argv と最下行）には関係しないので、そのまま続けてよい。最下行は `tail -1` で読む。

## Work Item #78: `?` のヘルプと footer

- 担当: H1〜H9 は Agent（Worker が実行し、Root が自分で再実行して照合する）。H10（読みやすさと実行）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。実 Backlog の `default` profile。
- 書込み: なし（`bl` は GET だけ。ヘルプは API を呼ばない。`Enter` で実行するのは読取りだけのキー）。課題は作らず、更新しない。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。
- `?` の送り方: `hc keys` は `?` を送れない（`?`、`shift+/` は名前の誤りか `/` になる）。`bl` を macOS 標準の `/usr/bin/expect` で `scripts/question-key.exp` 越しに起動し、`hc keys "$TT" ctrl+g` を `?` に置き換えて渡す（`bl` は課題一覧と詳細の画面で `Ctrl+G` を使わない）。この helper は pty を 25 行 x 100 桁で作るので、pane の大きさが変わっても `bl` の画面は 100×25 のまま。
- 動作（設計書「TUI」>「ヘルプ」。2026-12-10 のユーザー判断で「選んで `Enter` で実行」に変更）: 課題一覧の画面と詳細の画面（詳細とコメントのフォーカス）で `?` を押すと「ヘルプ」の枠のポップアップに今の画面のキーを、見出しのない 1 つの一覧で出す（課題一覧は一覧のキー、詳細のフォーカスは共通と詳細のフォーカスのキー、コメントのフォーカスは共通とコメントのフォーカスのキー）。`↑ ↓（k j）` の行と `?` の行はない。1 行に 2 つのキーがあったもの（`]` と `[`、`Tab` と `Shift+Tab`、`q` と `Ctrl+C` など）は別の行。`↑` `↓`（`k` `j`）で行を選び（`> ` と反転。端で止まる）、`Enter` でヘルプを閉じて選んだ行のキーを実行する。`Esc` か `?` で閉じる。他のキーは何もしない。開いている間の最下行は ` ↑↓選択 Enter実行 Esc/?閉じる Ctrl+C終了`。最下行の案内は、課題一覧 ` ↑↓移動 Enter詳細 ←→ページ /検索 Ctrl+Pプロジェクト c作成 u更新 oブラウザ yコピー ?ヘルプ q終了`、詳細のフォーカス ` ↑↓移動 Tab切替 lリンク tチェック Esc一覧 u更新 a追加 oブラウザ yコピー ?ヘルプ q終了`、コメントのフォーカス ` ←→前後 ↑↓移動 Tab切替 lリンク e編集 a追加 Esc一覧 oブラウザ yコピー ?ヘルプ q終了`（たどった履歴があれば `lリンク` の後に ` BS戻る`）。
- `Enter` で実行するキー: 読取りだけで安全なもの（`]`、`[`、`Tab`、`Esc`）だけ。`c` `u` `a` `e` `s` `o` `y` `Y` `Ctrl+P` `/` の行は選んでも `Enter` を押さない。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、`$P`、pane、FIFO）に続けて:

```sh
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
QK=$PWD/.pi/skills/verify-project/scripts/question-key.exp
foot() { grep -v '^ *$' "$EV/$1.screen" | tail -1 | sed 's/ *$//'; }   # bl の画面の最下行（右の空白を除く）
```

### H. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| H1 一覧の footer | `hc send "$TT" "clear; cd $T/work && expect -f $QK $BLT"`、4秒後に `h1-list` | 課題一覧（「課題 $P」）。見出しに `優先度` と `更新日`。最下行が上の課題一覧の案内と一致 | `foot h1-list` |
| H2 一覧で `?` | `hc keys "$TT" ctrl+g`（`?`）、1秒後に `h2-help` | 「ヘルプ」の枠が開き、先頭の行が `> PageDown（J）  見えている行数ぶん下へ`。続いて `PageUp（K）`、`Home（g）`、`End（G）`、`→（n）`、`←（p）`、`N`、`P`、`Enter`、`]`、`[`、`Ctrl+P`、…、`y`、`Y`、`s` までの 21 行が見える（全部で 23 行。最後の `q` と `Ctrl+C` は下へ動かすと見える）。`↑ ↓` の行、`?` の行、`共通` などの見出しはない。最下行が ` ↑↓選択 Enter実行 Esc/?閉じる Ctrl+C終了` | `grep -E '  (y|Y) +選択中'`、`grep -c '↑ ↓'` と `grep -cE '│ *>? *\? '` が 0、`foot h2-help` |
| H3 選択が動き端で止まる、他のキーは何もしない | `hc keys "$TT" j`、1秒後に `h3a-down`。`hc keys "$TT" k k`、1秒後に `h3b-top`。`hc keys "$TT" q`、1秒後に `h3c-q-ignored` | h3a: `> PageUp（K）` の行。h3b: `> PageDown（J）` の行（先頭で止まる）。h3c: h3b と同じ（ヘルプが開いたまま、`bl` は終わらない） | 画面のテキスト |
| H4 `Enter` で `]` を実行 | `hc keys "$TT" j j j j j j j j j`（`]` の行。1秒後に `h4a-bracket-selected`）。`hc keys "$TT" enter`、1秒後に `h4b-columns` | h4a: `> ]  右端の2列を次の組に切り替える`。h4b: ヘルプが閉じ、課題一覧の見出しの右端の 2 列が `カテゴリー` と `マイルストーン` に変わる（`優先度` と `更新日` はない）。最下行が課題一覧の案内 | 画面のテキスト、`foot h4b-columns` |
| H5 `Enter` で `[` を実行と、下の端 | `hc keys "$TT" ctrl+g`、`hc keys "$TT" j j j j j j j j j j`（`[` の行）、1秒後に `h5a-bracket-selected`。`hc keys "$TT" enter`、1秒後に `h5b-columns`。`hc keys "$TT" ctrl+g`、`hc keys "$TT" j` を 25 回、1秒後に `h5c-bottom`。`hc keys "$TT" esc`、1秒後に `h5d-closed` | h5a: 開き直すと先頭から選ぶので、`> [  右端の2列を前の組に切り替える`。h5b: 見出しが `優先度` と `更新日` に戻る。h5c: `> Ctrl+C` の行（`終了する`。最後の行で止まり、`q` の行も見える。その下が枠の下端）。h5d: ヘルプが閉じ、h1 と同じ最下行 | 画面のテキスト、`foot` |
| H6 詳細のフォーカスのヘルプと `Tab` の実行 | `hc keys "$TT" enter`、3秒後に `h6a-detail`。`hc keys "$TT" ctrl+g`、1秒後に `h6b-help`。`hc keys "$TT" enter`、1秒後に `h6c-tab` | h6a: 「詳細 <キー>」、最下行が上の詳細のフォーカスの案内と一致。h6b: 先頭が `> Tab            詳細とコメントのフォーカスを切り替える`、`Shift+Tab` の行、`y` `Y` の行、最後に見える 3 行が `PageUp（K）`、`PageDown（J）`、`Home（g）`（全部で 22 行。最後の `End（G）` は下へ動かすと見える）。`e` の行、`←（p）` の行、見出しはない。最下行がヘルプの案内。h6c: ヘルプが閉じ、コメントのフォーカス（最下行がコメントのフォーカスの案内） | 画面のテキスト、`grep -cE '│ *>? *e  '` が 0、`foot` |
| H7 コメントのフォーカスのヘルプ | `hc keys "$TT" ctrl+g`、1秒後に `h7a-help`。`hc keys "$TT" j` を 30 回、1秒後に `h7b-bottom`。`hc keys "$TT" ctrl+g`、1秒後に `h7c-closed` | h7a: 先頭が `> Tab`。`y` `Y` の行。27 行のうち最後の `e` の行は見えない。h7b: `> e              表示中の自分のコメントの本文を編集する` が見え（`Home（g）`、`End（G）`、`←（p）`、`→（n）`、`P`、`N` の行もある）、その下が枠の下端。h7c: 閉じてコメントのフォーカスのまま | 画面のテキスト、`foot` |
| H8 `Enter` で `Esc` を実行 | `hc keys "$TT" ctrl+g j j j j j`（`Esc` の行）、1秒後に `h8a-esc-selected`。`hc keys "$TT" enter`、1秒後に `h8b-list` | h8a: `> Esc            課題一覧の画面へ戻る`。h8b: ヘルプが閉じ、課題一覧の画面（「課題 $P」、最下行が課題一覧の案内） | 画面のテキスト、`foot` |
| H9 ポップアップの中の `?`（任意） | `hc keys "$TT" enter`、3秒後に `t`、1秒後に `h9a-popup`。チェックのポップアップが開いたら `hc keys "$TT" ctrl+g`、1秒後に `h9b-no-help`、`hc keys "$TT" esc`。開かなければ（最下行が `チェック項目がありません`）`hc keys "$TT" l` で同じことを行う（#85 以降、本文が届いていれば `l` はリンクがなくても開く）。最後に `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`h9c-after-q` | h9b: 「ヘルプ」の枠は開かず、ポップアップとその案内のまま。h9c: `bl exit=0` | 画面のテキスト |
| H10 利用者の端末（ユーザー） | ユーザーが自分の端末で `bl` を起動し、`?` のヘルプと最下行の案内を見て、ヘルプの行を選んで `Enter` で実行する | 読みやすく、選んだキーが実行される | ユーザーの目視 |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、開いた課題キー、各ケースの期待と観測（最下行、ヘルプの行、選択の位置、`Enter` で実行したキーと結果）、`stty size`、429 の有無、未確認の範囲（色、検索・フォーム・プロジェクトのポップアップの中の `?`）を書く。

### 注意

- 読取りだけで Backlog に書き込まない。
- 自動テストが担う保証: `?` で開く（一覧・詳細・コメントで内容が違う。`tui::state::tests::help_opens_with_question_mark_on_the_list_and_each_detail_focus`）、選択が端で止まり `Esc` / `?` で閉じる（`help_selection_stops_at_both_ends_and_closes_with_esc_or_question_mark`）、`Enter` で閉じて選んだ行のキーを実行する（`o`、`]`、`q`、`Esc`、`Tab`、`Ctrl+P`、`Ctrl+C`。`e` の行はコメントのフォーカスだけ。`help_enter_closes_and_runs_the_key_of_the_selected_row`）、表に `↑ ↓` と `?` の行がなく、行数・重複なし・表示のキーと実行するキーの対応（`help_tables_have_one_runnable_key_per_row_without_arrows_or_question_mark`）、リンク・チェックのポップアップ・検索・フォーム・プロジェクトのポップアップの中で開かない（`help_is_not_opened_in_popups_search_or_forms`）、100×25 の一覧・詳細・コメントのヘルプの `y` `Y` の行・`> ` の選択・最後の行まで動かしたときの表示・ヘルプの案内（`tui::view::tests::help_popup_shows_the_keys_of_the_focus_and_follows_the_selection_in_the_smallest_terminal`）、3 つの footer の文言と 100 列以内（`list_footer_shows_main_keys_and_help_within_100_columns`、`detail_footer_shows_links_and_back_only_with_history_within_100_columns`）。
- `bl` の画面は expect の pty の 100×25 で、pane の残りの行は空白になる。最下行は空白でない最後の行（`foot`）で読む。
- `hc keys` を連打した直後は画面が追いつかないことがあるので、キーの後 0.6〜0.8 秒あけて読む。

## Work Item #81: `apiKeyEnv` の 1Password の参照（`op://`）から API key を読む

- 担当: O1〜O5 と B1〜B3 の再実行は Agent（Worker が実行し、Root が自分で再実行して照合する）。U1〜U4（実 1Password）はユーザー。Agent の確認で代替しない。
- 入口: `bl-cli`（`target/debug/bl-cli`）と `bl`（`target/debug/bl`。O5 だけ。pane は要らない）。実 Backlog の `default` profile（隔離設定）。
- 書込み: なし（O1 は GET だけ。O2〜O5 は要求を送らない）。
- 本物の `op` は呼ばない。偽の `op`（`#!/bin/sh` の script）を `$T` の下のディレクトリに置き、`PATH` は子プロセスだけ `env PATH=…` で差し替える。シェルの環境、利用者の設定、実 `op` には触れない。
- 前提: SKILL.md の前提（環境変数の profile と、その key の環境変数）。O1 は key の環境変数が要る。O2〜O5 は key がなくても実行できる。
- 動作（設計書「設定」）: `apiKeyEnv` が `op://` で始まれば `op read --no-newline <参照>` の標準出力を API key にする。`op` がない、0 以外で終わる、出力が空なら設定エラー（終了 1）で、別の取得元へ切り替えない。エラー文に参照と `op` の標準エラーを含め、標準出力は含めない。

### 準備

SKILL.md の手順 1、2（`$BL`、`$T`、`$EV`、`$K`）に続けて:

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
BLT=$PWD/target/debug/bl
REF=op://verify/backlog/key
mkdir -p "$T/op-xdg/backlog"
jq --arg r "$REF" '.profiles.default.apiKeyEnv = $r' "$XDG_CONFIG_HOME/backlog/config.json" > "$T/op-xdg/backlog/config.json"
mkdir -p "$T/fakebin-ok" "$T/fakebin-fail" "$T/fakebin-empty" "$T/fakebin-none"
# 成功: 引数が read --no-newline <参照> の 3 つのときだけ、key を改行なしで出す。O1 は env -u "$K" で起動するので、
# key は $T の下のファイル（600）から読む（値は printenv から写し、表示もコマンド行にも出さない）
( umask 077; printf '%s' "$(printenv "$K")" > "$T/op-key" )
cat > "$T/fakebin-ok/op" <<SH
#!/bin/sh
[ "\$#" -eq 3 ] && [ "\$1" = read ] && [ "\$2" = --no-newline ] && [ "\$3" = "$REF" ] || { echo "unexpected args" >&2; exit 9; }
cat "$T/op-key"
SH
# 失敗: 標準出力に目印、標準エラーに 1 行、終了 1
printf '#!/bin/sh\necho FAKE-OP-STDOUT-MARK\necho "[ERROR] fake op: not signed in" >&2\nexit 1\n' > "$T/fakebin-fail/op"
# 空: 何も出さず終了 0
printf '#!/bin/sh\nexit 0\n' > "$T/fakebin-empty/op"
chmod 755 "$T"/fakebin-*/op
OPC=$T/op-xdg   # op:// の設定。以下、XDG_CONFIG_HOME と PATH は env で子プロセスだけ差し替える
```

### O. 操作と期待結果

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| O0 比較元 | `$R "$EV" o0-env-json "$BL" project list --json`（環境変数の profile） | 終了 0、`{"items":[...]}` | `.exit`、`jq -e .items` |
| O1 成功 | `$R "$EV" o1-op-ok env -u "$K" XDG_CONFIG_HOME="$OPC" PATH="$T/fakebin-ok:/usr/bin:/bin" "$BL" project list --json` | 終了 0。O0 と同じ JSON | `.exit`、`diff <(jq -S . o0-env-json.stdout) <(jq -S . o1-op-ok.stdout)` が差分なし |
| O2 `op` が失敗 | `$R "$EV" o2-op-fail env XDG_CONFIG_HOME="$OPC" PATH="$T/fakebin-fail:/usr/bin:/bin" "$BL" project list --json` | 終了 1。標準エラーに 1 文書、`kind` が `config`、message に `$REF` と `[ERROR] fake op: not signed in` があり、`FAKE-OP-STDOUT-MARK` がない。標準出力は空 | `.exit`、`jq -e --arg r "$REF" '.error.kind=="config" and (.error.message\|contains($r)) and (.error.message\|contains("not signed in"))'`、`grep -l FAKE-OP-STDOUT-MARK "$EV"/o2-op-fail.* "$EV"/o5-bl-op-fail.*` が何も出さない、`.stdout` が 0 バイト |
| O3 出力が空 | O2 と同じ形で `PATH="$T/fakebin-empty:/usr/bin:/bin"`（ケース名 `o3-op-empty`） | 終了 1、`kind` が `config`。標準出力は空 | `.exit`、`jq .error.kind`、`.stdout` が 0 バイト |
| O4 `op` がない | O2 と同じ形で `PATH="$T/fakebin-none"`（`op` のない空のディレクトリだけ。`$BL` は絶対パスで起動。ケース名 `o4-op-none`） | 終了 1、`kind` が `config`、message に `$REF`。標準出力は空 | 同上 |
| O5 `bl` の起動前 | `$R "$EV" o5-bl-op-fail env XDG_CONFIG_HOME="$OPC" PATH="$T/fakebin-fail:/usr/bin:/bin" "$BLT"`（O2 の条件。pane は要らない） | 終了 1。端末を切り替えずに、標準エラーが `設定エラー:` で始まる 1 行（参照を含む）。標準出力は空（代替画面の切替などの制御文字もない） | `.exit`、`wc -l .stderr` が 1、`head -c` で先頭、`.stdout` が 0 バイト |

続けて Work Item #1 の B 節の B1〜B3（`no-key`、`no-key-json`、`empty-key`、`no-profile`）を同じ `$EV` で再実行し、環境変数の profile の動作とエラー文が変わっていないことを確かめる（B1 の文は `profile "default" の apiKeyEnv が指す環境変数 <名前> が設定されていません`）。

### ユーザー担当（実 1Password）

前提: 1Password の desktop app と CLI の連携が有効で、API key を入れた item がある。利用者の共通設定に `apiKeyEnv` が `op://…` の profile を足す（名前は任意。以下 `<名前>`）。

| 観点 | 操作 | 期待結果 |
| --- | --- | --- |
| U1 `bl-cli` | 環境変数なしのシェルで `bl-cli --profile <名前> project list` | 承認ダイアログ（必要なとき）の後、一覧が出る |
| U2 `bl` | 同じ profile で `bl --profile <名前>` を起動 | ダイアログは画面が切り替わる前に出て、承認後に画面が崩れずに出る。終了後の端末も正常 |
| U3 拒否 | ダイアログを拒否する、または参照を誤らせる | 設定エラーの 1 行が出て終了。端末は切り替わらない |
| U4 所要時間 | `time bl-cli --profile <名前> project list` を数回、環境変数の profile と比べる | 差を記録する。連続で呼ぶ使い方で困る大きさなら、キャッシュは別の計画にする（今回は足さない） |

### 後始末

SKILL.md 手順 4、手順 5（偽の `op` と `op-xdg` は `$T` の下なので一緒に消える）。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr`、`source.txt`、`record.md`。`record.md` に、各ケースの期待と観測（終了コード、`kind`、message に参照と偽 `op` の標準エラーがあり目印がないこと、O0 と O1 の差分）、B1〜B3 の観測、未確認の範囲（実 1Password、`bl` の成功の起動）を書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う（`.cmd` には `$T` のパスと参照だけが入り、key は入らない）。

### 注意

- 偽の `op` の成功版は `$T/op-key` の key を標準出力に出す。偽 `op` の出力は `bl-cli` が捕捉するので証拠には残らない。`$T/op-key` は手順 5 で `$T` と一緒に消える。`set -x` で実行しない。key の環境変数がなければ `$T/op-key` は空になり、O1 は実行せず「未確認（key 未設定）」と record に書く。
- `bl` の成功の起動（偽 `op` で pane の中）は Agent では行わない。key の取得は `bl-cli` と同じ `load_profile` を通り、`bl` 固有の部分（画面との順序）は U2 で確かめる。
- 自動テストが担う保証: `op://` の判定（`config::tests::is_op_reference_takes_only_lowercase_op_scheme_prefix`）、`op` に渡す 3 つの引数と標準出力をそのまま返すこと（`read_op_passes_three_arguments_and_returns_stdout_as_is`）、0 以外の終了・出力が空・起動できないときの設定エラーと文（`read_op_nonzero_exit_is_config_error_with_stderr_and_without_stdout`、`read_op_empty_stdout_is_config_error`、`read_op_missing_program_is_config_error`）。

## Work Item #84: 詳細の属性の表の親課題・子課題・関連課題

- 担当: R1〜R7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。R8（truecolor の端末での見た目、Web 画面との見比べ、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。検証データの探索と期待値は `bl-cli`（`target/debug/bl-cli`。プロジェクト、課題の一覧、課題 1 件）と、`bl-cli` にない子の一覧と関連課題の一覧を読む `scripts/api-relations.sh`（GET だけ）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。`grandchildIssueEnabled` が真のプロジェクトに、子を持ち親のない課題 T と、T の子で孫を 2 件以上持つ課題 C（関連を持つものを優先）がある（孫の 1 件を完了にし、完了でない孫 G を R4 で開く。なければ BLOCKED。`bl-cli` は親を指定して作れないので作らない）。
- 書込み（どれも残る。課題は消せない）:
  - 完了の行のため、C の子（孫）のうち 1 件と、T の子のうち孫を持たない 1 件が、状態 ID 4 でなければ `bl-cli issue update --status <ID 4 の状態名>` で完了にする（戻さない）。
  - どれもない課題（親・子・関連がない、`grandchildIssueEnabled` が真のプロジェクトの課題）が 3 件（N、X1、X2）に足りなければ、足りない数だけ `bl-cli issue create` で作る（件名の先頭 `[bl-verify] wi84 <日時>`）。X1 と X2 は R5、R6 で C の関連になるので、次の run では使えない。
  - R5 で `bl-cli issue comment add` で C にコメントを 1 件（本文に X1 のキー）、R6 で `bl` の `a` で C にコメントを 1 件（本文に X2 のキー）。他の課題とプロジェクトの設定は変更しない。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは `stty rows 25 cols 100` で固定する（Work Item #54 の節と同じ）。R6 の editor は nvim の代わりに、決めた本文をファイルに書くだけの script を隔離設定の `editor` に置く（コメントの本文の入力は Work Item #12 の節で確かめ済み。ここは書込みの後の取り直しだけを見る）。
- 動作（設計書「TUI」>「親子課題と関連課題」）: 詳細のパネルの属性の表の 4 行目が `完了理由 …  親課題 <キー> <件名>`（親がなければ `-`。欄に入らなければ末尾が `…`）、5 行目が `子課題 <完了数>/<総数>  関連課題 <N> 件`（ないときは `-`）。子課題の数は、直下の子のうち状態 ID 4 の数 + 各子の `childIssueSummary.closed` / 子の数 + 各子の `childIssueSummary.total`。詳細の表示は待たず、届くまでは空欄。`r` と書込みの後に取り直す。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）を行う。ただし `$P` は次で決め、隔離設定に editor を足すのは pane を作る前に行う:

```sh
A=$PWD/.pi/skills/verify-project/scripts/api-relations.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled and .grandchildIssueEnabled)][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# T: 子を持ち親のない課題のうち、孫を 2 件以上持つ子があるもの。C: その子で孫を 2 件以上持つもの
for id in $(jq -r '.items[] | select(.parentIssueId==null) | .id' "$EV/issue-list.stdout"); do
  "$A" children "$id" > "$T/children-$id.json"
  jq -e 'any(.[]; .childIssueSummary.total >= 2)' "$T/children-$id.json" >/dev/null && { TID=$id; break; }
done   # TID が空なら BLOCKED
T_KEY=$(jq -r --argjson i "$TID" '.items[] | select(.id==$i) | .issueKey' "$EV/issue-list.stdout")
# C は孫を 2 件以上持つ子のうち、関連を持つものを優先する（なければ先頭。R2 の関連課題は `-` になる）
C_KEY=$(jq -r '[.[] | select(.childIssueSummary.total >= 2) | .issueKey] | .[]' "$T/children-$TID.json" |
  while read -r k; do [ "$("$A" related "$k" | jq length)" -gt 0 ] && { echo "$k"; break; }; done)
[ -n "$C_KEY" ] || C_KEY=$(jq -r '[.[] | select(.childIssueSummary.total >= 2)][0].issueKey' "$T/children-$TID.json")
C_ID=$(jq -r --arg k "$C_KEY" '.[] | select(.issueKey==$k) | .id' "$T/children-$TID.json")
$R "$EV" children-c "$A" children "$C_ID"
DONE=$("$BL" status list -p "$P" --json | jq -r '.items[] | select(.id==4) | .name')
# 完了の行: 孫 1 件と、孫を持たない子 1 件（どちらも完了がなければ完了にする。戻さない）
jq -e 'any(.[]; .statusId==4)' "$EV/children-c.stdout" >/dev/null || $R "$EV" done-grandchild "$BL" issue update "$(jq -r '.[0].issueKey' "$EV/children-c.stdout")" --status "$DONE" --json
jq -e 'any(.[]; .statusId==4 and .childIssueSummary.total==0)' "$T/children-$TID.json" >/dev/null ||
  $R "$EV" done-child "$BL" issue update "$(jq -r '[.[] | select(.childIssueSummary.total==0)][0].issueKey' "$T/children-$TID.json")" --status "$DONE" --json
# G: 完了でない孫（R4 で開く。bl の一覧は「完了以外」なので完了の課題は開けない。なければ BLOCKED）
G_KEY=$("$A" children "$C_ID" | jq -r '[.[] | select(.statusId != 4)][0].issueKey // empty')
# どれもない課題を 3 件（N、X1、X2）。足りなければ作る。3 件見つかったら探すのを止める（要求を減らす）
none() { "$BL" issue list -p "$P" --status all --limit 100 --json > "$T/issues.json"; n=0
  for k in $(jq -r '.items[] | select(.parentIssueId==null) | "\(.id) \(.issueKey)"' "$T/issues.json" | tr ' ' :); do
    id=${k%%:*} key=${k#*:}
    [ "$("$A" children "$id" | jq length)" = 0 ] && [ "$("$A" related "$key" | jq length)" = 0 ] && { echo "$key"; n=$((n+1)); }
    [ "$n" -ge 3 ] && break
  done; }
none > "$T/none.txt"
TAG="[bl-verify] wi84 $(date +%Y%m%d-%H%M%S)"
TYPE=$("$BL" issue-type list -p "$P" --json | jq -r '.items[0].name'); PRIO=$("$BL" priority list --json | jq -r '.items[0].name')
i=$(wc -l < "$T/none.txt"); while [ "$i" -lt 3 ]; do i=$((i+1))
  $R "$EV" create-none-$i "$BL" issue create -p "$P" --title "$TAG なし $i" --issue-type "$TYPE" --priority "$PRIO" --json
  jq -r .issueKey "$EV/create-none-$i.stdout" >> "$T/none.txt"; done
N=$(sed -n 1p "$T/none.txt"); X1=$(sed -n 2p "$T/none.txt"); X2=$(sed -n 3p "$T/none.txt")
# R6 の editor: X2 を書いた本文をファイルに書くだけ
printf '#!/bin/sh\nprintf "wi84 関連 %s\\n" > "$1"\n' "$X2" > "$T/editor.sh"; chmod 755 "$T/editor.sh"
jq --arg e "$T/editor.sh" '. + {editor: [$e]}' "$T/xdg/backlog/config.json" > "$T/c.json" && mv "$T/c.json" "$T/xdg/backlog/config.json"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P T=$T_KEY C=$C_KEY G=$G_KEY N=$N X1=$X1 X2=$X2" > "$EV/data.txt"
```

期待値は、課題を開く直前に API から計算する（完了にした後、コメントの後の値）:

```sh
# expect <名前> <課題キー>: 親課題・子課題・関連課題の期待の文を $EV/<名前>.expect に書く
expect() {
  "$BL" issue view "$2" --json > "$EV/$1-issue.json"
  "$A" children "$(jq -r .id "$EV/$1-issue.json")" > "$EV/$1-children.json"
  "$A" related "$2" > "$EV/$1-related.json"
  parent=-; pid=$(jq -r '.parentIssueId // empty' "$EV/$1-issue.json")
  [ -n "$pid" ] && parent=$("$BL" issue view "$pid" --json | jq -r '"\(.issueKey) \(.summary)"')
  children=$(jq -r 'if length==0 then "-" else "\(([.[] | select(.statusId==4)] | length) + ([.[].childIssueSummary.closed // 0] | add))/\(length + ([.[].childIssueSummary.total // 0] | add))" end' "$EV/$1-children.json")
  related=$(jq -r 'if length==0 then "-" else "\(length) 件" end' "$EV/$1-related.json")
  printf '親課題 %s\n子課題 %s\n関連課題 %s\n' "$parent" "$children" "$related" | tee "$EV/$1.expect"
}
# shown <名前>: 画面 $EV/<名前>.screen の属性の表から同じ形の 3 行を取り出す（罫線と列の空白を除く）
shown() {
  perl -Mutf8 -CSD -ne 's/│/ /g; s/ {2,}(?=親課題|子課題|関連課題)/\n/g; print' "$EV/$1.screen" |
    perl -Mutf8 -CSD -ne 'print "$1 $2\n" if /^\s*(親課題|子課題|関連課題) +(.*?) *$/' | tee "$EV/$1.shown"
}
# row <課題キー>: bl の課題一覧（作業ディレクトリの設定は project だけなので「完了以外」、更新日時の降順）での行の位置（0 から）。
# 完了の課題は一覧にないので null（完了の課題は開かない）
row() { "$BL" issue list -p "$P" --status all --limit 100 --json | jq --arg k "$1" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)'; }
```

親課題の件名が欄に入らないときは画面が `…` で終わる。そのときは `.shown` の親課題の行の `…` の前までが `.expect` の行の先頭と一致することを見る（`…` のない行は完全一致）。

### R. 操作と期待結果

開くときは `hc keys "$TT" esc`（一覧へ。起動直後は不要）、`hc keys "$TT" g`、`row` の数だけ `down`、`enter` の後、詳細と属性の表が届くまで 4 秒待って画面を読む。開いた詳細のタイトルが目的の課題キーであることを先に確かめる（違えば行を数え直す）。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| R1 最上位（子と孫の完了を含む） | `expect r1 "$T_KEY"`。`hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に T を開き、`r1` | 「詳細 $T_KEY」。`親課題 -`、`子課題 <完了数>/<総数>`（完了数が 2 以上: 完了にした孫と子）、`関連課題` が API の件数 | `diff "$EV/r1.expect" <(shown r1)` が差分なし |
| R2 親・子・関連のある課題 | `expect r2 "$C_KEY"`。C を開き、`r2` | `親課題 $T_KEY <T の件名>`（入らなければ `…`）、`子課題` の完了数が 1 以上、`関連課題` が API の件数 | R1 と同じ（親課題は上の `…` の規則） |
| R3 どれもない課題 | `expect r3 "$N"`。N を開き、`r3` | `親課題 -`、`子課題 -`、`関連課題 -` | R1 と同じ |
| R4 孫 | `expect r4 "$G_KEY"`。G を開き、`r4` | `親課題 $C_KEY <C の件名>`、`子課題 -`、`関連課題` が API の件数（ないときは `-`） | R1 と同じ |
| R5 コメントの後の `r` | C を開き（R2 の後の一覧の位置は `row` で数え直す）、`r5a`。Pi 側で `$R "$EV" comment-x1 "$BL" issue comment add "$C_KEY" --body "wi84 関連 $X1" --json`。5秒後に `expect r5 "$C_KEY"`（関連課題が r2 より 1 多いこと。多くなければ 5 秒待って取り直し、3 回で増えなければ失敗と record に書く）。`hc keys "$TT" r`、4秒後に `r5b` | r5a: 関連課題が r2 と同じ。r5b: `.expect` と同じ（関連課題が 1 増える。親課題と子課題は変わらない） | `diff "$EV/r5.expect" <(shown r5b)` |
| R6 書込みの後の取り直し | 詳細のまま `hc keys "$TT" a`、3秒後に `e`、2秒後に `r6a-form`（`本文: 1行 wi84 関連 $X2`）。`enter`、`r6b-confirm`、`y`、4秒後に `r6c-result`（`コメントを追加しました: $C_KEY`）。`esc`、4秒後に `r6d`。`expect r6 "$C_KEY"` | r6d: `.expect` と同じで、関連課題が r5 より 1 多い（`r` を押さずに取り直されている） | `diff "$EV/r6.expect" <(shown r6d)`。関連課題の数が `r5.expect` + 1 |
| R7 終了 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`r7-after-q` | `bl exit=0` | 画面 |
| R8 利用者の端末（ユーザー） | ユーザーが truecolor の端末で、有料プランのスペースの T、C、孫、どれもない課題を開き、Web 画面と見比べる | 属性の表の 3 項目が読め、値が Web 画面の親課題・子課題（開いている課題より下の数）・関連課題と合う。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`editor.sh` と `children-*.json` は `$T` の下なので一緒に消える）。

### 証拠

`*.screen`、`*.expect`、`*.shown`、`*-issue.json`、`*-children.json`、`*-related.json`、`project-list.*`、`issue-list.*`、`children-c.*`、`done-*.*`、`create-none-*.*`、`comment-x1.*`、`data.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー（T、C、G、N、X1、X2）、完了にした課題と作った課題、各ケースの期待と観測、429 の有無、未確認の範囲（取得中と失敗の空欄、古い応答を捨てること、色、R8）を書く。

### 注意

- 実行できるのは親子課題と関連課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- 取得中の空欄は速いと画面で見えない。取得中と失敗の空欄、エラーを出さないこと、古い応答（取り直し・別の課題）を捨てること、たどったときの取得は自動テストが保証する: `tui::view::tests::detail_attributes_show_parent_children_and_related_or_dash_and_blank_while_loading_or_failed`、`tui::state::tests::relations_are_fetched_when_the_detail_arrives_and_stale_responses_are_discarded`、`following_an_issue_fetches_its_relations_with_the_parent`、`write_success_on_detail_screen_refreshes_list_detail_and_comments_of_opened_issue`、子課題の数（`child_issue_progress_counts_done_children_and_their_grandchildren`）、応答の読み取り（`parse_takes_ids_parent_status_child_summary_and_project_subtasking_settings`）。

## Work Item #85: `l` のポップアップのリンク・親子・関連のタブと、関連課題をたどる操作

- 担当: L1〜L7 は Agent（Worker が実行し、Root が自分で再実行して照合する）。L8（truecolor の端末でのタブの見た目と完了の灰色、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。検証データの探索と期待値は `bl-cli`（プロジェクト、課題の一覧、課題 1 件）と `scripts/api-relations.sh`（子の一覧と関連課題の一覧。GET だけ）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。次の検証データがスペースにある（Work Item #84 の節の実行で揃う形。なければ BLOCKED。この節では作らない）: `grandchildIssueEnabled` が真のプロジェクト `$P` に、親と子を持つ完了でない課題 C（Work Item #84 の節の C の形: 最上位 T の子で、孫を持つ）、別のプロジェクトの課題と関連している完了でない課題 X、本文にリンク（課題キーと `http` の URL）がない完了でない課題 N。
- 書込み: なし（読取りだけ。課題、コメント、関連、プロジェクトの設定を変えない。`d` は保存の対象の行がないタブでだけ押す）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「親子課題と関連課題」の `l` のポップアップのタブ、関連のタブ、行の形と色、#85 で決めた細部）: `l` でポップアップが開き（リンクがなくても）、枠の上に ` リンク - 親子 - 関連 `（Work Item #100 以降は末尾に ` - 添付 ` が付いて 4 つ。下の手順の `[` `]` の回数は 4 つのときのもの）。`]` で次、`[` で前のタブ（端では反対の端へ回る。選択は先頭）。閉じて開き直すと最後のタブから。空のタブは `ありません`、届く前は `取得中`、失敗は `取得できませんでした`。親子と関連の行は `キー 状態 担当者 期限日 件名`（期限日は JST の日付、なければ `-`）。関連のタブは API の順で別のプロジェクトの課題も出る。親子のタブは #85 の時点では親（字下げなし）、C（1 段）、C の直下の子（2 段。子の一覧の API の順）。`Enter` で本文の課題キーと同じ経路でたどり、`Backspace` で戻る。ポップアップの案内は ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`。ポップアップの高さはタブと状態（行・`取得中`・`取得できませんでした`・`ありません`）によらず本文の高さ（最大 20 行。100x25 では 20 行）に固定で、タブを切り替えても関連が届いても変わらない。行が中に入りきらないときだけ枠の下の右に `位置/総数` を出す（入りきるときと文の状態では出さない）。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）を行う。ただし `$P` と作業ディレクトリの設定は次で決める:

```sh
A=$PWD/.pi/skills/verify-project/scripts/api-relations.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled and .grandchildIssueEnabled)][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# 完了でない課題（bl の一覧は「完了以外」なので、開けるのはこれだけ）
jq -r '.items[] | select(.status.id != 4) | "\(.issueKey) \(.parentIssueId // "")"' "$EV/issue-list.stdout" > "$T/open.txt"
# C: 親を持ち、子を持つ課題
C_KEY=$(while read -r k pid; do [ -n "$pid" ] || continue
  id=$(jq -r --arg k "$k" '.items[] | select(.issueKey==$k) | .id' "$EV/issue-list.stdout")
  [ "$("$A" children "$id" | jq length)" -gt 0 ] && { echo "$k"; break; }; done < "$T/open.txt")   # 空なら BLOCKED
# X: 関連課題に別のプロジェクト（キーの前半が $P でない）の課題があるもの
X_KEY=$(while read -r k _; do
  "$A" related "$k" | jq -e --arg p "$P" 'any(.[]; (.issueKey | sub("-[0-9]+$"; "")) != $p)' >/dev/null && { echo "$k"; break; }
  done < "$T/open.txt")   # 空なら BLOCKED
# N: 本文に課題キーと http の URL がない課題（C と X 以外）
N_KEY=$(while read -r k _; do [ "$k" = "$C_KEY" ] || [ "$k" = "$X_KEY" ] && continue
  "$BL" issue view "$k" --json | jq -e '(.description // "") | test("[A-Z][A-Z0-9_]*-[0-9]+|https?://") | not' >/dev/null && { echo "$k"; break; }
  done < "$T/open.txt")   # 空なら BLOCKED
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P C=$C_KEY X=$X_KEY N=$N_KEY" > "$EV/data.txt"
```

期待値は、課題を開く直前に API から計算する:

```sh
# family <名前> <課題キー>: 親子のタブの期待のキーの列（親、課題、直下の子）を $EV/<名前>.expect に書く
family() {
  "$BL" issue view "$2" --json > "$EV/$1-issue.json"
  pid=$(jq -r '.parentIssueId // empty' "$EV/$1-issue.json")
  { [ -n "$pid" ] && "$BL" issue view "$pid" --json | jq -r .issueKey
    echo "$2"
    "$A" children "$(jq -r .id "$EV/$1-issue.json")" | tee "$EV/$1-children.json" | jq -r '.[].issueKey'; } | tee "$EV/$1.expect"
}
# related <名前> <課題キー>: 関連のタブの期待のキーの列（API の順）
related() { "$A" related "$2" | tee "$EV/$1-related.json" | jq -r '.[].issueKey' | tee "$EV/$1.expect"; }
# rows <名前>: 画面 $EV/<名前>.screen のポップアップの行の先頭の語（キー。字下げを除く）。
# ポップアップの行は 3 桁目が `│` で、その後が `> ` か `  `（1 桁目と 2 桁目は下のパネルの罫線に重なって `│` `─` `└` `┌` などになる）。
# ポップアップの高さは固定（本文の高さ、最大 20 行）で行の下に空の行が続くので、語の先頭に右の罫線 `│` を取らない
rows() { perl -Mutf8 -CSD -ne 'print "$1\n" if /^..│(?:> |  ) *([^\s│]+)/' "$EV/$1.screen" | tee "$EV/$1.shown"; }
# row <課題キー>: bl の課題一覧（作業ディレクトリの設定は project だけなので「完了以外」、更新日時の降順）での行の位置（0 から）
row() { "$BL" issue list -p "$P" --status all --limit 100 --json | jq --arg k "$1" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)'; }
# open_issue <課題キー>: 一覧へ戻って先頭から数えて開く（起動直後は esc が要らない）
open_issue() { hc keys "$TT" esc; sleep 1; hc keys "$TT" g $(n=$(row "$1"); i=0; while [ "$i" -lt "$n" ]; do printf 'down '; i=$((i+1)); done) enter; sleep 4; }
```

### L. 操作と期待結果

開いた詳細のタイトルが目的の課題キーであることを先に確かめる（違えば行を数え直す）。ポップアップを開いた後は 1 秒待って画面を読む。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| L1 開く（リンクのタブ） | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `open_issue "$C_KEY"`（`esc` は一覧では何もしない）、`l1a-detail`。`hc keys "$TT" l`、`l1b-links` | l1a: 「詳細 $C_KEY」。l1b: 枠の上に ` リンク - 親子 - 関連 - 添付 `（起動直後なのでリンクのタブ）。中身は C の本文のリンクか `ありません`。最下行が ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了` | 画面のテキスト |
| L2 タブの切替 | `family l2 "$C_KEY"`。`hc keys "$TT" ']'`、`l2a-family`。`related l2b "$C_KEY"`。`hc keys "$TT" ']'`、`l2b-related`。`hc keys "$TT" ']' ']'`（添付のタブを越える）、`l2c-wrap`。`hc keys "$TT" '[' '['`、`l2d-back` | l2a: 親子のタブ。行のキーが `l2.expect` と同じ順。親の行は字下げなし、C の行は 2 桁、子の行は 4 桁の字下げ。先頭の行に `> `。l2b: 関連のタブ。行のキーが `l2b.expect` と同じ順（API の順）。l2c: リンクのタブへ回る（l1b と同じ中身）。l2d: 関連のタブへ戻る（l2b と同じ行） | `diff "$EV/l2.expect" <(rows l2a-family)`、`diff "$EV/l2b.expect" <(rows l2b-related)`、`diff <(rows l2b-related) <(rows l2d-back)` が差分なし。字下げは l2a の画面 |
| L3 `d` と開き直し | 関連のタブのまま `hc keys "$TT" down d`、1秒後に `l3a-d`。`hc keys "$TT" esc`、1秒後に `hc keys "$TT" tab l`、1秒後に `l3b-reopen`。`hc keys "$TT" esc tab` | l3a: 2 行目に `> `（関連が 1 件なら 1 行目のまま）。最下行は ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了`（`保存しました` もエラーもない）。l3b: ポップアップが関連のタブで開き（コメントのフォーカスでも同じ中身）、先頭の行に `> ` | 画面のテキスト。`diff <(rows l2b-related) <(rows l3b-reopen)` が差分なし |
| L4 別のプロジェクトの課題をたどる | `related l4 "$X_KEY"`。`open_issue "$X_KEY"`、`l4a-detail`。`hc keys "$TT" l`、`l4b-related`。`I=$(jq -r --arg p "$P" '[.[].issueKey | sub("-[0-9]+$"; "") != $p] \| index(true)' "$EV/l4-related.json")`、`Y=$(jq -r --argjson i "$I" '.[$i].issueKey' "$EV/l4-related.json")`。`hc keys "$TT"` に `down` を `$I` 回と `enter`、4秒後に `l4c-followed`。`hc keys "$TT" backspace`、4秒後に `l4d-back` | l4b: 関連のタブ（L3 の記憶）で行のキーが `l4.expect` と同じ順。l4c: 「詳細 $Y」、最下行に `BS戻る`。ヘッダーのプロジェクトは `($P)` のまま。l4d: 「詳細 $X_KEY」、最下行に `BS戻る` がない | `diff "$EV/l4.expect" <(rows l4b-related)`。画面のテキスト |
| L5 リンクのない課題 | `open_issue "$N_KEY"`、`l5a-detail`。`hc keys "$TT" l`、`l5b-related`。`hc keys "$TT" ']' ']'`（添付のタブを越える）、`l5c-links` | l5a: 「詳細 $N_KEY」。l5b: ポップアップが開く（関連のタブ。行は `"$A" related "$N_KEY"` のとおりか `ありません`）。l5c: リンクのタブに `  ありません` の 1 行。最下行に `リンクがありません` の知らせはなく、ポップアップの案内 | 画面のテキスト |
| L6 親子のタブの記憶 | `hc keys "$TT" ']' esc`、1秒後に `hc keys "$TT" l`、`l6-reopen-family`。`hc keys "$TT" esc` | 親子のタブで開き、N の行が出る（N に親も子もなければ N の 1 行だけで字下げなし） | 画面のテキスト |
| L7 終了 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`l7-after-q` | `bl exit=0` | 画面 |
| L8 利用者の端末（ユーザー） | ユーザーが truecolor の端末で、有料プランのスペースの C と X を開いて `l` と `[` `]` を使う | 今のタブの名前が反転で分かる。完了の行（状態が完了）の文字が `t` の済みの項目と同じ灰色。行の列が読める。タブを切り替えても高さが変わらない。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`open.txt` は `$T` の下なので一緒に消える）。

### 証拠

`*.screen`、`*.expect`、`*.shown`、`*-issue.json`、`*-children.json`、`*-related.json`、`project-list.*`、`issue-list.*`、`data.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー（C、X、Y、N）、各ケースの期待と観測、429 の有無、未確認の範囲（色、`取得中` と `取得できませんでした`、L8）を書く。

### 注意

- 実行できるのは親子課題と関連課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- #86 以降、L2 の親子のタブ（l2a）は家系の全体（最上位から、行の頭に `● ` か空白 2 つ）になり、`l2.expect`（親、課題、直下の子）とは一致しない。親子のタブの行は Work Item #86 の節の F1〜F3 で見る。
- 色（今のタブの反転、完了の灰色）は `hc read` で見えない。`取得中` は速いと見えず、`取得できませんでした` は実 Backlog で失敗を起こせない。自動テストが保証する: `tui::view::tests::link_popup_tabs_show_nothing_loading_failed_and_relation_rows_with_done_rows_in_gray`、`tui::state::tests::link_popup_switches_tabs_with_brackets_and_reopens_on_the_last_tab`、`relation_rows_are_loading_until_the_relations_arrive_and_failed_after_a_failure`、`tui::view::tests::family_tab_shows_the_family_with_indents_the_opened_mark_in_bold_and_the_count_in_the_tab_name`、`family_tab_shows_loading_until_the_family_arrives_and_failed_after_a_failure`、`related_tab_rows_follow_like_body_links_and_backspace_goes_back`、`link_popup_opens_without_links_but_not_before_the_body_arrives`、`tui::view::tests::help_describes_l_as_links_family_related_and_attachments`。

## Work Item #86: 親子のタブの家系の全体

- 担当: F1〜F5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。F6（truecolor の端末での `●` の行の太字と完了の灰色、Web 画面との並びの見比べ、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。検証データの探索と期待値は `bl-cli`（プロジェクト、課題の一覧、課題 1 件）と `scripts/api-relations.sh`（子の一覧。複数の親の ID をまとめて渡せる。GET だけ）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。次の検証データがスペースにある（Work Item #84 の節の実行で揃う形。なければ BLOCKED。この節では作らない）: `grandchildIssueEnabled` が真のプロジェクト `$P` に、子を持ち親のない最上位の課題 T、T の子で孫を持つ課題 C、C の子の G。T、C、G はどれも完了でない（`bl` の一覧は「完了以外」なので、開けるのはこれだけ）。
- 書込み: なし（読取りだけ。課題、コメント、関連、プロジェクトの設定を変えない）。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「親子課題と関連課題」の親子のタブ、#86 で決めた細部）: 親子のタブに家系の全体（最上位、各子、その下に孫）を字下げ（1 段 2 桁）で出す。各階層は期限日の昇順、同じ期限日は課題の番号（`keyId`）の数値の昇順、期限日なしは末尾。最上位・子・孫のどれを開いても同じ家系。行の頭（選択の記号 `> ` の右の 2 桁）は、開いている課題の行が `● `、他の行は空白 2 つ。親子のタブを出したときのカーソルは開いている課題の行。タブ名は家系が届いたら ` リンク - 親子 <完了数>/<総数> - 関連 `（Work Item #100 以降は末尾に ` - 添付 `。最上位を除く子と孫。完了は状態の ID 4）。行の `Enter` でその課題をたどり（開いている課題自身の行は何もしない）、`Backspace` で戻る。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）を行う。ただし `$P` と作業ディレクトリの設定は次で決める:

```sh
A=$PWD/.pi/skills/verify-project/scripts/api-relations.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled and .grandchildIssueEnabled)][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# T: 完了でない、親のない課題。C: T の完了でない子で孫を持つもの。G: C の完了でない子
for id in $(jq -r '.items[] | select(.parentIssueId==null and .status.id != 4) | .id' "$EV/issue-list.stdout"); do
  "$A" children "$id" > "$T/children-$id.json"
  for cid in $(jq -r '.[] | select(.statusId != 4 and .childIssueSummary.total > 0) | .id' "$T/children-$id.json"); do
    g=$("$A" children "$cid" | jq -r '[.[] | select(.statusId != 4)][0].issueKey // empty')
    [ -n "$g" ] && { TID=$id; C_ID=$cid; G_KEY=$g; break 2; }
  done
done   # TID が空なら BLOCKED
T_KEY=$(jq -r --argjson i "$TID" '.items[] | select(.id==$i) | .issueKey' "$EV/issue-list.stdout")
C_KEY=$(jq -r --argjson i "$C_ID" '.[] | select(.id==$i) | .issueKey' "$T/children-$TID.json")
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P T=$T_KEY C=$C_KEY G=$G_KEY" > "$EV/data.txt"
```

期待値は、課題を開く直前に API から計算する:

```sh
# family <名前> <開く課題キー>: 家系の期待を $EV/<名前>.expect に書く。1 行が `<字下げの段> <印> <キー>`
# （印は開く課題の行が `●`、他は `-`）。最後の行は `tab <完了数>/<総数>`（最上位を除く子と孫。完了は statusId 4）。
# 最上位は、開く課題の親がなければ自分、親に親がなければ親、あれば親の親。各階層は dueDate 昇順・null 末尾・同日は keyId 昇順
family() {
  "$BL" issue view "$2" --json > "$EV/$1-issue.json"
  top=$(jq -r .id "$EV/$1-issue.json"); pid=$(jq -r '.parentIssueId // empty' "$EV/$1-issue.json")
  if [ -n "$pid" ]; then
    ppid=$("$BL" issue view "$pid" --json | jq -r '.parentIssueId // empty')
    top=${ppid:-$pid}
  fi
  "$BL" issue view "$top" --json > "$EV/$1-top.json"
  "$A" children "$top" > "$EV/$1-children.json"
  # 孫: 子を持つ子の ID をまとめた 1 要求（bl と同じ）。なければ空
  ids=$(jq -r '.[] | select(.childIssueSummary.total > 0) | .id' "$EV/$1-children.json")
  if [ -n "$ids" ]; then "$A" children $ids > "$EV/$1-grandchildren.json"; else echo '[]' > "$EV/$1-grandchildren.json"; fi
  jq -rn --arg k "$2" --slurpfile top "$EV/$1-top.json" --slurpfile c "$EV/$1-children.json" --slurpfile g "$EV/$1-grandchildren.json" '
    def order: sort_by([(.dueDate == null), (.dueDate // ""), .keyId]);
    def line($d): "\($d) \(if .issueKey == $k then "●" else "-" end) \(.issueKey)";
    ($top[0] | {issueKey} | line(0)),
    ($c[0] | order[] | . as $child | line(1), ($g[0] | map(select(.parentIssueId == $child.id)) | order[] | line(2))),
    ($c[0] + $g[0] | "tab \(map(select(.statusId == 4)) | length)/\(length)")' | tee "$EV/$1.expect"
}
# rows <名前>: 画面 $EV/<名前>.screen のポップアップの行を `<字下げの段> <印> <キー>` で取り出し、最後にタブ名の数を `tab n/m`。
# 行は 3 桁目が `│`、その後が選択の記号（`> ` か `  `）、印（`● ` か `  `）、字下げ（1 段 2 桁）、キー。
# 1 桁目と 2 桁目は下のパネルの罫線に重なる。高さ固定で行の下に空の行が続くので、キーに右の罫線 `│` を取らない
rows() {
  perl -Mutf8 -CSD -ne '
    if (/^..│(?:> |  )(● |  )( *)([^\s│]+)/) { printf "%d %s %s\n", length($2) / 2, ($1 eq "● " ? "●" : "-"), $3 }
    if (/ リンク - 親子 (\d+\/\d+) - 関連 /) { $tab = $1 }
    END { print "tab ", ($tab // "なし"), "\n" }' "$EV/$1.screen" | tee "$EV/$1.shown"
}
# cursor <名前>: 選択の記号 `> ` がある行のキー
cursor() { perl -Mutf8 -CSD -ne 'print "$1\n" if /^..│> (?:● |  ) *([^\s│]+)/' "$EV/$1.screen"; }
# row <課題キー>、open_issue <課題キー>: Work Item #85 の節と同じ
row() { "$BL" issue list -p "$P" --status all --limit 100 --json | jq --arg k "$1" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)'; }
open_issue() { hc keys "$TT" esc; sleep 1; hc keys "$TT" g $(n=$(row "$1"); i=0; while [ "$i" -lt "$n" ]; do printf 'down '; i=$((i+1)); done) enter; sleep 4; }
```

### F. 操作と期待結果

開いた詳細のタイトルが目的の課題キーであることを先に確かめる（違えば行を数え直す）。親子のタブを出した後は、家系が届くまで 3 秒待って画面を読む（「取得中」なら 3 秒待って読み直す）。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| F1 最上位から開く | `family f1 "$T_KEY"`。`hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `open_issue "$T_KEY"`、`f1a-detail`。`hc keys "$TT" l ']'`（起動直後はリンクのタブなので `]` で親子へ）、3秒後に `f1b-family` | f1a: 「詳細 $T_KEY」。f1b: 行が `f1.expect` と同じ（キーの順、字下げ、`●` は T の行だけ）で、タブ名が ` リンク - 親子 <f1.expect の tab> - 関連 - 添付 `。`> ` は T の行。最下行は ` ↑↓選択 []タブ Enter開く Esc閉じる Ctrl+C終了` | `diff "$EV/f1.expect" <(rows f1b-family)` が差分なし。`[ "$(cursor f1b-family)" = "$T_KEY" ]` |
| F2 子から開く | `family f2 "$C_KEY"`。`hc keys "$TT" esc`、`open_issue "$C_KEY"`、`f2a-detail`。`hc keys "$TT" l`（親子のタブを覚えている）、3秒後に `f2b-family` | f2a: 「詳細 $C_KEY」。f2b: 行のキーの列と字下げとタブ名の数が f1b と同じで、`●` と `> ` は C の行だけ | `diff "$EV/f2.expect" <(rows f2b-family)`。`diff <(rows f1b-family \| cut -d' ' -f1,3) <(rows f2b-family \| cut -d' ' -f1,3)` が差分なし（印を除いて同じ）。`[ "$(cursor f2b-family)" = "$C_KEY" ]` |
| F3 孫から開く | `family f3 "$G_KEY"`。`hc keys "$TT" esc`、`open_issue "$G_KEY"`、`f3a-detail`。`hc keys "$TT" l`、3秒後に `f3b-family` | f3a: 「詳細 $G_KEY」。f3b: F2 と同じく、行とタブ名の数が f1b と同じで、`●` と `> ` は G の行（字下げ 2 段）だけ | `diff "$EV/f3.expect" <(rows f3b-family)`。F2 と同じ `cut` の比較を f1b と f3b で。`[ "$(cursor f3b-family)" = "$G_KEY" ]` |
| F4 行からたどる | f3b のまま `Y=$(grep -v '^tab' "$EV/f3.expect" \| grep -B1 " $G_KEY\$" \| head -1 \| cut -d' ' -f3)`（G の 1 つ上の行）。`hc keys "$TT" up enter`、4秒後に `f4a-followed`。`family f4 "$Y"`。`hc keys "$TT" l`、3秒後に `f4b-family`。`hc keys "$TT" esc backspace`、4秒後に `f4c-back` | f4a: 「詳細 $Y」、最下行に `BS戻る`、ポップアップは閉じている。f4b: 行のキーの列と字下げとタブ名の数が f1b と同じで、`●` と `> ` は Y の行（たどった後に家系を取り直している）。f4c: 「詳細 $G_KEY」、最下行に `BS戻る` がない | 画面のテキスト。`diff "$EV/f4.expect" <(rows f4b-family)`。`[ "$(cursor f4b-family)" = "$Y" ]` |
| F5 終了 | `hc keys "$TT" q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`f5-after-q` | `bl exit=0` | 画面 |
| F6 利用者の端末（ユーザー） | ユーザーが truecolor の端末で、有料プランのスペースの T、C、G を開いて `l` の親子のタブを出し、Web 画面の親子課題と見比べる | `●` の行が太字。完了の行の文字が灰色。並び（期限日、同日の番号、期限日なしが末尾）とタブ名の `完了数/総数` が Web 画面と合う（Web 画面は孫が畳まれているので開いて比べる）。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`children-*.json` は `$T` の下なので一緒に消える）。

### 証拠

`*.screen`、`*.expect`、`*.shown`、`*-issue.json`、`*-top.json`、`*-children.json`、`*-grandchildren.json`、`project-list.*`、`issue-list.*`、`data.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー（T、C、G、Y）、家系の行数とタブ名の数、各ケースの期待と観測、429 の有無、未確認の範囲（太字と灰色、`取得中` と `取得できませんでした`、古い応答、100 件を超える階層、F6）を書く。

### 注意

- 実行できるのは親子課題と関連課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- 期待の並びは、Plan と設計書の規則（期限日の昇順、期限日なしは末尾、同日は `keyId` の数値の昇順）を `jq` で API の応答に当てたもの。同じ期限日の課題がないと同日の並びは実物で確かめられない（record に書く）。
- 色（`●` の行の太字、完了の灰色）は `hc read` で見えない。`取得中` は速いと見えず、`取得できませんでした` と古い応答は実 Backlog で起こせない。自動テストが保証する: 組み立てと並びと数は `tui::state::tests::family_tree_orders_each_level_by_due_date_then_key_number_with_no_due_date_last`、`family_tree_is_the_same_from_the_top_a_child_or_a_grandchild_and_marks_the_opened_issue`、`family_tree_counts_done_and_all_children_and_grandchildren_without_the_top`。取得の契機と保持、取り直し・別の課題で捨てて取り直すこと、古い応答を捨てること、カーソルは `family_is_fetched_when_the_family_tab_is_first_shown_and_kept_while_the_issue_is_open`、`family_is_discarded_and_fetched_again_when_the_detail_is_fetched_again_or_another_issue_opens`。開き方ごとの要求の形は `family_requests_differ_for_the_top_a_child_and_a_grandchild`。失敗は `family_tab_is_failed_when_the_relations_or_the_family_fail_without_an_error`。描画（字下げ、`● `、太字、`NO_COLOR`、タブ名の数、関連のタブに印の桁がないこと）は `tui::view::tests::family_tab_shows_the_family_with_indents_the_opened_mark_in_bold_and_the_count_in_the_tab_name`、取得中と失敗の表示は `family_tab_shows_loading_until_the_family_arrives_and_failed_after_a_failure`。

## Work Item #87: `bl-cli issue create --parent`

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli issue create`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。`subtaskingEnabled` が真のプロジェクト `$P` に、親のない課題 Q がある（なければ BLOCKED。この節では作らない）。
- 書込み: 1回の run で課題を2件だけ作る（Q1、Q2。件名の先頭は `[bl-verify]`）。Q を含む他の課題、プロジェクトの設定は変更しない。削除はできないので課題は残る。
- 動作（設計書「CLI」、#87）: `--parent` の値が数字だけなら ID として `parentIssueId` に送り、親を取得しない。それ以外はキーとして `GET /issues/:key` で親を取得して ID を得る。親を取得できなければ `POST /issues` を送らず、書込みは「未実施」。空文字は入力エラー。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。種別と優先度は Work Item #4 の節と同じく一覧の先頭の名前を使う。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled)][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
QK=$(jq -r '[.items[] | select(.parentIssueId==null)][0].issueKey // empty' "$EV/issue-list.stdout")   # 空なら BLOCKED
$R "$EV" q-view "$BL" issue view "$QK" --json
QID=$(jq -r .id "$EV/q-view.stdout")
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
TYN=$(jq -r '.items[0].name' "$EV/issue-type-json.stdout"); PRN=$(jq -r '.items[0].name' "$EV/priority-json.stdout")
STAMP=$(date +%Y%m%d-%H%M%S); TAG="[bl-verify] wi87 $STAMP"
echo "P=$P Q=$QK QID=$QID" > "$EV/data.txt"
# create <ケース名> <件名の末尾> <--parent の値> [追加の引数...]
create() { c=$1 s=$2 v=$3; shift 3; $R "$EV" "$c" "$BL" issue create -p "$P" --title "$TAG $s" --issue-type "$TYN" --priority "$PRN" --parent "$v" "$@"; }
```

### Q. 親を指定した作成

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| Q1 キーで指定 | `create q1-key Q1 "$QK" --json`。`Q1=$(jq -r .issueKey "$EV/q1-key.stdout")`、`$R "$EV" q1-view "$BL" issue view "$Q1" --json` | 終了 0。標準出力は課題 object 1文書で、`parentIssueId` が Q の id。`issue view --json` も同じ | `jq -e --argjson q "$QID" --arg t "$TAG Q1" '.parentIssueId==$q and .summary==$t'` を q1-key.stdout と q1-view.stdout に |
| Q2 ID で指定 | `create q2-id Q2 "$QID" --json`。`Q2=$(jq -r .issueKey "$EV/q2-id.stdout")`、`$R "$EV" q2-view "$BL" issue view "$Q2" --json` | Q1 と同じ（親を取得せずに送る。その要求の数は観測できないので、コードで確かめる） | Q1 と同じ `jq -e`（件名は `$TAG Q2`） |
| Q3 存在しない親のキー | `create q3-nokey X "${P}-999999" --json`、固定表示で `create q3-nokey-text X "${P}-999999"` | 終了 1。標準エラーに1文書で `kind` が `api`、`status` 404、`write` が `not_performed`。標準出力は空。固定表示は標準エラーに `API エラー:` で始まり `書込み: 未実施` を含む1行 | `jq -e '.error.kind=="api" and .error.status==404 and .error.write=="not_performed"'`、`[ ! -s "$EV/q3-nokey.stdout" ]`、`grep -c '書込み: 未実施' "$EV/q3-nokey-text.stderr"` が 1 |
| Q4 存在しない ID | `create q4-noid X 999999999 --json` | 終了 1。標準エラーに1文書で `kind` が `api`、`status` 400、`write` が `not_performed`。標準出力は空。課題は作られない（ID は取得しないので、Backlog の `POST /issues` の拒否がそのまま出る） | `.exit` が 1、`jq -e '.error.kind=="api" and .error.status==400 and .error.write=="not_performed"' "$EV/q4-noid.stderr"`、`[ ! -s "$EV/q4-noid.stdout" ]` |
| Q5 空文字 | `create q5-empty X "" --json` | 終了 2。`kind` が `input`、`write` が `not_performed`、message に `--parent`。標準出力は空 | `jq -e '.error.kind=="input" and .error.write=="not_performed" and (.error.message\|contains("--parent"))'` |

Q3〜Q5 で課題が作られていないことは、run の終わりに `$TAG` を含む課題が Q1 と Q2 の2件だけであることで確かめる（検索 API の制限があるので、作成から2分以上あけて実行する）: `$R "$EV" tag-count "$BL" issue list -p "$P" "wi87 $STAMP" --status all --json` の `.total` が 2。キーワード検索に出るまでの遅れで 2 未満なら、30秒あけて最大3回まで再実行し record に書く（Work Item #4 の節と同じ）。2 を超えたら、`.items[].summary` から作られた課題を特定して record に書く。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `project-list.*`、`issue-list.*`、`q-view.*`、`data.txt`、`source.txt`、`record.md`。`record.md` に、Q と作った課題キー（Q1、Q2）と件数、各ケースの期待と観測（終了コード、`parentIssueId`、`kind`、`status`、`write`）を書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- 実行できるのは親子課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- 作る課題は Q1 と Q2 の2件だけ。失敗したケースを直して再実行するときは新しい run にする（Q3〜Q5 は課題を作らないので同じ run で再実行してよい）。
- 数字だけの値で親を取得しないこと、親を取得できなければ `POST /issues` を送らないことは、要求の数を実物で観測できないので、`src/bin/bl-cli.rs` の `run_create` のコードで確かめる。

## Work Item #88: 親子のタブの `a` で子課題を追加する

- 担当: A1、A2、R1、R3、R4、Z は Agent（Worker が実行し、Root が自分で再実行して照合する）。U（truecolor の端末での追加の流れ、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。検証データの探索と期待値は `bl-cli`（プロジェクト、課題の一覧、課題 1 件）と `scripts/api-relations.sh`（子の一覧と関連課題の一覧。GET だけ）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。次の検証データがスペースにある（なければ BLOCKED。この節では作らない。プロジェクトの作成と設定の変更はしない）: `subtaskingEnabled` と `grandchildIssueEnabled` が真のプロジェクト `$P` に完了でない最上位の課題 T と、別のプロジェクトの課題と関連している完了でない課題 X。`subtaskingEnabled` が真で `grandchildIssueEnabled` が偽のプロジェクト `$Q` に完了でない子 QC（親も完了でない）。X の関連の別のプロジェクトの課題 Y は完了でない。
- 書込み: 1 回の run で課題を 2 件だけ作る（T の子 C1、C1 の子 G1。件名の先頭は `[bl-verify] wi88 <STAMP>`）。削除できないので残る。断るケースと R4 の取消では送らない。他の課題、プロジェクトの設定は変更しない。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「親子課題と関連課題」の子課題の追加、#88 で決めた細部）: 親子のタブで行を選んで `a` を押すと、その行の課題を親にした作成のフォームがポップアップの上に開く。枠は ` 課題の作成 <課題一覧のプロジェクトキー> 親 <親キー> `（確認・結果の画面も `の確認`・`の結果` で同じ形）。確認の `y` で `parentIssueId` を付けた作成を 1 回送る。結果の画面を `Esc` で閉じると親子のタブに戻り、家系が届くと追加した行に `> `。タブ名と属性の表の `子課題` の総数が 1 増える。追加できない行では送らず、フォームも開かず、最下行に理由（判定の順: 課題一覧と違うプロジェクト「プロジェクトが違うので子課題を追加できません。Ctrl+P で切り替え後、課題を開いて追加してください」、親子課題が無効「このプロジェクトは親子課題が無効なので、子課題を追加できません」、孫の行「孫課題には子課題を追加できません」、孫が無効のプロジェクトの子の行「このプロジェクトは孫課題が無効なので、子課題には子課題を追加できません」）。ポップアップは開いたままで行も変わらない。親子のタブの案内は ` ↑↓選択 []タブ Enter開く a子課題追加 Esc閉じる Ctrl+C終了`。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）を行う。ただし `$P` と作業ディレクトリの設定は次で決める:

```sh
A=$PWD/.pi/skills/verify-project/scripts/api-relations.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled and .grandchildIssueEnabled)][0].projectKey // empty' "$EV/project-list.stdout")          # 空なら BLOCKED
Q=$(jq -r '[.items[] | select(.subtaskingEnabled and (.grandchildIssueEnabled | not))][0].projectKey // empty' "$EV/project-list.stdout")  # 空なら BLOCKED
$R "$EV" issue-list-p "$BL" issue list -p "$P" --status all --limit 100 --json
$R "$EV" issue-list-q "$BL" issue list -p "$Q" --status all --limit 100 --json
# T: P の完了でない最上位。QC: Q の完了でない子（親が完了でないこと: "$BL" issue view <親の ID> --json の .status.id != 4）
T_KEY=$(jq -r '[.items[] | select(.parentIssueId==null and .status.id != 4)][0].issueKey // empty' "$EV/issue-list-p.stdout")   # 空なら BLOCKED
T_ID=$("$BL" issue view "$T_KEY" --json | jq -r .id)
QC_KEY=$(jq -r '[.items[] | select(.parentIssueId!=null and .status.id != 4)][0].issueKey // empty' "$EV/issue-list-q.stdout")  # 空なら BLOCKED
# X: 関連課題に別のプロジェクトの課題があるもの（Work Item #85 の節の X と同じ探し方）
X_KEY=$(for k in $(jq -r '.items[] | select(.status.id != 4) | .issueKey' "$EV/issue-list-p.stdout"); do
  "$A" related "$k" | jq -e --arg p "$P" 'any(.[]; (.issueKey | sub("-[0-9]+$"; "")) != $p)' >/dev/null && { echo "$k"; break; }; done)  # 空なら BLOCKED
TYN=$("$BL" issue-type list -p "$P" --json | jq -r '.items[0].name'); PRN=$("$BL" priority list --json | jq -r '.items[0].name')
STAMP=$(date +%Y%m%d-%H%M%S); TAG="[bl-verify] wi88 $STAMP"
"$BL" issue list -p "$P" --status all --limit 1 --json | jq .total > "$EV/total-p-before.txt"
"$BL" issue list -p "$Q" --status all --limit 1 --json | jq .total > "$EV/total-q-before.txt"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P Q=$Q T=$T_KEY T_ID=$T_ID QC=$QC_KEY X=$X_KEY STAMP=$STAMP" > "$EV/data.txt"
```

期待値は、操作の直前に API から計算する。`family`、`rows`、`cursor` は Work Item #86 の節と同じ。`row` と `open_issue` はプロジェクトを引数にとる形にする（課題一覧を `$Q` に切り替えるため）:

```sh
row() { "$BL" issue list -p "$1" --status all --limit 100 --json | jq --arg k "$2" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)'; }
open_issue() { hc keys "$TT" esc; sleep 1; hc keys "$TT" g $(n=$(row "$1" "$2"); i=0; while [ "$i" -lt "$n" ]; do printf 'down '; i=$((i+1)); done) enter; sleep 4; }
# children_total <ID>: 課題より下の子と孫の数（属性の表の子課題の総数）
children_total() { "$A" children "$1" | jq '[.[] | 1 + (.childIssueSummary.total // 0)] | add // 0'; }
# select_row <期待の名前> <キー>: 親子のタブのカーソルを、期待（family の出力）の中の <キー> の行へ動かす（開き直した直後は開いている課題の行にある）
select_row() { n=$(grep -v '^tab' "$EV/$1.expect" | grep -n " $2\$" | cut -d: -f1); o=$(grep -v '^tab' "$EV/$1.expect" | grep -n ' ● ' | cut -d: -f1)
  d=$((n-o)); k=down; [ "$d" -lt 0 ] && { k=up; d=$((-d)); }; i=0; while [ "$i" -lt "$d" ]; do hc keys "$TT" "$k" >/dev/null; i=$((i+1)); done; sleep 1; }
# add_child <ケース> <件名の末尾>: a でフォームを開き、件名を入れて確認し（種別と優先度は自動の初期値。hc send の Enter で確認画面へ進む）、y で送る。作ったキーを echo（hc の出力は捨てる。戻り値に混ざるため）
add_child() { hc keys "$TT" a >/dev/null; sleep 3; "$S" "$EV" "$1-form" "$TT" >/dev/null
  hc send "$TT" "$TAG $2" >/dev/null; sleep 1; "$S" "$EV" "$1-confirm" "$TT" >/dev/null
  hc keys "$TT" y >/dev/null; sleep 4; "$S" "$EV" "$1-result" "$TT" >/dev/null
  perl -Mutf8 -CSD -ne 'print "$1\n" if /作成しました: (\S+)/' "$EV/$1-result.screen" | head -1; }
```

### A・R. 操作と期待結果

開いた詳細のタイトルが目的の課題キーであることを先に確かめる（違えば行を数え直す）。親子のタブを出した後は、家系が届くまで 3 秒待って画面を読む（「取得中」なら 3 秒待って読み直す）。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| A1 子の追加 | `family a1 "$T_KEY"`、`children_total "$T_ID"`（前の数）。`hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、4秒後に `open_issue "$P" "$T_KEY"`、`a1a-detail`。`hc keys "$TT" l`（起動直後はリンクのタブ）、`hc keys "$TT" ']'`、3秒後に `a1c-family`。`C1=$(add_child a1 子)`（T の行で `a`）。`family a1h "$T_KEY"`。`hc keys "$TT" esc`、2秒後に `a1h-back`。`$R "$EV" c1-view "$BL" issue view "$C1" --json`。`hc keys "$TT" esc`、1秒後に `a1i-attributes` | a1c: `a1.expect` と一致、最下行が ` ↑↓選択 []タブ Enter開く a子課題追加 Esc閉じる Ctrl+C終了`。a1-form、a1-confirm、a1-result の枠のタイトルが ` 課題の作成 $P 親 $T_KEY `、` 課題の作成の確認 $P 親 $T_KEY `、` 課題の作成の結果 $P 親 $T_KEY `。a1-result に `作成しました: $C1`。a1h-back: フォームが閉じて親子のタブ。`a1h.expect` と一致（$C1 は字下げ 1 段）、タブ名の総数が a1 の +1、`> ` は $C1。a1i: 属性の表の `子課題` の総数が a1a の +1 で、`children_total` の後の数と同じ。c1-view の `parentIssueId` が `$T_ID` | `diff "$EV/a1h.expect" <(rows a1h-back)`、`[ "$(cursor a1h-back)" = "$C1" ]`、`jq -e --argjson t "$T_ID" --arg s "$TAG 子" '.parentIssueId==$t and .summary==$s' "$EV/c1-view.stdout"`、`grep -o '子課題 *[^ │]*'` を a1a と a1i で |
| A2 孫の追加 | `C1_ID=$(jq -r .id "$EV/c1-view.stdout")`。`hc keys "$TT" l`、2秒後に `select_row a1h "$C1"`、`a2b-select`。`G1=$(add_child a2 孫)`。`family a2f "$T_KEY"`。`hc keys "$TT" esc`、2秒後に `a2f-back`。`$R "$EV" g1-view "$BL" issue view "$G1" --json`。`hc keys "$TT" esc`、1秒後に `a2g-attributes` | a2b: `> ` が $C1。a2-form の枠が ` 課題の作成 $P 親 $C1 `。a2f-back: `a2f.expect` と一致（$G1 は字下げ 2 段）、タブ名の総数がさらに +1、`> ` は $G1。a2g: `子課題` の総数が a1i の +1。g1-view の `parentIssueId` が `$C1_ID` | A1 と同じ（`$G1`、`$C1_ID`、`$TAG 孫`） |
| R3 孫の行 | `hc keys "$TT" l`、2秒後に `select_row a2f "$G1"`。`hc keys "$TT" a`、2秒後に `r3b-refused` | 枠に「課題の作成」がない（フォームが開かない）。ポップアップは開いたまま（タブ名がある）、`> ` は $G1 のまま。最下行 ` 孫課題には子課題を追加できません` | `grep -c 課題の作成` が 0、`tail -1`、`cursor` |
| R1 別のプロジェクトの課題の行 | `hc keys "$TT" esc`、`open_issue "$P" "$X_KEY"`、`r1a-detail`。`"$A" related "$X_KEY" > "$EV/r1-related.json"`、`I=$(jq -r --arg p "$P" '[.[].issueKey \| sub("-[0-9]+$"; "") != $p] \| index(true)' "$EV/r1-related.json")`、`Y=$(jq -r --argjson i "$I" '.[$i].issueKey' "$EV/r1-related.json")`。`hc keys "$TT" l` に、関連のタブまで `]` か `[`（前のタブの記憶による）、`down` を `$I` 回と `enter`、4秒後に `r1c-followed`。`family r1d "$Y"`。`hc keys "$TT" l` に親子のタブまで `[`、3秒後に `r1d-family`。`hc keys "$TT" a`、2秒後に `r1e-refused` | r1c: 「詳細 $Y」、最下行に `BS戻る`、ヘッダーのプロジェクトは `($P)` のまま。r1d: `r1d.expect` と一致。r1e: フォームが開かず、ポップアップは開いたまま、行はそのまま。最下行が ` プロジェクトが違うので子課題を追加できません。Ctrl+P で切り替え後、課題を開いて追加してください`（100 列で切れない） | `diff "$EV/r1d.expect" <(rows r1d-family)`、`grep -c 課題の作成` が 0、`tail -1` が上の文と一致 |
| R4 孫が無効のプロジェクトの子の行 | `hc keys "$TT" esc`、1秒後に `hc keys "$TT" ctrl+p`、3秒後にプロジェクトのキー `$Q` を小文字で 1 文字ずつ `hc keys`（絞り込み）、`r4b-filtered`（`> ` が `($Q)` の行）、`hc keys "$TT" enter`、4秒後に `r4c-list-q`。`family r4 "$QC_KEY"`。一覧で `g` と `row "$Q" "$QC_KEY"` の数の `down` と `enter`、4秒後に `r4d-detail`。`hc keys "$TT" l`、3秒後に `r4e-family`。`hc keys "$TT" a`、2秒後に `r4f-refused` | r4c: ヘッダーと一覧が `$Q`。r4e: `r4.expect` と一致、`> ` は QC（字下げ 1 段）。r4f: フォームが開かず、ポップアップは開いたまま、`> ` は QC のまま。最下行 ` このプロジェクトは孫課題が無効なので、子課題には子課題を追加できません`。参考に `hc keys "$TT" up a`、3秒後に `r4g-top-opens`（最上位の行ではフォームが開き、枠が ` 課題の作成 $Q 親 <最上位のキー> `）、`hc keys "$TT" esc`、1秒後に `r4h-cancel`（何も入れていないので破棄の確認なしで閉じ、`> ` は最上位の行のまま。送らない） | `diff "$EV/r4.expect" <(rows r4e-family)`、`grep -c 課題の作成`、`tail -1`、`cursor` |
| Z 終了と件数 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`z-after-q`。`$P` と `$Q` の総数を `total-*-after.txt` に。`$R "$EV" tag-count "$BL" issue list -p "$P" "wi88 $STAMP" --status all --json` | `bl exit=0`。`$P` の総数が前 +2、`$Q` の総数が前と同じ（断ったケースと R4 の取消で課題が増えていない）。tag-count の `.total` が 2（C1 と G1） | `paste` で前後を比べる。tag-count が 2 未満なら検索の遅れなので 30 秒あけて最大 3 回まで再実行し record に書く（Work Item #87 の節と同じ。総数の前後比較が主） |
| U 利用者の端末（ユーザー） | ユーザーが truecolor の端末で、有料プランのスペースの課題の親子のタブから子と孫を追加し、断る行で `a` を押す | 追加の流れ（枠の親のキー、結果の画面から親子のタブに戻り追加した行が選ばれる、タブ名と属性の表の数）と、断る文が読める。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。作った C1、G1 は残る。

### 証拠

`*.screen`、`*.expect`、`*.shown`、`*-issue.json`、`*-top.json`、`*-children.json`、`*-grandchildren.json`、`c1-view.*`、`g1-view.*`、`project-list.*`、`issue-list-*.*`、`r1-related.json`、`total-*.txt`、`tag-count.*`、`data.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー（T、QC、X、Y、作った C1 と G1）、作った課題の数、各ケースの期待と観測、429 の有無、未確認の範囲を書く。

### 注意

- 実行できるのは親子課題と関連課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- 作る課題は C1 と G1 の 2 件だけ。失敗したケースを直して再実行するときは新しい run にする（課題が増えるのは受け入れる）。
- (1) の文は 100 列の端末の最下行に収まる（Work Item #119 で縮めた）。
- 親子課題が無効のプロジェクトはスペースにないので、自動テストだけ。結果不明・実施済み（取り直して `a` を押した行のまま）、未実施（フォームへ戻り取り直さない）、取り直し中にカーソルが 0 に抑えられても戻ること、別の課題を開いたら選ぶ行を捨てること、`c` の作成は親を送らないことも、実物で起こせないので自動テストが保証する: 判定は `tui::state::tests::add_child_refusal_refuses_a_row_of_another_project_first`、`add_child_refusal_refuses_any_row_when_subtasking_is_disabled`、`add_child_refusal_refuses_a_grandchild_row`、`add_child_refusal_refuses_a_child_row_when_grandchildren_are_disabled`、`add_child_refusal_allows_the_top_row_and_a_child_row_with_grandchildren_enabled`。状態の遷移は `add_child_opens_the_create_form_over_the_family_tab_with_the_row_as_the_parent`、`add_child_success_refreshes_the_detail_and_selects_the_created_row_when_the_family_arrives`、`add_child_result_unknown_or_performed_refreshes_and_keeps_the_row_where_a_was_pressed`、`add_child_not_performed_returns_to_the_form_without_refreshing`、`add_child_cancel_keeps_the_row_where_a_was_pressed`、`add_child_is_refused_on_rows_that_cannot_have_a_child_without_a_request`、`add_child_does_nothing_without_family_rows_or_on_other_tabs`、`add_child_row_key_to_select_is_discarded_when_another_issue_opens`、`create_with_c_has_no_parent`。描画（枠のタイトル、案内）は `tui::view::tests::family_tab_guides_a_and_the_add_child_form_shows_the_parent_key_in_the_title`。`POST /issues` の `parentIssueId` は `src/bin/bl.rs` の `create_issue`（form のテストの形がないので、コードと A1・A2 の `parentIssueId` で確かめる）。

## Work Item #89: 関連のタブの `a` で関連課題を追加し、`d` で解除する

- 担当: K、W、S、Z は Agent（Worker が実行し、Root が自分で再実行して照合する）。U（truecolor の端末での追加と解除の流れ、最終受入）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで起動する。検証データの探索と期待値は `bl-cli`（プロジェクト、課題の一覧と全プロジェクトの検索）と `scripts/api-relations.sh related`（関連課題の一覧。GET だけ）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 親子課題と関連課題が使える有料プランのスペース。なければ BLOCKED。Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、`curl`、API key。なければ BLOCKED。tmux で代用しない）。次の検証データがスペースにある（なければ BLOCKED。この節では作らない。プロジェクトの作成と設定の変更はしない）: `subtaskingEnabled` が真のプロジェクト `$P` に、関連課題のない完了でない課題 O。別のプロジェクト `$Q` に完了でない課題 KT。`$P` に、件名をそのままキーワードにした全プロジェクトの検索に当たる完了でない課題 W（O と KT 以外）。
- 書込み: 関連の追加 2 回（O と KT、O と W）と、その解除 2 回。関連は残さない（run の前後で O・KT・W の `related` の結果が同じ）。S（自分自身）では送らない。課題、コメント、プロジェクトの設定は変更しない。途中で止まって関連が残ったら、`bl` の関連のタブの `d` で解除して前後の比較を record に書く。
- 準備、pane、FIFO、`HA`、`$S`、`$R`、`$TT`、後始末は Work Item #6 の節と同じ（`work-bad` は要らない）。課題の検索 API の回数の制限と 429 の扱いも同じ。端末の大きさは `stty rows 25 cols 100` で固定する。
- 動作（設計書「TUI」>「親子課題と関連課題」の関連課題の追加と解除、#89 で決めた細部）: 関連のタブの案内は ` ↑↓選択 []タブ Enter開く a関連追加 d関連解除 Esc閉じる Ctrl+C終了`。`a` で枠 ` 関連課題の追加 <開いている課題のキー> ` のポップアップが関連のタブの上に開き、1 行目が `課題キーかキーワード: `。`Enter` で探す: 前後の空白を除いた全体が課題キーの形なら `GET /issues/:key` の 1 件、それ以外は全プロジェクトのキーワード検索の 20 件まで（更新日時の降順。`bl-cli issue list -p all <語>` の先頭 20 件と同じ順）。結果の一覧で `Enter` を押すと確認（「次の課題を関連課題に追加します:」と相手の行、` y 送信  n/Esc 一覧へ戻る  Ctrl+C 終了`）、`y` で 1 回だけ送り、成功するとポップアップが閉じて関連のタブと属性の表を取り直す。開いている課題自身を選ぶと送らずに最下行に「開いている課題自身は関連課題にできません」。関連のタブの行で `d` を押すと枠 ` 関連課題の解除 <キー> ` の確認（「次の課題の関連を解除します:」と相手の行、` y 送信  n/Esc 取消  Ctrl+C 終了`）、`y` で 1 回だけ送る。行のない状態（取得中・失敗・ありません）の `d` は何もしない。

### 準備

Work Item #6 の節の準備（`$BL`、`$BLT`、pane、FIFO）を行う。ただし `$P` と作業ディレクトリの設定は次で決める:

```sh
A=$PWD/.pi/skills/verify-project/scripts/api-relations.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.subtaskingEnabled)][0].projectKey // empty' "$EV/project-list.stdout")                       # 空なら BLOCKED
Q=$(jq -r --arg p "$P" '[.items[] | select(.projectKey != $p)][0].projectKey // empty' "$EV/project-list.stdout")          # 空なら BLOCKED
$R "$EV" issue-list-p "$BL" issue list -p "$P" --status all --limit 100 --json
$R "$EV" issue-list-q "$BL" issue list -p "$Q" --status all --limit 100 --json
# O: P の完了でない課題で関連課題のないもの
O_KEY=$(for k in $(jq -r '.items[] | select(.status.id != 4) | .issueKey' "$EV/issue-list-p.stdout"); do
  [ "$("$A" related "$k" | jq length)" = 0 ] && { echo "$k"; break; }; done)                                             # 空なら BLOCKED
KT_KEY=$(jq -r '[.items[] | select(.status.id != 4)][0].issueKey // empty' "$EV/issue-list-q.stdout")                   # 空なら BLOCKED
# W と WORD: P の完了でない課題を番号の昇順に見て、件名をそのまま語にした全プロジェクトの検索に自分が当たる最初の課題
# （作成の直後の課題と 1 文字の語は当たらないことがある。設計書の既知の制限）
jq -r --arg o "$O_KEY" '[.items[] | select(.status.id != 4 and .issueKey != $o)] | sort_by(.keyId) | .[] | "\(.issueKey)\t\(.summary)"' "$EV/issue-list-p.stdout" > "$T/cands.tsv"
while IFS="$(printf '\t')" read -r k s; do
  "$BL" issue list -p all "$s" --limit 20 --json | jq -e --arg k "$k" 'any(.items[]; .issueKey==$k)' >/dev/null && { W_KEY=$k; WORD=$s; break; }
done < "$T/cands.tsv"                                                                                                      # W_KEY が空なら BLOCKED
for k in "$O_KEY" "$KT_KEY" "$W_KEY"; do "$A" related "$k" > "$EV/before-$k.json"; done
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P Q=$Q O=$O_KEY KT=$KT_KEY W=$W_KEY WORD=$WORD" > "$EV/data.txt"
```

`rows`、`row`、`open_issue`、`related` は Work Item #85 の節と同じ。結果の一覧の行（`> ` か空白 2 つの後のキー）も `rows` で読める。

### K・W・S. 操作と期待結果

開いた詳細のタイトルが O であることを先に確かめる（違えば行を数え直す）。送った後は 5 秒、探した後は 4 秒待って画面を読む。

| ケース | 操作 | 期待結果 | 観測方法 |
| --- | --- | --- | --- |
| K0 開く | `hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"`、5秒後に `open_issue "$O_KEY"`、`k0a-detail`。`hc keys "$TT" l` に関連のタブまで `[` か `]`（前のタブの記憶による）、`k0c-related`。`hc keys "$TT" d`、1秒後に `k0d-d-empty` | k0a: 「詳細 $O_KEY」、属性の表の `関連課題` が `-`。k0c: 関連のタブに `  ありません`、最下行が ` ↑↓選択 []タブ Enter開く a関連追加 d関連解除 Esc閉じる Ctrl+C終了`。k0d: 解除の枠が出ない（`grep -c 関連課題の解除` が 0）、最下行は k0c と同じ | `grep -o '関連課題 *[^│]*'`、`tail -1`、`grep -c` |
| K1 課題キーで探す | `hc keys "$TT" a`、1秒後に `hc send "$TT" " $KT_KEY "`（前後に空白）、4秒後に `k1-found` | 枠 ` 関連課題の追加 $O_KEY `、`課題キーかキーワード:  $KT_KEY`。結果は `> $KT_KEY` の 1 行だけ（別のプロジェクトでも、プロジェクトの一覧で絞らない）。最下行 ` ↑↓選択 Enter選ぶ Esc入力へ戻る Ctrl+C終了` | `rows k1-found` が `$KT_KEY` の 1 行、`tail -1` |
| K2 確認 | `hc keys "$TT" enter`、1秒後に `k2-confirm` | 「次の課題を関連課題に追加します:」と `$KT_KEY` の行、最下行 ` y 送信  n/Esc 一覧へ戻る  Ctrl+C 終了` | 画面のテキスト |
| K3 追加 | `hc keys "$TT" y`、5秒後に `k3-after`。`related k3o "$O_KEY"`、`related k3kt "$KT_KEY"`。`hc keys "$TT" esc`、1秒後に `k3-attributes` | k3-after: ポップアップが閉じ、関連のタブに `> $KT_KEY`。`k3o.expect` が `$KT_KEY` だけ、`k3kt.expect` が `before-$KT_KEY.json` のキーに `$O_KEY` を足したもの（相手の側にも出る）。k3-attributes: `関連課題` が `1 件` | `rows k3-after`、`.expect`、`grep -o '関連課題 *[^│]*'` |
| K4・K5 解除 | `hc keys "$TT" l`、1秒後に `hc keys "$TT" d`、1秒後に `k4-remove-confirm`。`hc keys "$TT" y`、5秒後に `k5-removed`。`related k5o "$O_KEY"`、`related k5kt "$KT_KEY"`。`hc keys "$TT" esc`、1秒後に `k5-attributes` | k4: 枠 ` 関連課題の解除 $O_KEY `、「次の課題の関連を解除します:」と `$KT_KEY` の行、最下行 ` y 送信  n/Esc 取消  Ctrl+C 終了`。k5: 関連のタブが `  ありません`。`k5o.expect` が空、`k5kt.expect` が `before-$KT_KEY.json` のキーと同じ（両側から消える）。k5-attributes: `関連課題` が `-` | 同上 |
| W1 キーワードで探す | `"$BL" issue list -p all "$WORD" --limit 20 --json \| jq -r '.items[].issueKey' > "$EV/w.expect"`。`hc keys "$TT" l`、1秒後に `hc keys "$TT" a`、1秒後に `hc send "$TT" "$WORD"`、4秒後に `w1-found` | 結果の行のキーが `w.expect` と同じ順（全プロジェクト、更新日時の降順、20 件まで）。`$W_KEY` を含む | `diff "$EV/w.expect" <(rows w1-found)` |
| W3 追加 | `w.expect` の `$W_KEY` の位置まで `down`、`enter`、1秒後に `w2-confirm`、`hc keys "$TT" y`、5秒後に `w3-after`。`related w3o "$O_KEY"`、`related w3w "$W_KEY"`。`esc`、`w3-attributes` | w2: 確認に `$W_KEY` の行。w3-after: 関連のタブに `$W_KEY`。`w3o.expect` が `$W_KEY` だけ、`w3w.expect` が前のキーに `$O_KEY` を足したもの。`関連課題` が `1 件` | K3 と同じ |
| W5 解除 | K4・K5 と同じ操作で `w4-remove-confirm`、`w5-removed`、`related w5o`、`related w5w`、`w5-attributes` | 確認に `$W_KEY` の行。両側から消え、`関連課題` が `-` | K5 と同じ |
| S 自分自身 | `hc keys "$TT" l`、1秒後に `a`、`hc send "$TT" "$O_KEY"`、4秒後に `s1-found`。`hc keys "$TT" enter`、1秒後に `s2-refused`。`hc keys "$TT" esc esc`、1秒後に `s3-back`。`"$A" related "$O_KEY"` | s1: 結果に `> $O_KEY` の 1 行。s2: 確認に進まず（`grep -c 次の課題を関連課題に追加します` が 0）、結果の一覧のまま、最下行 ` 開いている課題自身は関連課題にできません`。s3: 関連のタブが `  ありません`。`related` が 0 件（送っていない） | `tail -1`、`grep -c`、`jq length` |
| Z 終了と前後の状態 | `hc keys "$TT" esc q`、1秒後に `hc send "$TT" "echo \"bl exit=\$?\""`、`z-after-q`。`for k in "$O_KEY" "$KT_KEY" "$W_KEY"; do "$A" related "$k" > "$EV/after-$k.json"; cmp "$EV/before-$k.json" "$EV/after-$k.json"; done` | `bl exit=0`。3 つとも差分なし（関連は残っていない） | `cmp` が何も出さない |
| U 利用者の端末（ユーザー） | ユーザーが truecolor の端末で、有料プランのスペースの課題の関連のタブから、課題キーとキーワードのそれぞれで相手を選んで追加し、`d` で解除する | 入力欄・結果の一覧・確認・結果の流れと案内が読める。最終受入 | ユーザーの目視。Agent の確認で代替しない |

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`cands.tsv` は `$T` の下なので一緒に消える）。

### 証拠

`*.screen`、`*.expect`、`*.shown`、`*-related.json`、`before-*.json`、`after-*.json`、`w.expect`、`project-list.*`、`issue-list-*.*`、`data.txt`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題キー（O、KT、W）と語、前後の関連、各ケースの期待と観測、429 の有無、未確認の範囲を書く。

### 注意

- 実行できるのは親子課題と関連課題が使える有料プランのスペースだけ。スペースの識別子と期限は Map に書かない。
- 関連は 1 組ずつ追加してすぐ解除し、最後に残さない。同じ相手の再追加は API がエラーにせず 200 を返す（設計書の「確認済みの事実」）ので、`bl` も断らない（新しい拒否条件は作らない）。
- キーワードの検索は、作成の直後の課題と 1 文字の語では当たらないことがある（設計書の既知の制限）。W は準備の探索で実際に当たった課題と語を使う。
- 結果不明・実施済み（結果の文を出して `Esc` で閉じるだけ、取り直す、再送しない）、未実施（下の行にエラーを出し、追加は結果の一覧、解除は関連のタブへ戻り、取り直さない）、探している間の `Esc` と古い応答を捨てること、探す要求の失敗、送信中のキーを受けないこと、空の入力は、実物で起こせないので自動テストが保証する: 判定は `tui::state::tests::is_issue_key_accepts_a_key_with_surrounding_spaces`、`is_issue_key_rejects_inputs_that_are_searched_as_keywords`。状態の遷移は `add_related_with_an_issue_key_fetches_that_issue_and_sends_once_after_confirming`、`add_related_with_a_keyword_searches_all_projects_and_lets_the_user_pick_a_row`、`add_related_refuses_the_opened_issue_itself_without_sending`、`add_related_input_steps_back_with_esc_and_ignores_an_empty_input`、`add_related_discards_stale_candidates_and_shows_a_lookup_failure_on_the_bottom_line`、`remove_related_confirms_the_selected_row_and_sends_delete_once`、`remove_related_does_nothing_without_rows`、`related_write_not_performed_shows_the_error_and_returns_to_editing_without_refreshing`、`related_write_unknown_or_performed_shows_the_result_refreshes_and_closes_only_with_esc`、`related_write_response_for_another_request_is_discarded`、`add_related_is_only_on_the_related_tab_and_pasting_goes_to_the_input`、`related_edit_is_refused_while_following_a_related_row`。描画は `tui::view::tests::related_tab_guides_a_and_d_and_the_add_popup_walks_through_input_results_confirm_and_result`、`related_tab_d_confirms_removal_of_the_selected_row`。書込みの結果の判定は `api::tests::post_expecting_200_is_performed_and_201_is_unknown`、`delete_200_returns_body`、`delete_404_is_not_performed_with_backlog_errors`。

## Work Item #97: `bl-cli` の `--attach`

- 担当: N・E・L・Z は Agent（Worker か Root が実行し、Root が照合する）。V（Web 画面の目視）はユーザー。Agent の確認で代替しない。
- 入口: `bl-cli issue create`、`issue update`、`issue comment add`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 有料プランのスペース（フリープランは 1 課題 1 個までで、複数の添付と同名を確かめられない）と、文字の書式が Markdown のプロジェクト。なければ BLOCKED。
- 書込み: 1回の run で、課題の作成 2 件（A、B。失敗の再実行を含めて 3 件以内）、更新とコメント 8 回（12 回以内）、添付 13 個（15 個以内）、大きいファイル 1 回。件名は `[bl-verify] attach` で始める。他の課題とプロジェクトの設定は変更しない。課題は残る。上限を超えそうなら止まって確認する。
- 動作（設計書「添付ファイル」、#97）: ファイルを確かめてから送り、最後に課題かコメントの書込みを 1 回送る。画像は、本文が参照していなければ `![image][送る名前]` を末尾に足す。課題の添付と同名（大文字と小文字を区別しない）なら空いている番号の名前で送る。画像の名前の `[` `]` は `_` にする。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。検証用のファイルは `$T/files` に作る（後始末で消える）。小さい PNG は、Web 画面で見分けられるように 1 色ずつ変える。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
$R "$EV" status-json "$BL" status list -p "$P" --json
TY=$(jq -r '.items[0].id' "$EV/issue-type-json.stdout"); PR=$(jq -r '.items[0].id' "$EV/priority-json.stdout"); ST2=$(jq -r '.items[1].id' "$EV/status-json.stdout")
F=$T/files; mkdir -p "$F/blue" "$F/yellow"
# png <出力先> <RRGGBB>: 64x64 の 1 色の PNG
png() {
  perl -MCompress::Zlib -e '
    my $c = pack("H6", $ARGV[0]);
    sub chunk { my ($t, $d) = @_; pack("N", length $d) . $t . $d . pack("N", crc32($t . $d)) }
    binmode STDOUT;
    print "\x89PNG\r\n\x1a\n", chunk("IHDR", pack("NNCCCCC", 64, 64, 8, 2, 0, 0, 0)),
      chunk("IDAT", compress(("\0" . $c x 64) x 64)), chunk("IEND", "");' "$2" > "$1"
}
png "$F/same.png" ff0000; png "$F/blue/same.png" 0000ff; png "$F/yellow/SAME.png" ffff00
png "$F/a[1].png" 00ff00; png "$F/ref.png" ff00ff; png "$F/q\"1.png" 00ffff; png "$F/q\"2.png" ff8800; png "$F/clear.png" 888888
echo "blverify log" > "$F/log.txt"
: > "$F/empty.txt"
dd if=/dev/zero of="$F/over.bin" bs=1 count=0 seek=52428801 2>/dev/null     # 疎なファイル（50 MiB + 1 バイト）
dd if=/dev/urandom of="$F/large.bin" bs=1048576 count=40 2>/dev/null
# check <ケース名> <jq の条件> [jq の引数...]: 標準出力の JSON が条件を満たし、終了 0 なら ok
check() {
  local c=$1 q=$2; shift 2
  if [ "$(cat "$EV/$c.exit")" = 0 ] && jq -e "$@" "$q" "$EV/$c.stdout" > /dev/null; then echo "ok $c"; else echo "NG $c"; fi | tee -a "$EV/checks.txt"
}
# rejected <ケース名>: 入力エラー（終了 2、kind が input、未実施、標準出力は空）なら ok
rejected() {
  if [ "$(cat "$EV/$1.exit")" = 2 ] && [ ! -s "$EV/$1.stdout" ] &&
    jq -e '.error.kind=="input" and .error.write=="not_performed"' "$EV/$1.stderr" > /dev/null; then echo "ok $1"; else echo "NG $1"; fi | tee -a "$EV/checks.txt"
}
TAG="[bl-verify] attach $(date +%Y%m%d-%H%M%S)"
```

### N. 添付と画像の記述

```sh
$R "$EV" n1-create "$BL" issue create -p "$P" --title "$TAG A" --issue-type-id "$TY" --priority-id "$PR" --body "本文" \
  --attach "$F/same.png" --attach "$F/log.txt" --attach "$F/a[1].png" --json
A=$(jq -r .issueKey "$EV/n1-create.stdout")
check n1-create '.description=="本文\n\n![image][same.png]\n![image][a_1_.png]" and ([.attachments[].name]|sort)==(["same.png","log.txt","a_1_.png"]|sort)'

$R "$EV" n2-same "$BL" issue update "$A" --attach "$F/blue/same.png" --attach "$F/log.txt" --json
check n2-same '.description==$old+"\n\n![image][same (1).png]" and ([.attachments[].name] | contains(["same (1).png","log (1).txt"]) and length==5)' \
  --arg old "$(jq -r .description "$EV/n1-create.stdout")"

$R "$EV" n3-referenced "$BL" issue comment add "$A" --body "前 ![image][ref.png] 後" --attach "$F/ref.png" --json
check n3-referenced '.content=="前 ![image][ref.png] 後"'

$R "$EV" n4-comment "$BL" issue comment add "$A" --attach "$F/yellow/SAME.png" --attach "$F/log.txt" --json
check n4-comment '.content=="![image][SAME (2).png]"'

$R "$EV" n5-comment-text "$BL" issue comment add "$A" --attach "$F/log.txt" --json
$R "$EV" n5-latest "$BL" issue comment list "$A" --limit 1 --json
check n5-comment-text '.issueKey==$a and ([.attachments[].name] | contains(["ref.png","SAME (2).png","log (2).txt","log (3).txt"]) and length==9)' --arg a "$A"
check n5-latest '.items[0] | (.content // "")=="" and ([.changeLog[].field]|index("attachment")!=null)'

$R "$EV" n6-comment-status "$BL" issue comment add "$A" --body "状態も変える" --status-id "$ST2" --attach "$F/q\"2.png" --json
$R "$EV" n6-latest "$BL" issue comment list "$A" --limit 1 --json
check n6-comment-status '.status.id==$s and ([.attachments[].name]|index("q\"2.png")!=null)' --argjson s "$ST2"
check n6-latest '.items[0].content=="状態も変える\n\n![image][q\"2.png]"'

$R "$EV" n7-create "$BL" issue create -p "$P" --title "$TAG B" --issue-type-id "$TY" --priority-id "$PR" --attach "$F/q\"1.png" --json
B=$(jq -r .issueKey "$EV/n7-create.stdout")
check n7-create '.description=="![image][q\"1.png]" and [.attachments[].name]==["q\"1.png"]'

$R "$EV" n8-clear "$BL" issue update "$B" --clear body --attach "$F/clear.png" --json
check n8-clear '.description=="![image][clear.png]" and (.attachments|length)==2'
echo "P=$P A=$A B=$B" > "$EV/data.txt"
```

| ケース | 確かめること |
| --- | --- |
| N1 | 作成で画像 2 つと画像以外 1 つ。本文の末尾に、空行をはさんで画像の記述が 1 行ずつ足される。`a[1].png` は `a_1_.png` で付き、記述も同じ名前 |
| N2 | 課題に同名があるときの更新。`same (1).png` と `log (1).txt` で付き、今の本文に `same (1).png` の記述だけが足される |
| N3 | 本文が参照している画像のコメント。本文が変わらない |
| N4 | 添付だけのコメント。記述が本文になる。大文字の `SAME.png` も重なりとして数え `SAME (2).png` |
| N5 | 画像以外だけのコメント。応答は課題 object で、最新のコメントは本文なしで変更履歴だけ |
| N6 | 状態の変更つきのコメント。本文、状態、添付が 1 件にまとまる。`"` を含む名前がそのまま付く |
| N7 | 本文なしの作成。本文が記述だけになる |
| N8 | `--clear body` との併用。本文が記述だけになる |

### E. 入力エラー（何も送らない）

```sh
$R "$EV" e-before "$BL" issue view "$A" --json
$R "$EV" e1-missing "$BL" issue update "$A" --attach "$F/log.txt" --attach "$F/no-such-file.txt" --json
$R "$EV" e2-directory "$BL" issue update "$A" --attach "$F" --json
$R "$EV" e3-empty "$BL" issue comment add "$A" --body "送らない" --attach "$F/empty.txt" --json
$R "$EV" e4-over "$BL" issue update "$A" --attach "$F/over.bin" --json
$R "$EV" e5-same-images "$BL" issue update "$A" --attach "$F/same.png" --attach "$F/yellow/SAME.png" --json
$R "$EV" e6-create "$BL" issue create -p "$P" --title "$TAG X" --issue-type-id "$TY" --priority-id "$PR" --attach "$F/empty.txt" --json
for c in e1-missing e2-directory e3-empty e4-over e5-same-images e6-create; do rejected "$c"; done
$R "$EV" e-after "$BL" issue view "$A" --json
if cmp "$EV/e-before.stdout" "$EV/e-after.stdout"; then echo "ok e-unchanged"; else echo "NG e-unchanged"; fi | tee -a "$EV/checks.txt"
```

期待: どれも終了 2、`kind` が `input`、`write` が `not_performed`、標準出力は空。前後の課題 A が同じ（更新日時も変わらない）。

### L・Z. 大きいファイルと、`--attach` なしの更新

```sh
date +%s > "$EV/l1-start.txt"
$R "$EV" l1-large "$BL" issue update "$B" --attach "$F/large.bin" --json
date +%s > "$EV/l1-end.txt"
check l1-large '.description==$old and any(.attachments[]; .name=="large.bin" and .size==41943040)' --arg old "$(jq -r .description "$EV/n8-clear.stdout")"

$R "$EV" z1-plain "$BL" issue update "$A" --title "$TAG A2" --json
check z1-plain '.summary==$t and .description==$old.description and .attachments==$old.attachments' --arg t "$TAG A2" --argjson old "$(cat "$EV/e-after.stdout")"
grep -c '^NG' "$EV/checks.txt"   # 0
```

期待: L1 は約 40 MB の送信が成功し（かかった秒数を record に書く。30 秒を超えても失敗しない。画像ではないので本文は変わらない）、Z1 は件名だけが変わる。`checks.txt` は 19 行で全部 `ok`。

### V. Web 画面の目視（ユーザー）

課題 A を Backlog の Web 画面で開く。

- 本文に、赤（`same.png`）、緑（`a_1_.png`）、青（`same (1).png`）の画像がこの順に出る。青の位置に赤が出れば、同名の扱いの誤り。
- コメントに、紫（`ref.png`）、黄（`SAME (2).png`）、橙（`q"2.png`）の画像が出る。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `checks.txt`、`data.txt`、`l1-start.txt`、`l1-end.txt`、`source.txt`、`record.md`。`record.md` に、課題 A と B のキー、書込みと添付の数、各ケースの成否、V の結果（未実施なら未確認）を書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- N のケースは前のケースの添付の数と名前に依存する。途中で失敗したら、直した後に新しい run で最初から実行する（書込みの上限に数える）。
- 送信の本体の形（`filename` の `\"`）と、送信の失敗（4xx、5xx、切断）が常に未実施になることは、`src/api.rs` の自動テスト（`upload_attachment_sends_the_file_with_an_escaped_name`、`upload_attachment_failures_are_always_not_performed`）が保証する。送る名前と記述の細かい規則は `src/attachment.rs` の自動テスト。
- Backlog 記法のプロジェクトで記述を足さないこと、更新で今の本文を取得できないときに更新を送らないことは、ここでは起こせないので `src/bin/bl-cli.rs` の `Attachments` と `run_update` のコードで確かめる。

## Work Item #98: `bl-cli issue attachment list` と `download`

- 担当: 全ケース Agent（Worker か Root が実行し、Root が照合する）。ユーザーは最終受入だけ。
- 入口: `bl-cli issue attachment list`、`issue attachment download`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: 有料プランのスペース（フリープランは 1 課題 1 個までで、2 個の添付を作れない）と、文字の書式が Markdown のプロジェクト。なければ BLOCKED。`cmp`、`shasum`、`base64` がある。
- 書込み: 確かめる 2 つのコマンドは読取りだけ。準備のために 1回の run で、課題の作成 1 件、更新 1 回、添付 3 個（うち大きいファイル 1 個）。G を飛ばせば更新 0 回、添付 2 個。件名は `[bl-verify] attach` で始める。他の課題とプロジェクトの設定は変更しない。課題は残る。上限を超えそうなら止まって確認する。
- 動作（設計書「添付ファイル」、#98）: 一覧は課題の添付を出す（ユーザー情報は `id`、`userId`、`name` だけ）。ダウンロードは、課題の添付の一覧から名前を得て、実行したディレクトリか `--dir` に保存し、保存したパスを出す。同じ名前があれば上書きせず `名前 (1).拡張子` にする。ディレクトリは作らない。

### 準備

名前、ID、課題キーは実行時に得る（Map に書かない）。検証用のファイルと保存先は `$T` の下に作る（後始末で消える）。

```sh
R=$PWD/.pi/skills/verify-project/scripts/run-case.sh   # cd しても使えるよう絶対パス
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
TY=$(jq -r '.items[0].id' "$EV/issue-type-json.stdout"); PR=$(jq -r '.items[0].id' "$EV/priority-json.stdout")
F=$T/files; mkdir -p "$F" "$T/cwd" "$T/out"
echo "blverify log" > "$F/log.txt"
# 1x1 の PNG
echo iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg== | base64 -d > "$F/shot.png"
# ok <名前> <コマンド...>: コマンドが成功すれば ok
ok() { c=$1; shift; if "$@" > /dev/null 2>&1; then echo "ok $c"; else echo "NG $c"; fi | tee -a "$EV/checks.txt"; }
# exited <ケース名> <終了コード>
exited() { [ "$(cat "$EV/$1.exit")" = "$2" ]; }
# rejected <ケース名>: 入力エラー（終了 2、kind が input、write のキーがない、標準出力は空）
rejected() { exited "$1" 2 && [ ! -s "$EV/$1.stdout" ] && jq -e '.error | .kind=="input" and (has("write")|not)' "$EV/$1.stderr"; }
# files: 保存先のファイルの一覧と中身の hash
files() { find "$T/cwd" "$T/out" -type f -exec shasum {} + | sort; }

$R "$EV" p1-create "$BL" issue create -p "$P" --title "[bl-verify] attach $(date +%Y%m%d-%H%M%S) wi98" --issue-type-id "$TY" --priority-id "$PR" \
  --body "一覧とダウンロードの確認" --attach "$F/log.txt" --attach "$F/shot.png" --json
A=$(jq -r '.issueKey // empty' "$EV/p1-create.stdout")   # 空なら止まる（同じ作成を繰り返さない）
echo "P=$P A=$A" > "$EV/data.txt"
```

### A. 一覧

```sh
$R "$EV" a1-json "$BL" issue attachment list "$A" --json
$R "$EV" a2-text "$BL" issue attachment list "$A"
ok a1-items jq -e --argjson l "$(stat -f %z "$F/log.txt")" --argjson s "$(stat -f %z "$F/shot.png")" \
  'keys==["items"] and ([.items[]|{name,size}]|sort_by(.name))==[{name:"log.txt",size:$l},{name:"shot.png",size:$s}]' "$EV/a1-json.stdout"
ok a1-user jq -e 'all(.items[]; (.createdUser|keys)==["id","name","userId"])' "$EV/a1-json.stdout"
jq -r '.items[] | [.id, .name, .size, .createdUser.name, .created] | map(tostring) | join("\t")' "$EV/a1-json.stdout" > "$EV/a2-expected.txt"
ok a2-same-as-json cmp "$EV/a2-expected.txt" "$EV/a2-text.stdout"
ok a2-columns awk -F'\t' 'NF!=5 {bad=1} END {exit bad || NR!=2}' "$EV/a2-text.stdout"
no_mail() { ! grep -e mailAddress -e @ "$EV/a1-json.stdout" "$EV/a2-text.stdout"; }
ok a3-no-mail no_mail
LOG=$(jq -r '.items[]|select(.name=="log.txt").id' "$EV/a1-json.stdout"); SHOT=$(jq -r '.items[]|select(.name=="shot.png").id' "$EV/a1-json.stdout")
```

| ケース | 期待結果 |
| --- | --- |
| A1 | `{"items":[...]}` に 2 件。名前と大きさが元のファイルと同じ。登録者のキーは `id`、`name`、`userId` だけ |
| A2 | 1 件 1 行、5 列のタブ区切りで、JSON の ID・名前・大きさ・登録者の名前・登録日時と一致する |
| A3 | どちらの出力にも `mailAddress` と `@` がない（登録者の名前や `userId` 自体に `@` があれば NG になるので、`.stdout` を見て record に書く） |

### D. ダウンロード

```sh
(cd "$T/cwd" && $R "$EV" d1-cwd "$BL" issue attachment download "$A" "$LOG")
ok d1-path test "$(cat "$EV/d1-cwd.stdout")" = ./log.txt
ok d1-content cmp "$F/log.txt" "$T/cwd/log.txt"
files > "$EV/d1-files.txt"
(cd "$T/cwd" && $R "$EV" d2-again "$BL" issue attachment download "$A" "$LOG" --json)
ok d2-path jq -e '.=={"path":"./log (1).txt"}' "$EV/d2-again.stdout"
ok d2-content cmp "$F/log.txt" "$T/cwd/log (1).txt"
ok d2-first-unchanged shasum -c "$EV/d1-files.txt"
$R "$EV" d3-dir "$BL" issue attachment download "$A" "$SHOT" --dir "$T/out" --json
ok d3-path jq -e --arg p "$T/out/shot.png" '.=={"path":$p}' "$EV/d3-dir.stdout"
ok d3-content cmp "$F/shot.png" "$T/out/shot.png"
$R "$EV" d4-dir-again "$BL" issue attachment download "$A" "$SHOT" --dir "$T/out"
ok d4-path test "$(cat "$EV/d4-dir-again.stdout")" = "$T/out/shot (1).png"
ok d4-content cmp "$F/shot.png" "$T/out/shot (1).png"
files > "$EV/d4-files.txt"
ok d4-count test "$(wc -l < "$EV/d4-files.txt")" -eq 4
```

| ケース | 期待結果 |
| --- | --- |
| D1 | `--dir` なし。空の作業ディレクトリに `log.txt` ができ、元と一致する。固定表示は `./log.txt` の 1 行 |
| D2 | 同じ添付の 2 回目。`log (1).txt` になり、JSON は `path` だけ。1 回目のファイルは変わらない |
| D3 | `--dir`。指定したディレクトリに `shot.png` ができ、元と一致する |
| D4 | `--dir` の 2 回目。`shot (1).png` になり、固定表示は 1 行のパス。ファイルは全部で 4 つ（書きかけなし） |

### E. 失敗（何も書かない）

```sh
$R "$EV" e1-no-id "$BL" issue attachment download "$A" 1 --dir "$T/out" --json   # この課題にない ID
$R "$EV" e2-no-dir "$BL" issue attachment download "$A" "$LOG" --dir "$T/none" --json
(cd "$T/cwd" && $R "$EV" e3-empty-dir "$BL" issue attachment download "$A" "$LOG" --dir "" --json)
for c in e1-no-id e2-no-dir e3-empty-dir; do ok "$c" rejected "$c"; done
ok e2-not-created test ! -e "$T/none"
files > "$EV/e-files.txt"
ok e-unchanged cmp "$EV/d4-files.txt" "$EV/e-files.txt"
```

期待: どれも終了 2、`kind` が `input`、`write` のキーなし、標準出力は空。`$T/none` は作られず、保存先のファイルは前と同じ。

### G. 大きいファイル

```sh
dd if=/dev/urandom of="$F/large.bin" bs=1048576 count=40 2>/dev/null
$R "$EV" g1-attach "$BL" issue update "$A" --attach "$F/large.bin" --json
LARGE=$(jq -r '.attachments[]|select(.name=="large.bin").id' "$EV/g1-attach.stdout")
date +%s > "$EV/g2-start.txt"
$R "$EV" g2-large "$BL" issue attachment download "$A" "$LARGE" --dir "$T/out" --json
date +%s > "$EV/g2-end.txt"
ok g2-exit exited g2-large 0
ok g2-content cmp "$F/large.bin" "$T/out/large.bin"
```

期待: 約 40 MB のダウンロードが成功し、元と一致する。かかった秒数（`g2-end.txt` − `g2-start.txt`）を record に書く。30 秒未満で終わったら、時間切れを長くした効果はこの run では観測できていないと書く。

最後に `grep -c '^NG' "$EV/checks.txt"` が 0 であること。`checks.txt` は 22 行（G を飛ばせば 20 行）。

### 証拠

各ケースの `.cmd`、`.exit`、`.stdout`、`.stderr` と `checks.txt`、`data.txt`、`a2-expected.txt`、`d1-files.txt`、`d4-files.txt`、`e-files.txt`、`g2-start.txt`、`g2-end.txt`、`source.txt`、`record.md`。`record.md` に、課題のキー、書込みと添付の数、各ケースの成否、G の秒数（飛ばしたら未確認）を書く。保存前に SKILL.md 手順 4 の key とスペース URL の確認を行う。

### 注意

- A・D・E は読取りだけなので、同じ課題 `$A` で繰り返せる。保存先が空であることを前提とするので、繰り返すときは `$T/cwd` と `$T/out` を作り直す。課題と添付は作り直さない（書込みの上限に数える）。
- 保存の細かい規則（名前の最後の部分だけを使う、空・`.`・`..` を断る、失敗したら書きかけを消す）は `src/attachment.rs` の自動テスト（`download_file_name_*`、`save_new_file_*`）が保証する。時間切れの長さそのものは、`src/api.rs` の `with_file_timeouts` のコードで確かめる。
- `bl` のリンクのタブの `d` は同じ保存の処理を使う。画面の動作は Work Item #68 の節で確かめる。

## Work Item #99: `bl` のフォームの添付の欄

- 担当: C・U・K・E・Q は Agent（Worker か Root が実行し、Root が照合する）。V（Finder からのドロップと、確認画面の読みやすさ）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。結果の照合は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #6 の節の前提（`HC_TERMINAL_ID`、`herdr-app`、`hc`）と、Work Item #97 の節の前提（有料プランのスペース、書式が Markdown のプロジェクト）。なければ BLOCKED。状態が 2 つ以上ある。
- 書込み: 1回の run で、課題の作成 1 件（A）、更新とコメント 4 回、添付 7 個。件名は `[bl-verify] attach` で始める。他の課題とプロジェクトの設定は変更しない。課題は残る。上限を超えそうなら止まって確認する。
- 動作（設計書「添付ファイル」、README の「作成、更新、コメントの追加と編集のフォームのキー」）: 添付の項目（`F`）で、`a` か貼付けでパスの入力欄が開き、`Enter` でファイルを確かめて一覧に加える。`Esc` は入力だけをやめる。`d` で外す。確認画面に、本文の末尾に足す行と `元の名前 → 送る名前（大きさ）` を出す。
- `hc send` は、相手が bracketed paste を有効にしていれば貼付けとして包んで送り、その後に Enter を送る（Work Item #10 の E15）。添付の項目では、貼付けで入力欄が開いて文字が入り、Enter で一覧に加わる。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #97 の節の「準備」の関数 `png` と `check` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
$R "$EV" status-json "$BL" status list -p "$P" --json
ST2=$(jq -r '.items[1].id' "$EV/status-json.stdout")
F=$T/files; mkdir -p "$F" "$T/work/.backlog"
png "$F/a b[1].png" 00ff00; png "$F/ref.png" ff00ff; png "$F/st.png" ff8800
echo "blverify log" > "$F/log.txt"; echo typed > "$T/work/t.txt"; echo removed > "$F/gone.txt"
jq -n --arg p "$P" --arg t "$(jq -r '.items[0].name' "$EV/issue-type-json.stdout")" --arg r "$(jq -r '.items[0].name' "$EV/priority-json.stdout")" \
  '{project:$p, issue:{create:{issueType:$t, priority:$r}}}' > "$T/work/.backlog/settings.json"
# 本文の editor の代わり: $T/body.md の内容を書くだけ
printf '#!/bin/sh\ncat "%s" > "$1"\n' "$T/body.md" > "$T/ed.sh"; chmod +x "$T/ed.sh"
jq --arg e "$T/ed.sh" '. + {editor:[$e]}' "$T/xdg/backlog/config.json" > "$T/c.json" && mv "$T/c.json" "$T/xdg/backlog/config.json"
mark() { echo "$1 $2" | tee -a "$EV/checks.txt"; }
# see <ケース名> <文字>...: 全部の文字が画面に出るまで（最大 15 秒）待って画面を保存する。出れば ok
see() {
  local n=$1 i w miss; shift   # subshell にしない（NG のとき、下で呼出し元の hc を置き換える）
  for i in $(seq 30); do
    sleep 0.5; "$S" "$EV" "$n" "$TT" > /dev/null; miss=""
    for w in "$@"; do grep -qF -- "$w" "$EV/$n.screen" || miss=$w; done
    [ -z "$miss" ] && break
  done
  if [ -z "$miss" ]; then mark ok "$n"; return; fi
  mark "NG（${miss}）" "$n"
  hc() { echo "NG があるので送らない" >&2; return 1; }   # 続きのキーが別の画面に届いて、別の課題を書き換えるのを防ぐ
}
# lacks <ケース名> <文字>: see で保存した画面に文字がなければ ok
lacks() { if grep -qF -- "$2" "$EV/$1.screen"; then mark "NG（${2}）" "$1-lacks"; else mark ok "$1-lacks"; fi; }
latest() { $R "$EV" "$1" "$BL" issue comment list "$A" --limit 1 --json; }
TAG="[bl-verify] attach $(date +%Y%m%d-%H%M%S) wi99"
hc send "$TT" "stty size"   # 元の大きさを record に書く
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"
see start "課題 $P  ページ 1/" "?ヘルプ"   # 「取得中」の間は c が無視されるので、件数が出るまで待つ
```

送信どうしは 5 秒以上あける（書込みの後に課題一覧を取り直す。検索 API の回数の制限は Work Item #6 の節と同じ）。

### C. 作成（手入力、引用符つきの貼付け、外す、ないファイル、長い本文）

```sh
{ echo "先頭の行"; for i in $(seq 40); do echo "本文 $i"; done; } > "$T/body.md"
cp "$T/body.md" "$EV/c-body.md"
hc keys "$TT" c; see c1-form "課題の作成 $P" "添付 (F): なし"
hc send "$TT" "$TAG A"; sleep 1; hc keys "$TT" esc          # 件名（Enter で確認画面へ進むので戻る）
hc keys "$TT" tab shift+e e; see c2-body "本文 (E): 41行 先頭の行"
hc keys "$TT" shift+f a t . t x t; see c3-typed "パス: t.txt" "Enter 一覧に加える" "Esc 入力をやめる"
hc keys "$TT" enter; see c4-added "添付 (F): 1件" "> t.txt（6 B）" "a 追加  d 外す"
hc send "$TT" "'$F/a b[1].png' '$F/log.txt'"; see c5-pasted "添付 (F): 3件" "  a b[1].png（" "> log.txt（13 B）"
hc send "$TT" "$F/log.txt $F/no-such.txt"; see c6-missing "添付 (F): 3件" "no-such.txt" "を読めません" "パス: "
hc keys "$TT" enter; hc keys "$TT" tab; see c7-still-open "添付 (F): 3件" "no-such.txt" "を読めません" "パス: "
hc keys "$TT" esc up up; see c8-first "> t.txt（6 B）"; lacks c8-first "パス: "
hc keys "$TT" d; see c9-removed "添付 (F): 2件" "> a b[1].png（"; lacks c9-removed "t.txt（6 B）"
hc keys "$TT" enter
see c10-confirm "課題の作成の確認 $P" "先頭の行" "入りきらない行は省略" "本文の末尾に足す行:" "![image][a b_1_.png]" "添付: a b[1].png → a b_1_.png（" "添付: log.txt（13 B）" "y で送信"
hc keys "$TT" y; see c11-result "作成しました: "
A=$(sed -n 's/.*作成しました: \([A-Z0-9_]*-[0-9]*\).*/\1/p' "$EV/c11-result.screen")   # 空なら止まる（同じ作成を繰り返さない）
echo "P=$P A=$A" > "$EV/data.txt"
hc keys "$TT" esc
$R "$EV" c-view "$BL" issue view "$A" --json
check c-view '.description==$b+"\n![image][a b_1_.png]" and ([.attachments[].name]|sort)==["a b_1_.png","log.txt"]' --rawfile b "$EV/c-body.md"
sleep 5
```

### U. 更新（課題に同名があるとき）

```sh
see u1-list "> " "$A"; hc keys "$TT" enter; see u2-detail "詳細 $A" "先頭の行"
hc keys "$TT" u; see u3-form "課題の更新 $A" "本文 (E): 43行" "添付 (F): なし"
hc keys "$TT" tab shift+f; hc send "$TT" "'$F/a b[1].png' $F/log.txt"; see u4-added "添付 (F): 2件"
hc keys "$TT" enter
see u5-confirm "課題の更新の確認 $A" "本文: 43行 先頭の行 -> 45行" "本文の末尾に足す行:" "![image][a b_1_ (1).png]" "添付: a b[1].png → a b_1_ (1).png（" "添付: log.txt → log (1).txt（13 B）"
hc keys "$TT" y; see u6-result "更新しました: $A"; hc keys "$TT" esc
$R "$EV" u-view "$BL" issue view "$A" --json
check u-view '.description==$old.description+"\n\n![image][a b_1_ (1).png]" and .summary==$old.summary and .status==$old.status and ([.attachments[].name]|sort)==["a b_1_ (1).png","a b_1_.png","log (1).txt","log.txt"]' \
  --argjson old "$(cat "$EV/c-view.stdout")"
sleep 5
```

### K. コメント（本文つき、画像以外だけ、状態の変更つき、未実施）

```sh
echo "コメントの本文" > "$T/body.md"
hc keys "$TT" a; see k1-form "コメントの追加 $A" "本文 (E): なし" "添付 (F): なし" "[x] "
hc keys "$TT" e; see k2-body "本文 (E): 1行 コメントの本文"
hc keys "$TT" shift+f; hc send "$TT" "$F/ref.png"; see k3-added "> ref.png（"
hc keys "$TT" enter; see k4-confirm "コメントの追加の確認 $A" "本文: 3行 コメントの本文" "本文の末尾に足す行:" "![image][ref.png]" "添付: ref.png（"
hc keys "$TT" y; see k5-result "コメントを追加しました: $A"; hc keys "$TT" esc
latest k1-latest; check k1-latest '.items[0].content=="コメントの本文\n\n![image][ref.png]"'
sleep 5

# 一覧に加えた後に消したファイル: 送れずに未実施。一覧が残り、外して別のファイルを送れる
hc keys "$TT" a; see k6-form "コメントの追加 $A" "[x] "
hc keys "$TT" shift+f; hc send "$TT" "$F/gone.txt"; see k7-added "> gone.txt（8 B）"
rm "$F/gone.txt"
hc keys "$TT" enter; see k8-confirm "本文: なし" "添付: gone.txt（8 B）"; lacks k8-confirm "本文の末尾に足す行"
hc keys "$TT" y; see k9-not-performed "コメントの追加 $A" "を読めません" "書込み: 未実施" "> gone.txt（8 B）"
latest k2-unchanged; check k2-unchanged '.items[0].id==$o.items[0].id' --argjson o "$(cat "$EV/k1-latest.stdout")"
hc keys "$TT" d; hc send "$TT" "$F/log.txt"; see k10-replaced "添付 (F): 1件" "> log.txt（13 B）"
hc keys "$TT" enter; see k11-confirm "本文: なし" "添付: log.txt → log (2).txt（13 B）"
hc keys "$TT" y; see k12-result "コメントを追加しました: $A"; hc keys "$TT" esc
latest k2-latest; check k2-latest '.items[0] | (.content // "")=="" and [.changeLog[].field]==["attachment"]'
sleep 5

hc keys "$TT" a; see k13-form "コメントの追加 $A" "[x] "
hc keys "$TT" shift+s j space shift+f; hc send "$TT" "$F/st.png"; see k14-added "> st.png（"
hc keys "$TT" enter; see k15-confirm "本文: 1行 ![image][st.png]" "状態: " " -> " "添付: st.png（"
hc keys "$TT" y; see k16-result "コメントを追加しました: $A"; hc keys "$TT" esc
latest k3-latest; check k3-latest '.items[0] | .content=="![image][st.png]" and ([.changeLog[].field]|sort)==["attachment","status"]'
$R "$EV" k-view "$BL" issue view "$A" --json
check k-view '.status.id==$s and .description==$old.description and (.attachments|length)==7 and ([.attachments[].name]|contains(["ref.png","log (2).txt","st.png"]))' \
  --argjson s "$ST2" --argjson old "$(cat "$EV/u-view.stdout")"
```

### E・Q. 破棄の確認、編集のフォーム、終了（送らない）

```sh
sleep 5
hc keys "$TT" u; see e1-form "課題の更新 $A" "本文 (E): 45行"
hc keys "$TT" tab shift+f; hc send "$TT" "$F/log.txt"; see e2-added "添付 (F): 1件"
hc keys "$TT" esc; see e3-discard "入力を破棄しますか？"; hc keys "$TT" y
hc keys "$TT" tab left left; see e4-comment "コメントの本文"      # 状態つき → 画像以外だけ → 本文つきのコメント
hc keys "$TT" e; see e5-edit "コメントの編集 $A" "本文 (E): 3行 コメントの本文"; lacks e5-edit "添付"
hc keys "$TT" esc
$R "$EV" e-view "$BL" issue view "$A" --json
if cmp "$EV/k-view.stdout" "$EV/e-view.stdout"; then mark ok e-unchanged; else mark NG e-unchanged; fi
hc keys "$TT" q; hc send "$TT" "echo \"bl exit=\$?\"; stty rows <元の行> cols <元の桁>"; see q1-quit "bl exit=0"
grep -c '^NG' "$EV/checks.txt"   # 0
```

| ケース | 確かめること |
| --- | --- |
| C | 手入力の相対パスと、`'…'` を含む 2 件の貼付けで加わる。1 件でもないファイルがあれば何も加わらず、理由と入力が残り、`Tab` でも移らない。`d` で外せる。41 行の本文でも、足す行と名前の変わる添付が確認画面に出る。作成した課題の本文と添付の名前が確認画面と同じ |
| U | 課題に同名があると、画像も画像以外も番号の付いた名前になる。本文の末尾に新しい名前の記述だけが足され、他の項目は変わらない |
| K1〜K5 | 本文と画像。本文に記述が足された 1 件のコメントになる |
| K6〜K12 | 画像以外だけ。本文のない変更履歴の 1 件になる。送る前にファイルが消えていたら「未実施」で、一覧が残り、コメントは増えない |
| K13〜K16 | 状態の変更つき。本文（記述だけ）・状態・添付が 1 件にまとまる |
| E・Q | 添付だけでも取消で破棄を確認する。コメントの編集のフォームに添付の欄がない。どれも課題を変えない |

`checks.txt` は 52 行で全部 `ok`。各 `.screen` の先頭の 25 行で、枠・項目・最下行の案内が崩れたり切れたりしていないことも見る。

### V. ユーザーの確認

自分の端末で `bl` を起動し、`[bl-verify] attach` の課題の更新かコメントの追加のフォームの添付の項目へ、Finder からファイルをドロップして `Enter` で加える（空白を含む名前と、複数のファイルを一度に）。一覧に加わること、確認画面の本文・足す行・添付の行が読みやすいことを見る。送らないときは `n`、`Esc`、`y` で閉じる。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`checks.txt`、`data.txt`、`*-view.*`、`*-latest.*`、`k2-unchanged.*`、`*-json.*`、`project-list.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 A のキー、端末の元の大きさ、書込みと添付の数、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- `see` が NG になると、その後の `hc` は何も送らない。残りは実行せずに後始末をして（pane は `HA` で閉じる）、原因を直してから新しい run で最初から行う。
- U と K は前のケースの添付の名前に依存する。途中で失敗したら、直した後に新しい run で最初から実行する（書込みの上限に数える）。
- 自動テストが担う保証: パスの読み方（`src/attachment.rs` の `read_paths_*`）、古い検査の結果を捨てる・検査中の入力を変えない・送信の分け方・Backlog 記法で記述を足さない・未実施の後の一覧（`src/tui/state.rs` の `attach` を含む名前と `the_path_input_keeps_every_key_until_it_is_added_or_canceled`、`paste_goes_to_the_path_input_and_opens_it`、`backlog_notation_attaches_images_without_references`）、入りきらない添付の件数と長いパスのエラー（`src/tui/view.rs` の `confirm_screens_*`、`attachment_field_and_its_keys_fit_the_smallest_terminal`）。Backlog の拒否と通信の失敗での「未実施」は、ここでは起こさない（`src/api.rs` の `upload_attachment_failures_are_always_not_performed`）。

## Work Item #100: `l` の添付のタブ（一覧、`d` の保存、`x` の削除）

- 担当: L・D・X・Q は Agent（Worker か Root が実行し、Root が照合する）。V（タブの見た目と削除の流れ）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。期待値は `bl-cli`（`target/debug/bl-cli`）の `issue attachment list`。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #99 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、有料プランのスペース、書式が Markdown のプロジェクト）。件名が `[bl-verify] attach` で始まる、完了でない、添付が 10 個以下の課題が 1 件ある（Work Item #97・#99 の節で残る形）。なければ BLOCKED（この節では作らない）。
- 書込み: 1回の run で、コメントの追加 1 回（画像 1 個と画像以外 1 個を付ける）と、その 2 個の添付の削除。課題は作らない。**消してよいのは、この run で付けた 2 個だけ**（名前に run の時刻を入れて区別し、確認画面にその名前が出たことを `see` で確かめてから `y` を送る）。コメントは残る。
- 保存先は隔離した `HOME`（`$T/home`）の `Downloads`。利用者の `~/Downloads` には書かない。
- 動作（設計書「添付ファイル」の一覧とダウンロード、削除）: `l` のポップアップの 4 つ目のタブに、開いている課題の添付を全部（画像以外も）`名前 大きさ 登録者 登録日` で出す。フォーカスによらない。`Enter` は何もしない。`d` は `~/Downloads` に保存し、`x` は確認の `y` で 1 回だけ削除を送る。成功すると詳細とコメントを取り直す。本文やコメントに残る画像の記述は消さない。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #97 の節の「準備」の関数 `png` と `check` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
A=$(jq -r '[.items[] | select((.summary|startswith("[bl-verify] attach")) and .status.id!=4 and (.attachments|length)<=10)] | max_by(.attachments|length).issueKey // empty' "$EV/issue-list.stdout")   # 空なら BLOCKED
STAMP=$(date +%Y%m%d-%H%M%S); IMG=wi100-$STAMP.png; TXT=wi100-$STAMP.txt
F=$T/files; mkdir -p "$F" "$T/home/Downloads" "$T/work/.backlog"
png "$F/$IMG" 00ff00; echo "blverify wi100 $STAMP" > "$F/$TXT"
jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
echo "P=$P A=$A IMG=$IMG TXT=$TXT" > "$EV/data.txt"
list() { $R "$EV" "$1" "$BL" issue attachment list "$A" --json; }
# same_rows <画面> <list のケース名>: 添付のタブの行が API の一覧と同じ順・同じ値なら ok（`…` で切れた列は前方一致）
same_rows() {
  jq -r '.items[] | [.name, .size, (.createdUser.name // "-"), (.created | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601 + 32400 | strftime("%Y-%m-%d"))] | @tsv' "$EV/$2.stdout" > "$EV/$1.expect"
  if perl -Mutf8 -CSDA -e '
    sub size { my $b = shift; $b < 1024 ? "$b B" : $b < 1048576 ? sprintf("%.1f KB", $b / 1024) : sprintf("%.1f MB", $b / 1048576) }
    sub same { my ($s, $w) = @_; $s eq $w or ($s =~ s/…$// and index($w, $s) == 0) }
    open my $e, "<", $ARGV[0]; my @w = map { chomp; [split /\t/] } <$e>;
    open my $f, "<", $ARGV[1]; my @s;
    while (<$f>) { push @s, [$1, $2, $3, $4] if /^..│(?:> |  )(\S.*?) +([\d.]+ (?:B|KB|MB)) (.*?) +(\d{4}-\d\d-\d\d) *│/ }
    exit 1 unless @w and @w == @s;
    for my $i (0 .. $#w) { $w[$i][1] = size($w[$i][1]); same($s[$i][$_], $w[$i][$_]) or exit 1 for 0 .. 3 }
  ' "$EV/$1.expect" "$EV/$1.screen"; then mark ok "$1-rows"; else mark NG "$1-rows"; fi
}
# pick <画面> <名前>: 添付のタブで、タブを往復して先頭に戻してから、名前の行まで下げる
pick() {
  n=$("$BL" issue attachment list "$A" --json | jq --arg n "$2" '[.items[].name] | index($n)')
  hc keys "$TT" '[' ']'; i=0; while [ "$i" -lt "$n" ]; do hc keys "$TT" down; i=$((i+1)); done
  see "$1" "│> $2" "x削除"
}
# gone <画面> <名前>: 添付のタブの行から名前が消えるまで（最大 15 秒）待つ
gone() {
  for i in $(seq 30); do
    sleep 0.5; "$S" "$EV" "$1" "$TT" > /dev/null
    grep -qF "x削除" "$EV/$1.screen" && ! grep -qE "│(> |  )$2" "$EV/$1.screen" && { mark ok "$1"; return; }
  done
  mark "NG（$2 が残る）" "$1"
}
same_file() { if cmp "$1" "$2"; then mark ok "$3"; else mark NG "$3"; fi; }
```

書込み（コメントの追加 1 回）。失敗したら `bl` を起動せずに止まる:

```sh
list before
$R "$EV" add "$BL" issue comment add "$A" --body "wi100 $STAMP" --attach "$F/$IMG" --attach "$F/$TXT" --json
check add '.content==$c' --arg c "$(printf 'wi100 %s\n\n![image][%s]' "$STAMP" "$IMG")"
CID=$(jq -r .id "$EV/add.stdout")
list attached
check attached '([.items[].name]-[$old.items[].name]|sort)==[$i,$t]' --argjson old "$(cat "$EV/before.stdout")" --arg i "$IMG" --arg t "$TXT"
sleep 5
```

### L・D. 一覧と保存、他のタブ

コメントを足しても課題の更新日時は変わらず、A は一覧の先頭に来ない。位置を数えて開き、`l1-detail` で A であることを確かめる。

```sh
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && HOME=$T/home $BLT"
see start "課題 $P  ページ 1/" "?ヘルプ"
# bl の一覧は「完了以外」で、並びは bl-cli と同じ（更新日時の降順）
n=$("$BL" issue list -p "$P" --status all --limit 100 --json | jq --arg k "$A" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)')
i=0; while [ "$i" -lt "$n" ]; do hc keys "$TT" down; i=$((i+1)); done
hc keys "$TT" enter; see l1-detail "詳細 $A" "作成者 " "$IMG"      # コメントのパネルに、付けたコメントが出る
hc keys "$TT" l '['
see l2-tab "リンク - 親子" "関連 - 添付" "$IMG" "$TXT" " ↑↓選択 []タブ a本文に追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"; same_rows l2-tab attached
hc keys "$TT" enter; sleep 2; see l3-enter "$TXT" "x削除"; same_file "$EV/l2-tab.screen" "$EV/l3-enter.screen" l3-same
pick d1-pick "$TXT"; hc keys "$TT" d; see d2-saved "│> $TXT" "保存しました: "
same_file "$F/$TXT" "$T/home/Downloads/$TXT" d2-content
# 他のタブ（読取りだけ）
hc keys "$TT" '['; see t1-related "Enter開く a関連追加 d関連解除"
hc keys "$TT" '['; see t2-family "● $A" "Enter開く a子課題追加"
hc keys "$TT" enter; sleep 1; see t3-self "● $A" "Enter開く a子課題追加"
hc keys "$TT" '['; see t4-links "[]タブ Enter開く"; lacks t4-links "x削除"
hc keys "$TT" '['; see t5-wrap "$IMG" "$TXT" "x削除"
# コメントのフォーカスでも同じ
hc keys "$TT" esc tab l; see l4-comments "$IMG" "$TXT" "x削除"; same_rows l4-comments attached
hc keys "$TT" ']'; see t6-image "│> 画像: $IMG" "Enter開く dダウンロード y記述をコピー"
hc keys "$TT" d; see t7-saved "│> 画像: $IMG" "保存しました: "
same_file "$F/$IMG" "$T/home/Downloads/$IMG" t7-content
hc keys "$TT" '['; see l5-back "x削除"
```

### X. 削除（コメントのフォーカスで画像以外、詳細のフォーカスで画像）

`y` の前の `see` が NG なら、`hc` が何も送らなくなるので削除は送られない。確認の枠では、名前が左の罫線の直後に出る（一覧の行は `> ` か空白 2 つが入る）。

```sh
pick x1-pick "$TXT"; hc keys "$TT" x
see x2-confirm "添付ファイルの削除 $A" "次の添付ファイルを削除します:" "│$TXT" "y で送信、n で戻る" " y 送信  n/Esc 取消  Ctrl+C 終了"
hc keys "$TT" n; see x3-canceled "│> $TXT" "x削除"
list x3-list; same_file "$EV/attached.stdout" "$EV/x3-list.stdout" x3-unchanged
hc keys "$TT" x; see x4-confirm "添付ファイルの削除 $A" "│$TXT" "y で送信"
hc keys "$TT" y; gone x5-deleted "$TXT"
list x5-list; check x5-list '[$old.items[]|select(.name!=$t)]==.items' --argjson old "$(cat "$EV/attached.stdout")" --arg t "$TXT"
same_rows x5-deleted x5-list
hc keys "$TT" esc; see x6-history "$TXT" "Tab切替"        # コメントも取り直し、削除の変更履歴が最新に出る
hc keys "$TT" tab l; pick x7-pick "$IMG"
hc keys "$TT" x; see x8-confirm "添付ファイルの削除 $A" "│$IMG" "y で送信"
hc keys "$TT" y; gone x9-deleted "$IMG"
list after; same_file "$EV/before.stdout" "$EV/after.stdout" x9-restored
$R "$EV" comment-after "$BL" issue comment view "$A" "$CID" --json
check comment-after '.content==$old.content' --argjson old "$(cat "$EV/add.stdout")"      # 画像の記述は残る
$R "$EV" latest "$BL" issue comment list "$A" --limit 2 --json
check latest '[.items[].changeLog[].field]==["attachment","attachment"]'                   # 削除は 1 個につき 1 回
```

### Q. 終了

```sh
hc keys "$TT" esc q; hc send "$TT" "echo \"bl exit=\$?\""; see q1-quit "bl exit=0"
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 39 行で全部 `ok`。`l2-tab`・`x2-confirm`・`x9-deleted` の画面は、列が揃い、枠と案内が崩れていないことも見る。

### V. ユーザーの確認

自分の端末で `bl` を起動し、`[bl-verify] attach` の課題で `l` の添付のタブを開く。行が読みやすいこと、`x` の確認で消すファイルが分かること、`n` で戻ることを見る。消すのは、自分で付けた検証用の添付だけ。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。途中で止まって添付が残ったら、`data.txt` の名前の添付だけを `bl` の添付のタブの `x` で消し、`before` と同じになったことを record に書く。

### 証拠

`*.screen`、`*.expect`、`checks.txt`、`data.txt`、`before.*`、`attached.*`、`x3-list.*`、`x5-list.*`、`after.*`、`add.*`、`comment-after.*`、`latest.*`、`project-list.*`、`issue-list.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 A のキー、書込みの数（コメント、添付、削除）、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- `see` が NG になると、その後の `hc` は何も送らない。残りは実行せずに後始末をして、原因を直してから新しい run で最初から行う（書込みの上限に数える）。`pick` は一覧の順（API と同じ）で行を数える。
- 結果不明・実施済み、未実施、別の要求の応答、送信中のキー、`取得中` と `取得できませんでした` は、実物で起こせないので自動テストが保証する: `src/tui/state.rs` の `attachment_delete_*` と `attachments_tab_*`、`src/tui/view.rs` の `attachments_tab_*` と `attachment_delete_popup_walks_through_confirm_sending_and_result`（長い名前、制御文字も）。

## Work Item #101: `l` の添付のタブの `a`（課題の本文か新しいコメントに付ける）

- 担当: U・K・N・Q は Agent（Worker か Root が実行し、Root が照合する）。V（行き先の案内と流れ）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。結果の照合は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #100 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、有料プランのスペース、書式が Markdown のプロジェクト、件名が `[bl-verify] attach` で始まる、完了でない、添付が 10 個以下の課題が 1 件）。なければ BLOCKED（この節では作らない）。
- 書込み: 1回の run で、課題の更新 1 回とコメントの追加 1 回、添付 2 個。対象は課題 A だけ。課題は作らず、削除もしない（添付とコメントは残る）。**`y` を送った後に失敗したら、再実行せずにその時点の結果を record に書いて止まる。**
- 動作（設計書「添付ファイル」の追加の表）: 添付のタブの `a` は、`l` を押したときのフォーカスが詳細なら課題の更新、コメントならコメントの追加のフォームを、添付の欄を選んだ状態で開く。案内に行き先（`a本文に追加` / `aコメントで追加`）が出る。フォームを閉じると添付のタブに戻り、送った後は新しい添付が一覧に出る。添付が 0 件でも使える。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #97 の節の「準備」の関数 `png` と `check` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks`・`latest` の定義、Work Item #100 の節の「準備」の `P` と `A` の取得（`project-list` と `issue-list`）と関数 `list`・`same_rows` の定義を行う。続けて:

```sh
STAMP=$(date +%Y%m%d-%H%M%S); I1=wi101-$STAMP-body.png; I2=wi101-$STAMP-comment.png
F=$T/files; mkdir -p "$F" "$T/work/.backlog"
png "$F/$I1" 00ff00; png "$F/$I2" 0000ff
jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
# 添付が 0 件の課題（読取りだけ）。完了でないものから探す。なければ N は未確認
Z=$(jq -r '[.items[] | select(.status.id!=4 and (.attachments|length)==0)][0].issueKey // empty' "$EV/issue-list.stdout")
echo "P=$P A=$A Z=$Z I1=$I1 I2=$I2" > "$EV/data.txt"
view() { $R "$EV" "$1" "$BL" issue view "$A" --json; }
# open_row <課題キー>: 課題一覧の先頭を選んだ状態から、その課題の詳細を開く（bl の一覧は「完了以外」の更新日時の降順）
open_row() {
  n=$("$BL" issue list -p "$P" --status all --limit 100 --json | jq --arg k "$1" '[.items[] | select(.status.id != 4) | .issueKey] | index($k)')
  i=0; while [ "$i" -lt "$n" ]; do hc keys "$TT" down; i=$((i+1)); done
  hc keys "$TT" enter
}
view before; list before-list; latest before-latest
hc send "$TT" "stty size"; sleep 1; "$S" "$EV" stty "$TT"   # 元の大きさを record に書く
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"
see start "課題 $P  ページ 1/" "?ヘルプ"
```

### N. 添付が 0 件の課題（送らない）

`Z` が空なら実行せず、record に「未確認（添付が 0 件の課題がない）」と書く。A を開き直せるように、終わりに `bl` を起動し直す。

```sh
if [ -n "$Z" ]; then
  open_row "$Z"; see n1-detail "詳細 $Z" "Tab切替" "作成者 "
  hc keys "$TT" l '['; see n2-empty "ありません" " ↑↓選択 []タブ a本文に追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
  hc keys "$TT" a; see n3-form "課題の更新 $Z" "添付 (F): なし" "[x] " "a 追加"
  hc keys "$TT" esc; see n4-back "ありません" "a本文に追加"; lacks n4-back "課題の更新 $Z"
  hc keys "$TT" esc q; sleep 1; hc send "$TT" "clear; $BLT"
  see n5-restart "課題 $P  ページ 1/" "?ヘルプ"
fi
```

### U. 詳細のフォーカスから（課題の本文に付ける）

```sh
open_row "$A"; see u1-detail "詳細 $A" "Tab切替" "作成者 "
hc keys "$TT" l '['; see u2-tab " ↑↓選択 []タブ a本文に追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"; same_rows u2-tab before-list
hc keys "$TT" a; see u3-form "課題の更新 $A" "添付 (F): なし" "[x] " "a 追加"       # 案内の「a 追加」は添付の欄を選んでいるときだけ出る
hc keys "$TT" esc; see u4-canceled "a本文に追加"; same_rows u4-canceled before-list
hc keys "$TT" a; see u5-form "課題の更新 $A" "添付 (F): なし" "[x] " "a 追加"
hc keys "$TT" a; hc send "$TT" "$F/$I1"; see u6-added "添付 (F): 1件" "> ${I1}（"
hc keys "$TT" enter; see u7-confirm "課題の更新の確認 $A" "本文の末尾に足す行:" "![image][$I1]" "添付: ${I1}（" "y で送信"
hc keys "$TT" y; see u8-result "更新しました: $A"
hc keys "$TT" esc; see u9-back "│  $I1 " "a本文に追加"
view u-view; list u-list; same_rows u9-back u-list
check u-view '.description==$old.description+"\n\n![image]["+$i+"]" and ([.,$old]|map(del(.description,.attachments,.updated,.updatedUser))|.[0]==.[1]) and ([.attachments[].name]-[$old.attachments[].name])==[$i]' \
  --argjson old "$(cat "$EV/before.stdout")" --arg i "$I1"
sleep 5
```

### K. コメントのフォーカスから（新しいコメントに付ける）

```sh
hc keys "$TT" esc tab l; see k1-tab " ↑↓選択 []タブ aコメントで追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"; same_rows k1-tab u-list
hc keys "$TT" a; see k2-form "コメントの追加 $A" "添付 (F): なし" "[x] " "a 追加"
hc keys "$TT" a; hc send "$TT" "$F/$I2"; see k3-added "添付 (F): 1件" "> ${I2}（"
hc keys "$TT" enter; see k4-confirm "コメントの追加の確認 $A" "![image][$I2]" "添付: ${I2}（" "y で送信"
hc keys "$TT" y; see k5-result "コメントを追加しました: $A"
hc keys "$TT" esc; see k6-back "│  $I2 " "aコメントで追加"
view k-view; list k-list; same_rows k6-back k-list
latest k-latest; check k-latest '.items[0].content=="![image]["+$i+"]" and .items[0].id!=$o.items[0].id' --arg i "$I2" --argjson o "$(cat "$EV/before-latest.stdout")"
check k-view '.description==$old.description and ([.attachments[].name]-[$old.attachments[].name])==[$i]' --argjson old "$(cat "$EV/u-view.stdout")" --arg i "$I2"
```

### Q. 終了

```sh
hc keys "$TT" esc q; hc send "$TT" "echo \"bl exit=\$?\""; see q1-quit "bl exit=0"
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 31 行（`Z` がなければ 25 行）で全部 `ok`。`u2-tab`・`u3-form`・`k1-tab`・`k2-form`・`k6-back` の画面は、列・枠・案内が崩れていないことも見る。

### V. ユーザーの確認

自分の端末で `bl` を起動し、`[bl-verify] attach` の課題で、詳細とコメントのそれぞれのフォーカスから `l` の添付のタブを開く。案内で `a` の行き先が分かること、`a` で開いたフォームを `Esc` で閉じると添付のタブに戻ることを見る（送らない）。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*.expect`、`checks.txt`、`data.txt`、`before*`、`*-view.*`、`*-list.*`、`k-latest.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 A のキー、端末の元の大きさ、書込みの数（更新、コメント、添付）、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- フォームの候補が届くまで（`候補を取得中…`）は `Esc` のほかのキーと貼付けが無視されるので、フォームの `see` は `[x] `（届いた印）も待つ。
- `see` が NG になると、その後の `hc` は何も送らない。`y` の前なら、原因を直してから新しい run で最初から行ってよい。`y` の後なら再実行しない（上の「書込み」）。
- リンクや関連の行をたどる取得中の断りは、実物では間に合わないので自動テストが保証する: `src/tui/state.rs` の `attachment_add_and_delete_are_refused_while_following_an_issue`。候補が届いた後も添付の欄を選んだままであることと戻り先は `attachment_add_opens_the_form_of_the_focus_and_returns_to_the_refreshed_tab`、案内は `src/tui/view.rs` の `attachments_tab_lists_aligned_sanitized_rows_with_its_own_keys`。

## Work Item #102: コメントの本文の中の画像

- 担当: O・C・W・Q は Agent（Worker か Root が実行し、Root が照合する）。V（端末が実際に画像を描くこと）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。データの選択は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #100 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、有料プランのスペース、書式が Markdown のプロジェクト）に加えて `perl`。件名が `[bl-verify] attach` で始まる、完了でない課題の中に、下の準備が選ぶデータがある。なければ BLOCKED（この節では作らない）。
- 書込み: なし（読取りだけ）。共通設定の `images` と `editor` は隔離設定だけを書き換える。
- 動作（設計書「本文の画像」、「添付ファイル」のコメントの画像の表示）: 表示中のコメントの本文の画像を、課題の本文と同じ規則（段落・見出し・リスト・引用・表の中。前後に空行を入れない。#111、#112）で、見出しと変更履歴の後の本文の位置に出す。この節のデータは行に画像だけがあるコメントで、文の途中の画像は Work Item #111、表の中の画像は #112 の節で見る。コメントを移ると切り替わる。課題の本文と同じ画像は両方に出る。変更履歴の `attachment` は「添付ファイル」と出す。
- 観測: Work Item #69 の節と同じ（`scripts/image-rows.sh`。画像の中身と、端末が実際に描いたかは見えない）。`id` は kitty の画像の id の上位の 8 ビットだけなので、別の画像でも 256 回に 1 回は同じになる。そのときは起動し直してやり直す。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #69 の節の「準備」の `IR`・`CFG`・`setcfg` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義、Work Item #101 の節の「準備」の関数 `open_row` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
"$BL" issue list -p "$P" --status all --limit 100 --json > "$T/list.json"
# 課題ごとに、コメントを古い順に並べて、本文の一番外の行に画像だけがある対象の添付（imgs）と、画像の前の行数（top。見出し、変更履歴、空行を含む）を付ける
for k in $(jq -r '.items[] | select((.summary|startswith("[bl-verify] attach")) and .status.id!=4) | .issueKey' "$T/list.json"); do
  "$BL" issue comment list "$k" --limit 100 --json | jq -c --arg k "$k" --slurpfile l "$T/list.json" '
    def imgs($a): [(. // "") | split("\n")[] | capture("^!\\[[^\\]]*\\](\\[(?<r>[^\\]]+)\\]|\\((?<u>[^)\\s]+)\\))\\s*$") | (.r // .u)
      | select(. as $n | any($a[]; .name==$n and .size<=10485760 and (.name|test("\\.(png|jpe?g|gif)$"; "i"))))];
    ($l[0].items[] | select(.issueKey==$k)) as $i
    | {key: $k, body: ($i.description | imgs($i.attachments)),
       comments: (.items | sort_by(.id) | map({imgs: (.content | imgs($i.attachments)),
         text: ((.content // "") | test("!\\[") | not),
         top: (2 + (.changeLog | length) + ((.content // "") | split("\n") | map(startswith("![")) | index(true) // 0)),
         attach: any(.changeLog[]?; .field=="attachment")}))}'
done > "$T/comments.jsonl"
# A: 課題の本文の画像と同じ画像のコメント X、本文にない画像のコメント Y、画像のないコメント N（どれも古い方からの位置）
DATA=$(jq -c 'select(.comments|length<=20) | .body as $b | .comments as $c
  | first(range($c|length) | select($c[.].imgs|length==1 and .[0]==$b[0])) as $x
  | first(range(1; $c|length) | select($c[.].attach and $c[.].top<=5 and ($c[.].imgs|length==1 and (.[0] as $n | $b|index($n)|not)))) as $y
  | first(range($c|length) | select($c[.].text)) as $n
  | {key, total: ($c|length), x: ($x+1), y: ($y+1), n: ($n+1), ximg: $c[$x].imgs[0], yimg: $c[$y].imgs[0]}' "$T/comments.jsonl" | head -1)
# B: 最新のコメントに画像がある課題
B=$(jq -r 'select(.comments[-1] | .top<=5 and (.imgs|length==1)) | .key' "$T/comments.jsonl" | head -1)
[ -n "$DATA" ] && [ -n "$B" ] || echo BLOCKED
get() { printf '%s' "$DATA" | jq -r ".$1"; }
A=$(get key); N=$(get total); X=$(get x); Y=$(get y); NO=$(get n); XIMG=$(get ximg); YIMG=$(get yimg)
echo "A=$DATA B=$B" > "$EV/data.txt"
# img <画面> body|comment: 画像の行（image-rows.sh）のうち、コメントの枠より上（課題の本文）か下（コメント）の行
img() {
  c=$(grep -nE ' コメント [0-9]+/[0-9]+' "$EV/$1.screen" | tail -1 | cut -d: -f1)
  "$IR" "$EV/$1.screen" | awk -v c="$c" -v w="$2" '(w=="body") == ($1+0 < c)'
}
ids() { img "$1" "$2" | sed 's/.*id=//' | sort -u; }
first_row() { img "$1" comment | head -1 | cut -d' ' -f1; }
# wait_img <画面> body|comment: 画像の行が出るまで（最大 15 秒）待って画面を保存する
wait_img() { for i in $(seq 30); do sleep 0.5; "$S" "$EV" "$1" "$TT" > /dev/null; [ -n "$(img "$1" "$2")" ] && return; done; return 1; }
ok() { local n=$1; shift; if "$@"; then mark ok "$n"; else mark NG "$n"; fi; }
# go_comment <位置>: コメントのフォーカスで、`P` で最古へ移ってから n で古い方から <位置> 件目へ移る
go_comment() { hc keys "$TT" shift+p; i=1; while [ "$i" -lt "$1" ]; do hc keys "$TT" n; i=$((i+1)); done; }
start() { setcfg ".images=\"$1\" | .editor=[\"true\"]"; hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"; see "$2" "課題 $P  ページ 1/" "?ヘルプ"; }
quit() { hc keys "$TT" q; sleep 1; hc send "$TT" "echo \"bl exit=\$?\"; echo SHELL_OK; stty -a | grep -oE -- '-?(icanon|echo|isig) ' | tr -d '\n'; echo"; see "$1" "bl exit=0" "SHELL_OK" "icanon isig echo"; }
```

### O. `off`（文字のまま）

```sh
start off o0-start; open_row "$A"; see o1-detail "詳細 $A" "作成者 " " コメント $N/$N"
hc keys "$TT" tab; go_comment "$Y"; see o2-other " コメント $Y/$N" "添付ファイル  未設定 → " "![image][$YIMG]"
sleep 3; "$S" "$EV" o3-later "$TT" > /dev/null
ok o3-text-only test -z "$("$IR" "$EV/o3-later.screen")"
quit o4-quit; sleep 5
```

### C. `kitty`（位置、切替、スクロール、ポップアップ、editor）

```sh
start kitty c0-start; open_row "$A"; see c1-detail "詳細 $A" "作成者 " " コメント $N/$N"
hc keys "$TT" tab; go_comment "$Y"; see c2-other " コメント $Y/$N" "添付ファイル  未設定 → "
ok c2-image wait_img c2-other comment; lacks c2-other "![image][$YIMG]"
# 見出し・変更履歴・本文の後の、文字の行と同じ行から始まり、枠の下端（23 行目）で切れる
ok c2-position test "$(first_row c2-other)" = "$(grep -nF "![image][$YIMG]" "$EV/o2-other.screen" | cut -d: -f1)"
hc keys "$TT" pagedown pagedown; sleep 1; "$S" "$EV" c3-end "$TT" > /dev/null
# スクロールの端: 画像の先頭（U+0305）から最後の行までが続けて出て、枠の最下行で終わる
ok c3-whole test "$(img c3-end comment | head -1 | grep -c 'row=U+0305')" = 1
ok c3-bottom test "$(img c3-end comment | tail -1 | cut -d' ' -f1)" = 23
ok c3-taller test "$(img c3-end comment | wc -l)" -gt "$(img c2-other comment | wc -l)"
hc keys "$TT" pageup pageup; sleep 1; "$S" "$EV" c4-top "$TT" > /dev/null; ok c4-same cmp "$EV/c2-other.screen" "$EV/c4-top.screen"
# 課題の本文と同じ画像のコメント: 両方に同じ id で出て、Y の画像とは id が違う
go_comment "$X"; see c5-same " コメント $X/$N"; ok c5-image wait_img c5-same comment; ok c5-body wait_img c5-same body
ok c5-both test "$(ids c5-same comment)" = "$(ids c5-same body)"
ok c5-switched test "$(ids c5-same comment)" != "$(ids c2-other comment)"
hc keys "$TT" l; see c6-popup "[]タブ" "Esc閉じる"
hc keys "$TT" esc; sleep 1; "$S" "$EV" c7-closed "$TT" > /dev/null; ok c7-same cmp "$EV/c5-same.screen" "$EV/c7-closed.screen"
hc keys "$TT" s; see c8-editor "設定ファイルの変更は次回の起動から反映します"
ok c8-image wait_img c8-editor comment; ok c8-body wait_img c8-editor body
ok c8-rows test "$(img c8-editor comment | cut -d' ' -f1-4)" = "$(img c5-same comment | cut -d' ' -f1-4)"
ok c8-resent test "$(ids c8-editor comment)" != "$(ids c5-same comment)"
# 画像のないコメントでは消え、課題の本文の画像は残る。p と n で 1 件ずつ動かしても同じ
go_comment "$NO"; see c9-none " コメント $NO/$N"; ok c9-gone test -z "$(img c9-none comment)"; ok c9-body test -n "$(img c9-none body)"
go_comment "$Y"; see c10-back " コメント $Y/$N"; ok c10-image wait_img c10-back comment
hc keys "$TT" p; sleep 1; see c11-older " コメント $((Y-1))/$N"; ok c11-switched test "$(ids c11-older comment)" != "$(ids c10-back comment)"
hc keys "$TT" n; sleep 1; see c12-newer " コメント $Y/$N"; ok c12-same cmp "$EV/c10-back.screen" "$EV/c12-newer.screen"
quit c13-quit; sleep 5
```

### W・Q. 開いたときの最新のコメントの画像と終了

コメントを移らなくても、窓が届いたときに取得する。`Tab` は取得のきっかけではない。

```sh
start kitty w0-start; open_row "$B"; see w1-detail "詳細 $B" "作成者 " " コメント "
hc keys "$TT" tab; ok w2-image wait_img w2-newest comment
quit q1-quit
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 41 行で全部 `ok`。`c2-other`・`c3-end`・`c5-same`・`c6-popup` の画面は、枠・見出し・案内が崩れていないことも見る。

### V. ユーザーの確認

画像を出せる端末（herdr の中では `images` を `kitty`）で、A の課題のコメントのパネルを開く。画像がコメントの本文の位置に出ること、`n`・`p` で切り替わって残像がないこと、課題の本文と同じ画像が両方に出ること、スクロールと `l` の開閉で崩れないことを見る。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5（`$T` を消すので、隔離設定の書き換えと `list.json`・`comments.jsonl` も消える）。

### 証拠

`*.screen`、`checks.txt`、`data.txt`、`project-list.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、選んだ課題とコメントの位置、`c2`・`c3`・`c5` の画像の行（`"$IR"` の出力）、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- 小さい画像のセル数と行数は、端末が起動時に答えるセルの大きさによって run ごとに変わりうる。`checks.txt` の条件は特定の大きさを期待しないが、`c3-whole` は画像の全部がコメントの枠（6 行）に入ることを前提とする。入らなければ `c3-whole` だけを画面で見て判断し、record に書く。
- `see` が NG になると、その後の `hc` は何も送らない。読取りだけなので、原因を直してから新しい run で最初から行ってよい。
- 画面では観測できない保証は自動テストが担う: 取得の対象ときっかけ、詳細とコメントの届く順、失敗した課題の本文の画像を取り直さないこと（`src/tui/state.rs` の `comment_images_*`）、保持の上限（`body_images_over_the_limit_drop_only_those_the_shown_body_does_not_use`）、変更履歴の折り返しを含む位置とスクロールの上限（`src/tui/view.rs` の `comment_image_is_drawn_after_the_heading_and_changes_and_scrolls_with_the_body`）、ポップアップの間の未描画の画像（`body_and_comment_keep_an_undrawn_image_as_text_while_a_popup_is_open`）。

## Work Item #110: 名前が分解形（NFD）の画像

- 担当: O・C・L・Q は Agent（Worker か Root が実行し、Root が照合する）。V（端末が実際に画像を描くこと）はユーザー。Agent の確認で代替しない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。データの作成と照合は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #102 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`perl`、有料プランの検証用スペース、書式が Markdown のプロジェクト）。検証用のスペースであることは、件名が `[bl-verify] attach` で始まる課題があることで確かめる。なければ BLOCKED（書き込まない）。
- 書込み: 件名が `[bl-verify] inline-image` で始まる課題がないときだけ、課題の作成 1 件（添付 4 個）とコメントの追加 1 回。あれば使い回し、書込みは 0。ほかの課題には書き込まない。課題は残り、後の Work Item と共用する。**書込みが失敗か結果不明なら、再送せずに止まり、一覧で確かめる。**
- 動作（設計書「本文の画像」>「Web 画面に合わせる変更」の「名前」）: 本文の画像の名前と添付の名前を NFC に揃えて比べる。課題の本文とコメントに画像として出し、`l` のリンクのタブに `画像: <添付の名前>` で出す。保存する名前は添付の名前のまま。
- 観測: Work Item #69・#102 の節と同じ（`scripts/image-rows.sh`）。保存先は隔離した `HOME`（`$T/home`）の `Downloads`。ブラウザは `open` の shim で引数だけを見る。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #7 の節の「準備」の `SHIM`、Work Item #67 の節の「準備」の関数 `rows`、Work Item #69 の節の「準備」の `IR`・`CFG`・`setcfg`、Work Item #97 の節の「準備」の関数 `check`、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks`、Work Item #101 の節の「準備」の関数 `open_row`、Work Item #102 の節の「準備」の関数 `img`・`ids`・`first_row`・`wait_img`・`ok`・`go_comment`・`start`・`quit` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
mkdir -p "$T/work/.backlog" "$T/home/Downloads" "$T/files"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
F=$T/files
# がぎぐ.png の合成形（添付の名前）と分解形（本文の記述）。見た目が同じなので文字の番号で書く
NFC=$(perl -CO -e 'print "\x{304c}\x{304e}\x{3050}.png"')
NFD=$(perl -CO -e 'print "\x{304b}\x{3099}\x{304d}\x{3099}\x{304f}\x{3099}.png"')
# png <出力先> <RRGGBB> <幅> <高さ>: 1 色の PNG（同じ引数なら同じ内容。保存したファイルとの比較に使う）
png() {
  perl -MCompress::Zlib -e '
    my ($c, $w, $h) = (pack("H6", $ARGV[0]), @ARGV[1, 2]);
    sub chunk { my ($t, $d) = @_; pack("N", length $d) . $t . $d . pack("N", crc32($t . $d)) }
    binmode STDOUT;
    print "\x89PNG\r\n\x1a\n", chunk("IHDR", pack("NNCCCCC", $w, $h, 8, 2, 0, 0, 0)),
      chunk("IDAT", compress(("\0" . $c x $w) x $h)), chunk("IEND", "");' "$2" "$3" "$4" > "$1"
}
png "$F/$NFC" ff8800 64 64; png "$F/small-a.png" 00aa00 64 64; png "$F/small-b.png" 0066ff 64 64; png "$F/large.png" aa00aa 3000 600
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
[ "$(jq '[.items[] | select(.summary|startswith("[bl-verify] attach"))] | length' "$EV/issue-list.stdout")" -gt 0 ] || echo BLOCKED   # 検証用のスペースではない
A=$(jq -r '[.items[] | select(.summary|startswith("[bl-verify] inline-image"))] | min_by(.id).issueKey // empty' "$EV/issue-list.stdout")
[ -n "$A" ] || [ "$(jq .total "$EV/issue-list.stdout")" -le 100 ] || echo BLOCKED   # 101 件目より後ろにあるかもしれない。--offset で探し、あれば A に入れる（ないと決めて作らない）
echo "P=$P A=$A" > "$EV/data.txt"
```

課題の用意（`A` が空のときだけ書き込む）:

```sh
if [ -z "$A" ]; then
  $R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json; $R "$EV" priority-json "$BL" priority list --json
  printf '先頭の文\n\n![image][%s]\n\n後の文\n' "$NFD" > "$T/body.md"; cp "$T/body.md" "$EV/body.md"
  $R "$EV" create "$BL" issue create -p "$P" --title "[bl-verify] inline-image $(date +%Y%m%d-%H%M%S)" --issue-type-id "$(jq -r '.items[0].id' "$EV/issue-type-json.stdout")" \
    --priority-id "$(jq -r '.items[0].id' "$EV/priority-json.stdout")" --body-file "$T/body.md" \
    --attach "$F/$NFC" --attach "$F/small-a.png" --attach "$F/small-b.png" --attach "$F/large.png" --json
  A=$(jq -r '.issueKey // empty' "$EV/create.stdout"); echo "P=$P A=${A}（この run で作成）" > "$EV/data.txt"
  [ -n "$A" ] && $R "$EV" comment-add "$BL" issue comment add "$A" --body "$(printf 'コメントの文\n\n![image][%s]' "$NFD")" --json
fi
[ -n "$A" ] || echo BLOCKED   # 作成に失敗か結果不明。再送せずに、課題の一覧で確かめる
$R "$EV" view "$BL" issue view "$A" --json
$R "$EV" comments "$BL" issue comment list "$A" --limit 100 --json
# 本文とコメントに分解形の記述があり、添付の名前は合成形（jq の == は文字の番号で比べる）。NG なら検証にならないので止まる。
# 本文の後ろに合成形の記述があってもよい（人が Web 画面で足した行。消さない）
check view '([.description | split("\n")[] | select(.=="![image]["+$d+"]")] | length)>=1 and ([.attachments[].name] | index($c)!=null and index($d)==null)' --arg c "$NFC" --arg d "$NFD"
check comments '[.items[] | (.content // "") | select(contains("![image]["+$d+"]") and (contains($c)|not))] | length>=1' --arg c "$NFC" --arg d "$NFD"
ID=$(jq -r --arg c "$NFC" '.attachments[] | select(.name==$c) | .id' "$EV/view.stdout")
# 分解形の記述のコメントの、古い方からの位置と、コメントの総数
Y=$(jq -r --arg d "$NFD" '[.items | sort_by(.id)[] | (.content // "") | contains("![image]["+$d+"]")] | index(true)+1' "$EV/comments.stdout"); N=$(jq '.items|length' "$EV/comments.stdout")
hc send "$TT" "export HOME=$T/home PATH=$SHIM:\$PATH"
```

### O. `off`（文字のまま）

```sh
start off o0-start; open_row "$A"; see o1-detail "詳細 $A" "作成者 " "![image][$NFD]"
hc keys "$TT" tab; go_comment "$Y"; see o2-comment " コメント $Y/$N" "![image][$NFD]"
sleep 3; "$S" "$EV" o3-later "$TT" > /dev/null
ok o3-text-only test -z "$("$IR" "$EV/o3-later.screen")"
quit o4-quit; sleep 5
```

### C. `kitty`（本文とコメントの画像）

```sh
start kitty c0-start; open_row "$A"; see c1-detail "詳細 $A" "作成者 "
ok c1-image wait_img c1-detail body
hc keys "$TT" tab; go_comment "$Y"; see c2-comment " コメント $Y/$N"
ok c2-image wait_img c2-comment comment; ok c2-body wait_img c2-comment body; lacks c2-comment "![image][$NFD]"
# 文字の行と同じ行から始まり、本文の最初の画像とコメントの画像は同じ添付（同じ id）
ok c2-body-row test "$(img c2-comment body | head -1 | cut -d' ' -f1)" = "$(grep -nF "![image][$NFD]" "$EV/o3-later.screen" | head -1 | cut -d: -f1)"
ok c2-comment-row test "$(first_row c2-comment)" = "$(grep -nF "![image][$NFD]" "$EV/o3-later.screen" | tail -1 | cut -d: -f1)"
ok c2-same-id test "$(img c2-comment body | head -1 | sed 's/.*id=//')" = "$(ids c2-comment comment)"
```

### L. リンクの一覧（コメント、詳細）、`Enter`、`d`

```sh
hc keys "$TT" l; see l1-comment "画像: $NFC" "dダウンロード"
ok l1-row test "$(rows "$EV/l1-comment.screen" | grep -cxF "画像: $NFC")" = 1
hc keys "$TT" esc tab l; see l2-detail "画像: $NFC" "Enter開く"
i=$(rows "$EV/l2-detail.screen" | grep -nxF "画像: $NFC" | cut -d: -f1); while [ "${i:-1}" -gt 1 ]; do hc keys "$TT" down; i=$((i-1)); done
see l3-selected "> 画像: $NFC" "dダウンロード"
hc keys "$TT" d; see l4-saved "> 画像: $NFC" "保存しました: "
ok l4-content cmp "$F/$NFC" "$T/home/Downloads/$NFC"
ok l4-name test "$(ls "$T/home/Downloads")" = "$NFC"      # APFS は名前の形を区別せずに開くので、一覧の文字で比べる
hc keys "$TT" enter; sleep 1; "$S" "$EV" l5-opened "$TT" > /dev/null
U=$(jq -r .profiles.default.spaceUrl "$CFG")      # 表示しない
ok l5-args test "$(sed -n 1p "$SHIM/argv.txt")" = 1
ok l5-url test "$(sed -n 2p "$SHIM/argv.txt")" = "${U%/}/ViewAttachmentImage.action?attachmentId=$ID"
```

### Q. 終了

```sh
see q0-closed "詳細 $A" "Tab切替"; quit q1-quit
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 28 行で全部 `ok`。`c2-comment`・`l1-comment`・`l4-saved` の画面は、枠と案内が崩れていないことも見る。

### V. ユーザーの確認

画像を出せる端末（herdr の中では `images` を `kitty`）で、`[bl-verify] inline-image` の課題を Web 画面と並べて開く。課題の本文とコメントに `がぎぐ.png`（オレンジの四角）が画像で出ることを見る。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`checks.txt`、`data.txt`、`issue-list.*`、`view.*`、`comments.*`、`project-list.*`、作成したときは `create.*`・`comment-add.*`・`body.md`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 A のキー、書込みの数（作成、コメント、添付）、`c2` の画像の行（`"$IR"` の出力）、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- `see` が NG になると、その後の `hc` は何も送らない。準備の後は読取りだけなので、原因を直してから新しい run で最初から行ってよい。
- この課題は、Work Item #69 の節が選ぶ課題から外してある（本文の最初の画像が小さく、スクロールの期待に合わないため）。Work Item #67・#68 の節はこの課題を選びうる。
- 後の Work Item で本文を更新するときも、本文の最初の画像は、分解形の記述だけの行のままにする（この節の `view` と `c2-body-row` の前提）。
- 実物で作れない保証は自動テストが担う: `![..](名前)` の形と、完全に一致する添付の優先（`src/tui/markdown.rs` の `body_links_matches_decomposed_names_and_prefers_an_exact_match`）、大文字と小文字の区別（`body_links_keeps_other_references_unresolved_and_matches_names_case_sensitively`）、取得の対象（`src/tui/state.rs` の `body_and_comment_images_with_decomposed_names_are_requested`）。

## Work Item #111: 文の途中の画像（段落、見出し、飾りの中）

- 担当: O・C・R・K・Q は Agent（Worker か Root が実行し、Root が照合する）。V（端末が実際に画像を描くことと、Web 画面との見比べ）はユーザー。Agent の確認で代替しない。
- 入口、前提、観測は Work Item #110 の節と同じ。加えて、件名が `[bl-verify] inline-image` で始まる課題（#110 の節が作る。添付は `がぎぐ.png`・`small-a.png`・`small-b.png`・`large.png`）がある。なければ BLOCKED（この節では作らない）。
- 書込み: その課題の本文に `wi111-9` がないときだけ、本文の更新 1 回（今の本文の末尾に足した全文を送る）。`wi111 コメントの前` のコメントがないときだけ、コメントの追加 1 回。どちらもあれば 0。ほかの課題には書き込まない。**書込みが失敗か結果不明なら、再送せずに止まり、課題を取り直して確かめる。**
- 動作（設計書「本文の画像」>「Web 画面に合わせる変更」）: 段落と見出し（飾りの中を含む。リスト・引用・表の中は Work Item #112 の節）の画像を行の中に出し、文字は画像の下端の行に出す。入らない画像は次の行に送り、入るだけ横に並べる。画像の前後に空行を入れない。リンクの中の画像は文字のまま。

### 準備

Work Item #110 の節の「準備」（課題の用意の `view`・`comments` の確認まで。`A`・`EV`・pane・関数を作る）を行う。`A` が空なら BLOCKED。続けて:

```sh
# 書込み（ないときだけ）。本文は今の全文の末尾に足す
if ! jq -e '.description | contains("wi111-9")' "$EV/view.stdout" > /dev/null; then
  jq -j .description "$EV/view.stdout" > "$T/body111.md"
  cat >> "$T/body111.md" <<'MD'


### wi111-6 見出し ![image][small-a.png] 後

wi111-1 前 ![image][small-a.png] 後

wi111-2 ![image][small-a.png]![image][small-b.png] と ![image][small-a.png] 後

wi111-3 ああああああああああああああああああああああああああああああああああああああああああああ![image][small-a.png]![image][small-b.png] 後

wi111-4 前 ![image][large.png] 後

wi111-5 前の行
![image][small-b.png]
後の行

wi111-7 **「太字」**![image][small-a.png] と **中 ![image][small-b.png] 字** 後

wi111-8 [文字 ![image][small-a.png] 後](https://example.com/wi111)

wi111-9 終わり
MD
  cp "$T/body111.md" "$EV/body111.md"; $R "$EV" update "$BL" issue update "$A" --body-file "$T/body111.md" --json
fi
if ! jq -e 'any(.items[]; (.content // "") | contains("wi111 コメントの前"))' "$EV/comments.stdout" > /dev/null; then
  $R "$EV" comment-add111 "$BL" issue comment add "$A" --body "$(printf 'wi111 コメントの前 ![image][small-b.png] 後\n次の行')" --json
fi
$R "$EV" view111 "$BL" issue view "$A" --json; $R "$EV" comments111 "$BL" issue comment list "$A" --limit 100 --json
check view111 '.description | contains("wi111-9 終わり")'; check comments111 'any(.items[]; (.content // "") | contains("wi111 コメントの前"))'
M=$(jq -r '[.items | sort_by(.id)[] | (.content // "") | contains("wi111 コメントの前")] | index(true)+1' "$EV/comments111.stdout"); N=$(jq '.items|length' "$EV/comments111.stdout")
# body_rows <接頭辞>: 詳細の本文を 1 行ずつ下へ送って全行をつなぐ（<接頭辞>-all.txt。左の罫線は残す）。先頭から始め、画面が変わらなくなるまで
body_rows() {
  area() { awk '/^└/{exit} f; /^│──/{f=1}' "$EV/$1.screen"; }
  i=1; "$S" "$EV" "$1-step1" "$TT" > /dev/null; area "$1-step1" > "$EV/$1-all.txt"
  while [ "$i" -lt 500 ]; do
    hc keys "$TT" down > /dev/null; sleep 0.4; i=$((i+1)); "$S" "$EV" "$1-step$i" "$TT" > /dev/null
    cmp -s "$EV/$1-step$((i-1)).screen" "$EV/$1-step$i.screen" && break
    area "$1-step$i" | tail -1 >> "$EV/$1-all.txt"
  done
}
# pane の tty と、固定する前の実際の桁数（R で使う）
hc send "$TT" "tty > $T/tty.txt; stty size > $T/size.txt"; sleep 1; COLS=$(cut -d' ' -f2 "$T/size.txt"); echo "pane cols=$COLS" | tee -a "$EV/data.txt"   # 120 未満なら、注意のとおり pane を作り直す
# plain <all.txt>: 罫線と行末の空白を除き、画像の左端のセルを I、続きのセルを x にする
plain() { perl -CSD -pe 's/\x{10EEEE}\p{Mn}+/I/g; s/\x{10EEEE}/x/g; s/^\x{2502}//; s/ *\x{2502}$//; s/ +$//' "$1"; }
# rows_of <桁数 行数（小さい画像）> <桁数 行数（大きい画像）>: 標準入力の行の {s} と {L} を画像にし、上の行（画像だけ）を足す
rows_of() {
  perl -CSD -e '
    my ($sw, $sh, $lw, $lh) = splice @ARGV; my %w = (s => $sw, L => $lw);
    while (my $row = <STDIN>) {
      chomp $row; my $h = $row =~ /\{L\}/ ? $lh : $row =~ /\{s\}/ ? $sh : 1;
      (my $above = $row) =~ s/(\{[sL]\})|(.)/$1 || ($2 =~ m{[\p{EA=W}\p{EA=F}]} ? "  " : " ")/ge;
      for my $r (($above) x ($h - 1), $row) { $r =~ s/\{([sL])\}/"I" . "x" x ($w{$1} - 1)/ge; $r =~ s/ +$//; print "$r\n" }
    }' "$@"
}
```

### O. `off`（文字のまま）

```sh
start off wo0-start; open_row "$A"; see wo1-detail "詳細 $A" "作成者 " "![image][$NFD]"
sleep 2; body_rows wo2; ok wo2-text-only test -z "$("$IR" "$EV/wo2-all.txt")"
for s in 'wi111-1 前 ![image][small-a.png] 後' 'wi111-6 見出し ![image][small-a.png] 後' 'wi111-8 文字 ![image][small-a.png] 後 (https://example.com/wi111)'; do
  ok wo2-text grep -qxF -- "$s" <<EOF
$(plain "$EV/wo2-all.txt")
EOF
done
quit wo3-quit; sleep 5
```

### C. `kitty`（課題の本文の行）

```sh
start kitty wc0-start; open_row "$A"; see wc1-detail "詳細 $A" "作成者 "; ok wc1-image wait_img wc1-detail body; sleep 3   # 全部の画像が届くまで
"$S" "$EV" wc1-top "$TT" > /dev/null; body_rows wc2; "$IR" "$EV/wc2-all.txt" > "$EV/wc2-images.txt"
SW=$(sed -n '1s/.*cells=\([0-9]*\).*/\1/p' "$EV/wc2-images.txt"); SH=$(awk 'NR>1 && /row=U\+0305/{exit} {n++} END{print n}' "$EV/wc2-images.txt")
LW=$(sed 's/.*cells=\([0-9]*\).*/\1/' "$EV/wc2-images.txt" | sort -n | tail -1)
LH=$(grep "cells=$LW " "$EV/wc2-images.txt" | awk 'NR>1 && /row=U\+0305/{exit} {n++} END{print n}')
echo "small=${SW}x$SH large=${LW}x$LH" | tee -a "$EV/data.txt"   # large の幅が 98 でなければ、下の期待は使えない（注意）
rows_of "$SW" "$SH" "$LW" "$LH" > "$EV/wc2-expected.txt" <<'ROWS'
wi111-6 見出し {s} 後

wi111-1 前 {s} 後

wi111-2 {s}{s} と {s} 後

wi111-3 ああああああああああああああああああああああああああああああああああああああああああああ
{s}{s} 後

wi111-4 前
{L}
 後

wi111-5 前の行
{s}
後の行

wi111-7 「太字」{s} と 中 {s} 字 後

wi111-8 文字 ![image][small-a.png] 後 (https://example.com/wi111)

wi111-9 終わり
ROWS
plain "$EV/wc2-all.txt" > "$EV/wc2-observed.txt"
# この節が足した部分（見出しから wi111-9 まで）の全行。前と後ろの行は、ほかの節や人が足すことがあるので比べない
ok wc2-rows diff "$EV/wc2-expected.txt" <(sed '/^wi111-9 /q' "$EV/wc2-observed.txt" | tail -n "$(wc -l < "$EV/wc2-expected.txt" | tr -d ' ')")
# 1 行の 3 つの画像: 桁と id（1 つ目と 3 つ目は同じ添付、2 つ目は別の添付）
r=$(grep -n 'wi111-2' "$EV/wc2-observed.txt" | cut -d: -f1); three=$(grep "^$r IMG" "$EV/wc2-images.txt"); echo "$three"
ok wc3-columns test "$(echo "$three" | sed 's/.*col=\([0-9]*\).*/\1/' | xargs)" = "10 $((10+SW)) $((10+SW*2+4))"
ok wc3-ids test "$(echo "$three" | sed 's/.*id=//' | awk '{v[NR]=$0} END{print (v[1]==v[3] && v[1]!=v[2])}')" = 1
# 先頭に戻すと同じ画面
hc keys "$TT" $(yes pageup | head -40); sleep 1; "$S" "$EV" wc4-top "$TT" > /dev/null; ok wc4-same cmp "$EV/wc1-top.screen" "$EV/wc4-top.screen"
```

`wc2` の途中の画面（`wc2-step*.screen`）は、画像が枠の上下の端で切れるときも、枠と画像の右の文字が残っていることを見る。

### R. `kitty`（端末の幅の変更）

C に続けて、詳細のフォーカスで本文の先頭から行う（#69 の節の V6 と同じ操作）。

```sh
# large_rows <画面> <桁数>: 本文の中の、その桁数の画像の行の数。guide <画面>: 最下行
large_rows() { img "$1" body | grep -c " cells=$2 "; }
guide() { sed -n 25p "$EV/$1.screen"; }
large_id() { img "$1" body | grep " cells=$2 " | sed 's/.*id=//' | sort -u; }
# frame <画面> <桁数>: 2〜24 行目が全部、右の罫線で終わり、その桁数ちょうどか
frame() { perl -CSD -Mutf8 -e 'my ($f, $cols) = @ARGV; open my $h, "<", $f or exit 1; my ($n, $bad) = (0, 0);
  while (<$h>) { next if $. < 2 || $. > 24; chomp; s/\p{Mn}//g; my $w = 0; $w += /[\p{EA=W}\p{EA=F}]/ ? 2 : 1 for split //; $n++; $bad++ if $w != $cols || !/[│┐┘]$/ }
  exit($n == 23 && !$bad ? 0 : 1)' "$EV/$1.screen" "$2"; }
# 幅いっぱいの画像が 4 行以上見えるまで本文を送る
"$S" "$EV" wr1-100 "$TT" > /dev/null; i=0
while [ "$(large_rows wr1-100 98)" -lt 4 ] && [ "$i" -lt 100 ]; do hc keys "$TT" down > /dev/null; sleep 0.4; "$S" "$EV" wr1-100 "$TT" > /dev/null; i=$((i+1)); done
ok wr1-large test "$(large_rows wr1-100 98)" -ge 4; ok wr1-frame frame wr1-100 100
stty -f "$(cat "$T/tty.txt")" cols 120; sleep 4; "$S" "$EV" wr2-120 "$TT" > /dev/null
ok wr2-cells test "$(large_rows wr2-120 118)" -ge 4 -a "$(large_rows wr2-120 98)" = 0
ok wr2-frame frame wr2-120 120; ok wr2-guide test "$(guide wr2-120)" = "$(guide wr1-100)"
ok wr2-id test "$(large_id wr2-120 118)" != "$(large_id wr1-100 98)"
stty -f "$(cat "$T/tty.txt")" cols 100; sleep 4; "$S" "$EV" wr3-100 "$TT" > /dev/null
ok wr3-same diff <(plain "$EV/wr1-100.screen") <(plain "$EV/wr3-100.screen")      # 画像の id 以外の画面全体（罫線と最下行を含む）
ok wr3-frame frame wr3-100 100; ok wr3-id test "$(large_id wr3-100 98)" != "$(large_id wr2-120 118)"
```

### K. `kitty`（コメント）

```sh
hc keys "$TT" tab; go_comment "$M"; see wk1-comment " コメント $M/$N" "wi111 コメントの前"; ok wk1-image wait_img wk1-comment comment
r=$(grep -n 'wi111 コメントの前' "$EV/wk1-comment.screen" | cut -d: -f1)
ok wk1-line test "$(sed -n "${r}p" "$EV/wk1-comment.screen" | plain /dev/stdin)" = "wi111 コメントの前 I$(printf "%$((SW-1))s" | tr ' ' x) 後"
ok wk1-rows test "$(img wk1-comment comment | cut -d' ' -f1 | xargs)" = "$(seq $((r-SH+1)) "$r" | xargs)"      # 画像の下端が文字の行
ok wk1-column test "$(img wk1-comment comment | grep -c ' col=21 ')" = "$SH"                                    # `│` と `wi111 コメントの前 `（19 桁）の後ろ
# 一番下までスクロールすると、画像のある行のすぐ下に次の行が出る。コメント（画像の行数 + 3 行）が枠（6 行、18〜23 行目）より長ければ枠の最下行で終わり、
# 収まれば（画像が 3 行以下）スクロールせず、最初の位置のまま
END=$((20+SH)); [ "$END" -gt 23 ] && END=23
hc keys "$TT" pagedown pagedown; see wk2-end "次の行"
ok wk2-bottom test "$(grep -n '^│次の行 ' "$EV/wk2-end.screen" | cut -d: -f1)" = "$END"
ok wk2-image test "$(img wk2-end comment | tail -1 | cut -d' ' -f1)" = "$((END-1))"
```

### Q. 終了

```sh
quit wq1-quit
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は、#110 の節の準備の `view`・`comments` の 2 行を含めて 36 行で全部 `ok`。

### V. ユーザーの確認

画像を出せる端末（herdr の中では `images` を `kitty`）で、`[bl-verify] inline-image` の課題を Web 画面と並べて開く。文の途中、見出し、太字の中と直後、1 行に複数、大きい画像の位置が Web 画面と 1 行・1 桁ほどの差で同じこと、画像だけの行の前後に空行がなくても読みやすいこと、スクロールとコメントの移動で残像や崩れがないことを見る。

### 後始末

Work Item #110 の節と同じ。

### 証拠

`*.screen`、`wo2-all.txt`、`wc2-all.txt`、`wc2-images.txt`、`wc2-expected.txt`、`wc2-observed.txt`、`checks.txt`、`data.txt`、`view*.*`、`comments*.*`、書き込んだときは `update.*`・`comment-add111.*`・`body111.md`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、書込みの数、画像の大きさ、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- R は、pane の実際の桁数（`data.txt` の `pane cols`）が 120 以上のときだけ成り立つ（`stty` は端末の実際の幅を変えないので、狭いと画面が折り返して壊れる）。足りなければ、自分の pane を閉じ、`pane.split` の `--direction` を `down` にして作り直す（高さは 25 行以上要る）。それでも足りなければ R を行わず、幅の変更は未確認と record に書く（`checks.txt` は 27 行）。
- R の `cells=118` は、`large.png`（3000 ピクセル）の元の幅が 118 桁以上（セルの幅が 25 ピクセル以下）のときの値。画像は拡大しないので、元の幅が 118 桁に満たない環境では `wr2-cells` などが NG になる。そのときは、120 桁での画像の幅が元の幅で止まることを画面で見て、118 桁への追従は未確認と record に書く。
- K は、小さい画像が 4 行以下のときだけ成り立つ（5 行以上だと、最初の画面で文字の行がコメントの枠の下に隠れる）。それより高い環境では、画面で見て record に書く。
- `wc2-expected.txt` は、`large.png`（3000×600）が本文の幅 98 桁いっぱいになり、小さい画像（64×64）が 3 桁以上のときの行。端末のセルの幅が 30 ピクセルを超えると大きい画像が文と同じ行に入る。そのときは期待の行を直して比べ、record に書く。
- 画面では観測できない保証は自動テストが担う: 並べ方（`src/tui/markdown.rs` の `markdown_text_puts_*`・`markdown_text_sends_*`・`markdown_text_wraps_*`・`markdown_text_keeps_*`・`markdown_text_adds_no_blank_line_around_an_image_alone_on_a_line`・`markdown_text_replaces_tabs_*`・`markdown_text_does_not_take_mark_characters_*`）、取得の対象（`src/tui/state.rs` の `body_images_are_requested_once_for_target_attachments_when_the_detail_is_shown`、`comment_images_are_requested_only_for_the_shown_comment_when_the_window_arrives_or_moves`）、描画の桁とスクロールの上限（`src/tui/view.rs` の `detail_body_draws_a_ready_image_between_the_words_of_its_line`、`detail_body_image_start_counts_wrapped_rows_and_is_clipped_by_scroll`、`comment_image_is_drawn_after_the_heading_and_changes_and_scrolls_with_the_body`）。

## Work Item #112: リスト・引用・表の中の画像

- 担当: O・C・K・R・Q は Agent（Worker か Root が実行し、Root が照合する）。V（端末が実際に画像を描くことと、Web 画面との見比べ）はユーザー。Agent の確認で代替しない。
- 入口、前提、観測は Work Item #111 の節と同じ。同じ `[bl-verify] inline-image` の課題を使う。なければ BLOCKED（この節では作らない）。
- 書込み: その課題の本文に `wi112-9` がないときだけ、本文の更新 1 回（今の本文の末尾に足した全文を送る）。`wi112 コメント` で始まるコメントがないときだけ、コメントの追加 1 回。どちらもあれば 0。ほかの課題には書き込まない。**書込みが失敗か結果不明なら、再送せずに止まり、課題を取り直して確かめる。**
- 動作（設計書「本文の画像」>「Web 画面に合わせる変更」）: リスト（入れ子、番号、チェック）・引用・表の中の画像を行の中に出す。記号・番号・チェックは画像の下端の行、引用の `>` と表の縦の罫線は画像の全部の行に出す。大きい画像はその場所の幅まで縮む。同じ画像が違う幅の場所にあれば、それぞれの大きさで出し、コメントを移っても課題の本文の画像は変わらない。リンクの中は文字のまま。

### 準備

Work Item #110 の節の「準備」（課題の用意の `view`・`comments` の確認まで）と、Work Item #111 の節の「準備」のうち関数 `body_rows`・`plain` と pane の tty・桁数の記録を行う（#111 の書込みは要らない）。Work Item #111 の節の R の関数 `large_rows`・`guide`・`frame` も定義する。`A` が空なら BLOCKED。続けて:

```sh
# 書込み（ないときだけ）。本文は今の全文の末尾に足す
if ! jq -e '.description | contains("wi112-9")' "$EV/view.stdout" > /dev/null; then
  jq -j .description "$EV/view.stdout" > "$T/body112.md"
  cat >> "$T/body112.md" <<'MD'


### wi112-1 リスト・引用・表

- 前 ![image][small-a.png] 後
  - ![image][large.png]
- [x] 済み ![image][small-b.png]
- [ ] ![image][small-a.png]
- [文字 ![image][small-a.png] 後](https://example.com/wi112)

9. 番号
10. ![image][large.png]

> 引用 ![image][small-a.png] 後
> > ![image][large.png]
>
> - ![image][small-b.png] 項目

| 左 | 右 |
| :- | -: |
| 前![image][small-a.png]後 | ![image][large.png] |

- 表

  | 中 |
  | :-: |
  | ![image][small-b.png] |

wi112-9 終わり
MD
  cp "$T/body112.md" "$EV/body112.md"; $R "$EV" update112 "$BL" issue update "$A" --body-file "$T/body112.md" --json
fi
if ! jq -e 'any(.items[]; (.content // "") | startswith("wi112 コメント"))' "$EV/comments.stdout" > /dev/null; then
  $R "$EV" comment-add112 "$BL" issue comment add "$A" --body "$(printf 'wi112 コメント\n\n| a | b | c |\n| - | - | - |\n| 1 | 2 | ![image][large.png] |')" --json
fi
$R "$EV" view112 "$BL" issue view "$A" --json; $R "$EV" comments112 "$BL" issue comment list "$A" --limit 100 --json
check view112 '.description | contains("wi112-9 終わり")'; check comments112 'any(.items[]; (.content // "") | startswith("wi112 コメント"))'
M=$(jq -r '[.items | sort_by(.id)[] | (.content // "") | startswith("wi112 コメント")] | index(true)+1' "$EV/comments112.stdout"); N=$(jq '.items|length' "$EV/comments112.stdout")
# height_of <image-rows.sh の出力> <桁数>: その桁数の最初の画像の行数
height_of() { grep "cells=$2 " "$1" | awk 'NR>1 && /row=U\+0305/{exit} {n++} END{print n+0}'; }
# rows112 <名前=桁数:行数>...: 標準入力の行の {名前} を画像にして、画像の高さに広げる（下端揃え）。上の方の行には画像と、
# 全部の行に出す {>}（引用）と {|}（表の縦の罫線）だけを出す。{_N} は空白 N 個、{-N} は罫線 `─` N 個
rows112() {
  perl -CSDA -e '
    my %size = map { /^(.+)=(\d+):(\d+)$/ ? ($1 => [$2, $3]) : () } splice @ARGV;
    while (my $row = <STDIN>) {
      chomp $row; $row =~ s/\{_(\d+)\}/" " x $1/ge; $row =~ s/\{-(\d+)\}/"\x{2500}" x $1/ge;
      my ($h) = sort { $b <=> $a } 1, map { $size{$_}[1] } $row =~ /\{(\w+)\}/g;
      for my $y (1 .. $h) {
        my $out = "";
        while ($row =~ /\G(?:\{(\w+)\}|\{([>|])\}|(.))/g) {
          if (defined $1) { my ($w, $ih) = @{$size{$1}}; $out .= $y > $h - $ih ? "I" . "x" x ($w - 1) : " " x $w }
          elsif (defined $2) { $out .= $2 eq ">" ? ">" : "\x{2502}" }
          else { $out .= $y == $h ? $3 : $3 =~ /[\p{EA=W}\p{EA=F}]/ ? "  " : " " }
        }
        $out =~ s/ +$//; print "$out\n";
      }
    }' "$@"
}
```

### O. `off`（文字のまま）

```sh
start off xo0-start; open_row "$A"; see xo1-detail "詳細 $A" "作成者 "
sleep 2; body_rows xo2; ok xo2-text-only test -z "$("$IR" "$EV/xo2-all.txt")"; plain "$EV/xo2-all.txt" > "$EV/xo2-observed.txt"
for s in '● 前 ![image][small-a.png] 後' '  ○ ![image][large.png]' '☑ 済み ![image][small-b.png]' '10. ![image][large.png]' '>> ![image][large.png]' '> - ![image][small-b.png] 項目' '  │ ![image][small-b.png] │'; do
  ok xo2-text grep -qxF -- "$s" "$EV/xo2-observed.txt"
done
quit xo3-quit; sleep 5
```

### C. `kitty`（課題の本文の行）

```sh
start kitty xc0-start; open_row "$A"; see xc1-detail "詳細 $A" "作成者 "; ok xc1-image wait_img xc1-detail body; sleep 5   # 全部の画像の全部の幅が届くまで
"$S" "$EV" xc1-top "$TT" > /dev/null; body_rows xc2; "$IR" "$EV/xc2-all.txt" > "$EV/xc2-images.txt"; plain "$EV/xc2-all.txt" > "$EV/xc2-observed.txt"
SW=$(sed -n '1s/.*cells=\([0-9]*\).*/\1/p' "$EV/xc2-images.txt"); SH=$(height_of "$EV/xc2-images.txt" "$SW")
# 大きい画像の幅: リストの 2 段目 98-2-2、番号 98-4、二重の引用 98-2-2 はどれも 94、2 列の表は (98-7)/2=45
H94=$(height_of "$EV/xc2-images.txt" 94); H45=$(height_of "$EV/xc2-images.txt" 45)
echo "small=${SW}x$SH large=94x$H94,45x$H45" | tee -a "$EV/data.txt"
SX=$SW; [ "$SX" -lt 5 ] && SX=5      # 表の列の幅は画像の代わりに置く印で決まり、印は 5 桁以上（本文の 11〜100 個目の画像）。狭い画像は揃えに合わせて空白で埋まる
C1=$((SX+5))      # 表の 1 列目: `前`、空白（画像の前に足す 1 桁）、画像、`後`
rows112 "s=$SW:$SH" "L=94:$H94" "T=45:$H45" > "$EV/xc2-expected.txt" <<ROWS
wi112-1 リスト・引用・表

● 前 {s} 後
  ○ {L}
☑ 済み {s}
☐ {s}
● 文字 ![image][small-a.png] 後 (https://example.com/wi112)

9. 番号
10. {L}

{>} 引用 {s} 後
>
{>}{>} {L}
>
{>} - {s} 項目

┌{-$((C1+2))}┬{-47}┐
│ 左{_$((C1-2))} │ {_43}右 │
├{-$((C1+2))}┼{-47}┤
{|} 前 {s}後{_$((SX-SW))} {|} {T} {|}
└{-$((C1+2))}┴{-47}┘

● 表

  ┌{-$((SX+2))}┐
  │ {_$(((SX-2)/2))}中{_$((SX-2-(SX-2)/2))} │
  ├{-$((SX+2))}┤
  {|} {_$(((SX-SW)/2))}{s}{_$((SX-SW-(SX-SW)/2))} {|}
  └{-$((SX+2))}┘

wi112-9 終わり
ROWS
# この節が足した部分（見出しから wi112-9 まで）の全行。画像の行と桁、`>` と罫線が全部の行にあることを含む
ok xc2-rows diff "$EV/xc2-expected.txt" <(sed '/^wi112-9 /q' "$EV/xc2-observed.txt" | tail -n "$(wc -l < "$EV/xc2-expected.txt" | tr -d ' ')")
# 一番下までスクロールすると、本文の最後の行が枠の最下行に出て、先頭に戻すと同じ画面
ok xc3-bottom test "$(jq -r '.description | rtrimstr("\n") | split("\n")[-1]' "$EV/view112.stdout")" = "$(tail -1 "$EV/xc2-observed.txt")"
hc keys "$TT" $(yes pageup | head -60); sleep 1; "$S" "$EV" xc4-top "$TT" > /dev/null; ok xc4-same cmp "$EV/xc1-top.screen" "$EV/xc4-top.screen"
```

`xc3-bottom` は、本文の最後の行が飾りのない段落のとき（この節が最後に足したとき）の期待。人が後ろに足した行が違えば、画面で見て record に書く。`xc2-step*.screen` は、画像が枠の上下の端で切れるときも、枠・表の罫線・`>` が残っていることを見る。

### R. `kitty`（端末の幅の変更）

C に続けて、詳細のフォーカスで行う。前提は #111 の節の R と同じ（pane の実際の桁数が 120 以上）。

```sh
# to_table <画面> <桁数>: 本文の枠の最初の画像が表の中の大きい画像（その桁数）になり、3 行以上出るまで本文を下へ送る
to_table() {
  "$S" "$EV" "$1" "$TT" > /dev/null; i=0
  while { [ "$(large_rows "$1" "$2")" -lt 3 ] || ! img "$1" body | head -1 | grep -q " cells=$2 "; } && [ "$i" -lt 200 ]; do
    hc keys "$TT" down > /dev/null; sleep 0.4; "$S" "$EV" "$1" "$TT" > /dev/null; i=$((i+1))
  done
}
to_table xr1-100 45; ok xr1-table test "$(large_rows xr1-100 45)" -ge 3; ok xr1-frame frame xr1-100 100
stty -f "$(cat "$T/tty.txt")" cols 120; sleep 6; "$S" "$EV" xr2-120 "$TT" > /dev/null
ok xr2-frame frame xr2-120 120; ok xr2-guide test "$(guide xr2-120)" = "$(guide xr1-100)"
# 表の中は (118-7)/2=55 桁に作り直す。上の画像が高くなるので、同じ場所まで送り直して見る
to_table xr2-table 55; ok xr2-table test "$(large_rows xr2-table 55)" -ge 3 -a "$(large_rows xr2-table 45)" = 0; ok xr2-table-frame frame xr2-table 120
stty -f "$(cat "$T/tty.txt")" cols 100; sleep 6; "$S" "$EV" xr3-100 "$TT" > /dev/null; ok xr3-frame frame xr3-100 100
```

狭めた直後は、前の大きさが入らない場所が届くまで文字になって本文が短くなるので、本文の終わりの近くではスクロールの位置が上へ動くことがある（元の位置に戻ることは求めない）。

### K. `kitty`（コメントの表と、課題の本文の画像）

R に続けて行う。課題の本文に表の中の大きい画像が見えている状態で、コメントへ移る。コメントの表は 3 列なので (98-10)/3=29 桁。

```sh
# above <画面>: コメントの枠より上（課題の本文まで）
above() { sed '/ コメント [0-9]*\/[0-9]*/,$d' "$EV/$1.screen" | sed 1d; }
hc keys "$TT" $(yes pageup | head -60); sleep 1; to_table xk0-table 45; ok xk0-same diff <(plain "$EV/xr1-100.screen") <(plain "$EV/xk0-table.screen")   # 幅を戻した画面は元と同じ
hc keys "$TT" down down down down      # コメントへ移ると本文の枠が低くなるので、表の見出しの分を先に送る
hc keys "$TT" tab; go_comment "$M"; see xk1-comment " コメント $M/$N" "wi112 コメント"; sleep 3
hc keys "$TT" pagedown pagedown; sleep 1; "$S" "$EV" xk2-end "$TT" > /dev/null
ok xk2-comment test "$(img xk2-end comment | sed 's/.*\(cells=[0-9]*\).*/\1/' | sort -u)" = cells=29
ok xk2-body test "$(large_rows xk2-end 45)" -ge 1                                  # 同じ画像が、本文では 45 桁のまま
ok xk2-bottom grep -q '^│└─*┴─*┴─*┘ ' <(sed -n 23p "$EV/xk2-end.screen")            # 表の下の罫線が枠の最下行
B=$(img xk2-end comment | tail -1 | cut -d' ' -f1); ok xk2-row test "$B" = 22
# 画像の行はどれも、枠の罫線と `│ 1 │ 2 │ ` の後の 12 桁目から始まり、上の方の行にも縦の罫線が 4 本ある
ok xk2-column test "$(img xk2-end comment | grep -vc ' col=12 ')" = 0
for y in $(img xk2-end comment | cut -d' ' -f1); do sed -n "${y}p" "$EV/xk2-end.screen"; done | plain /dev/stdin > "$EV/xk2-rows.txt"
ok xk2-borders test "$(grep -c '^│ [1 ] │ [2 ] │ Ix* │$' "$EV/xk2-rows.txt")" = "$(wc -l < "$EV/xk2-rows.txt" | tr -d ' ')"
# 別のコメントへ移って戻っても、課題の本文は（画像の id まで）同じ
OTHER=1; [ "$M" = 1 ] && OTHER=2
go_comment "$OTHER"; see xk3-other " コメント $OTHER/$N"; sleep 2; "$S" "$EV" xk3-other "$TT" > /dev/null; ok xk3-body diff <(above xk2-end) <(above xk3-other)
go_comment "$M"; see xk4-back " コメント $M/$N"; sleep 2; hc keys "$TT" pagedown pagedown; sleep 1; "$S" "$EV" xk4-back "$TT" > /dev/null; ok xk4-same cmp "$EV/xk2-end.screen" "$EV/xk4-back.screen"
```

### Q. 終了

```sh
quit xq1-quit
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は、#110 の節の準備の `view`・`comments` の 2 行を含めて 41 行で全部 `ok`。

### V. ユーザーの確認

画像を出せる端末（herdr の中では `images` を `kitty`）で、`[bl-verify] inline-image` の課題を Web 画面と並べて開く。リスト（入れ子、番号、チェック）・引用・表の中の画像の位置が Web 画面と 1 行・1 桁ほどの差で同じこと、大きい画像が枠を崩さないこと、スクロールとコメントの移動で残像や崩れがないことを見る。

### 後始末

Work Item #110 の節と同じ。

### 証拠

`*.screen`、`xo2-*`、`xc2-*`、`xk2-rows.txt`、`checks.txt`、`data.txt`、`view*.*`、`comments*.*`、書き込んだときは `update112.*`・`comment-add112.*`・`body112.md`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、書込みの数、画像の大きさ、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- `large.png`（3000×600）がどの場所の幅でも幅いっぱいになるときの期待。端末のセルが大きくて幅いっぱいにならない環境では、画面で見て record に書く。
- 画面では観測できない保証は自動テストが担う: 並べ方（`src/tui/markdown.rs` の `markdown_text_puts_images_in_list_items_*`・`markdown_text_puts_images_in_quotes_*`・`markdown_text_puts_images_in_table_cells_*`・`markdown_text_puts_images_in_tables_inside_*`・`markdown_text_wraps_an_image_row_in_a_quote_*`・`markdown_text_does_not_cut_images_*`・`markdown_text_sizes_the_same_image_for_each_place`）、狭すぎる場所（`markdown_text_keeps_an_image_as_text_where_its_place_is_too_narrow`）、済みの項目の灰色の範囲（`markdown_text_grays_the_same_words_of_done_items_with_images`）、取得が 1 回で済むことと幅ごとの保持（`src/tui/state.rs` の `the_same_image_in_places_of_different_widths_is_requested_one_width_at_a_time`、`body_images_over_the_limit_drop_only_those_the_shown_body_does_not_use`）、幅の変更の直後の大きさとスクロールの上限（`src/tui/view.rs` の `body_and_comment_draw_the_same_image_in_the_size_of_each_place`、`detail_body_scrolls_to_the_last_line_below_images_in_lists_quotes_and_tables`）。

## Work Item #117: `l` のポップアップの `y`（画像の記述のコピー）

- 担当: A・L・K・Q は Agent（Worker か Root が実行し、Root が照合する）。V（実際のクリップボードと、Web 画面の入力欄への貼付け）はユーザー。Agent の確認で代替しない（利用者のクリップボードを書き換えるため）。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、100×25 で起動する。期待値は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #100 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、有料プランのスペース、書式が Markdown のプロジェクト）。件名が `[bl-verify] attach` で始まる、完了でない課題のうち、画像と画像以外の添付があり、課題の本文に添付の画像の記述があるもの（Work Item #97・#99 の節で残る形）。なければ BLOCKED（この節では作らない）。
- 書込み: なし（`bl` は GET だけ。コピーは API を呼ばない）。
- コピーの観測: Work Item #77 の節と同じ、引数をファイルに書くだけの `osascript` の shim。本物の `osascript` は呼ばない。
- 動作（設計書「TUI」>「コピー」の「画像の記述のコピー」）: 添付のタブの画像の行と、リンクのタブの `画像: <名前>` の行の `y` は、argv が `-l` `JavaScript` `-e` `<script>` `![image][<名前>]` の 5 個（テキストだけ。HTML はない）。最下行に ` コピーしました: ![image][<名前>]`。画像以外の行では `osascript` を呼ばずに理由を出す。ポップアップは開いたまま。本体の `y` / `Y` は 6 個のまま。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #67 の節の「準備」の関数 `rows` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義、Work Item #101 の節の「準備」の関数 `open_row` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# 課題 A と、本文に記述のある添付の画像 IMG（名前に [ ] を含まない）、画像以外の添付 TXT
DATA=$(jq -c 'def image: test("\\.(png|jpe?g|gif)$"; "i");
  [.items[] | select((.summary|startswith("[bl-verify] attach")) and .status.id!=4) | (.description // "") as $d | [.attachments[].name] as $n
    | {key: .issueKey, img: [$n[] | select(image and (test("[\\[\\]]")|not)) | select(. as $i | $d | contains("![image][" + $i + "]"))][0], txt: [$n[] | select(image|not)][0]}
    | select(.img and .txt)][0] // empty' "$EV/issue-list.stdout")
[ -n "$DATA" ] || echo BLOCKED
A=$(printf '%s' "$DATA" | jq -r .key); IMG=$(printf '%s' "$DATA" | jq -r .img); TXT=$(printf '%s' "$DATA" | jq -r .txt)
echo "P=$P A=$A IMG=$IMG TXT=$TXT" > "$EV/data.txt"
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
Y1=$A; "$BL" issue view "$Y1" --json > "$T/y1-view.json"
```

ここで、Work Item #77 の節の「準備」のうち、期待のファイル（`U=` から `unset U` まで）と `osascript` の shim（`SHIM=` から `chmod` まで）の作成と、関数 `check` の定義を行う（課題は上の `Y1`）。続けて:

```sh
last_is() { if [ "$(tail -1 "$EV/$1.screen" | sed 's/ *$//')" = "$2" ]; then mark ok "$1-last"; else mark NG "$1-last"; fi; }
# press <キー>: 前の shim の出力を消してからキーを送る
press() { rm -rf "$SHIM/out"; hc keys "$TT" "$1"; }
# reference_copied <画面>: shim の引数が 5 個で、5 個目が IMG の記述ちょうど（改行なし）なら ok
reference_copied() {
  o=$SHIM/out; { cat "$o/argc"; for i in 1 2 3 5; do cat "$o/arg$i"; echo; done; } > "$EV/$1.args"; cp "$o/arg4" "$EV/$1.script"
  if [ "$(sed -n 1,4p "$EV/$1.args" | tr '\n' ' ')" = "5 -l JavaScript -e " ] && grep -qF 'function run(argv)' "$o/arg4" &&
    printf '![image][%s]' "$IMG" | cmp -s - "$o/arg5"; then mark ok "$1-args"; else mark NG "$1-args"; fi
}
# issue_copied <ケース名> <key|summary>: 本体のコピー。引数が 6 個で、HTML とテキストが期待（Work Item #77）と同じなら ok
issue_copied() {
  check "$1" "$2" > /dev/null
  if [ "$(cat "$EV/$1.argc")" = 6 ] && [ "$(tr '\n' ' ' < "$EV/$1.args123")" = "-l JavaScript -e " ] &&
    [ "$(tr '\n' ' ' < "$EV/$1.match")" = "HTML_MATCH TEXT_MATCH " ]; then mark ok "$1-args"; else mark NG "$1-args"; fi
}
# to_row <名前>: 添付のタブで、タブを往復して先頭に戻してから、名前の行まで下げる
to_row() {
  n=$("$BL" issue attachment list "$A" --json | jq --arg n "$1" '[.items[].name] | index($n)')
  hc keys "$TT" '[' ']'; i=0; while [ "$i" -lt "$n" ]; do hc keys "$TT" down; i=$((i+1)); done
}
hc send "$TT" "stty size"; sleep 1; "$S" "$EV" stty "$TT"   # 元の大きさを record に書く
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && PATH=$SHIM:\$PATH && hash -r && command -v osascript"
see shim "$SHIM/osascript"      # NG なら bl を起動しない（see の後の hc は何も送らない）
hc send "$TT" "clear; $BLT"; see start "課題 $P  ページ 1/" "?ヘルプ"
```

### A. 添付のタブ（詳細のフォーカス）と、本体の `y`

エラーは次の成功まで最下行に残り、案内を隠す。案内は、失敗を起こす前に見る。

```sh
open_row "$A"; see a1-detail "詳細 $A" "Tab切替" "作成者 "
hc keys "$TT" l '['; to_row "$IMG"; see a2-guide "│> $IMG" "x削除"
last_is a2-guide " ↑↓選択 []タブ a本文に追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
press y; see a3-copied "│> $IMG" "リンク - 親子" "コピーしました: "; last_is a3-copied " コピーしました: ![image][$IMG]"; reference_copied a3-copied
touch "$SHIM/fail"; press y; see a4-failed "│> $IMG" "リンク - 親子" "コピーできませんでした: "
last_is a4-failed " コピーできませんでした: osascript が失敗しました（exit status: 1）"; rm "$SHIM/fail"
press y; see a5-recovered "│> $IMG" "リンク - 親子" "コピーしました: "; lacks a5-recovered "コピーできませんでした"; reference_copied a5-recovered
# 画像以外: 呼ばずに理由を出す
to_row "$TXT"; press y; see a6-refused "│> $TXT" "リンク - 親子" "画像の記述をコピーできません"
last_is a6-refused " 画像（png・jpg・jpeg・gif）ではないので、画像の記述をコピーできません"
sleep 2; if [ -e "$SHIM/out" ]; then mark NG a6-not-called; else mark ok a6-not-called; fi
# 回帰: 閉じて本体の y と Y
hc keys "$TT" esc; sleep 1; press y; see a7-key "詳細 $A" "コピーしました: $A"; lacks a7-key "リンク - 親子"; issue_copied a7-issue-key key
sleep 1; press shift+y; see a8-summary "コピーしました: $A "; issue_copied a8-issue-summary summary
```

### L. リンクのタブ（詳細のフォーカス）

```sh
hc keys "$TT" l ']'; see l1-links "画像: $IMG" "Enter開く"
i=$(rows "$EV/l1-links.screen" | grep -nxF "画像: $IMG" | cut -d: -f1); while [ "${i:-1}" -gt 1 ]; do hc keys "$TT" down; i=$((i-1)); done
see l2-guide "│> 画像: $IMG" "dダウンロード"; last_is l2-guide " ↑↓選択 []タブ Enter開く dダウンロード y記述をコピー Esc閉じる Ctrl+C終了"
press y; see l3-copied "│> 画像: $IMG" "リンク - 親子" "コピーしました: "; last_is l3-copied " コピーしました: ![image][$IMG]"; reference_copied l3-copied
```

### K. コメントのフォーカス

```sh
hc keys "$TT" '[' esc tab l; to_row "$IMG"; see k1-guide "│> $IMG" "x削除"
last_is k1-guide " ↑↓選択 []タブ aコメントで追加 dダウンロード y記述をコピー x削除 Esc閉じる Ctrl+C終了"
press y; see k2-copied "│> $IMG" "リンク - 親子" "コピーしました: "; last_is k2-copied " コピーしました: ![image][$IMG]"; reference_copied k2-copied
hc keys "$TT" esc; sleep 1; press y; see k3-key "コピーしました: $A"; issue_copied k3-issue-key key
sleep 1; press shift+y; see k4-summary "コピーしました: $A "; issue_copied k4-issue-summary summary
```

### Q. 終了

```sh
hc keys "$TT" q; hc send "$TT" "echo \"bl exit=\$?\""; see q1-quit "bl exit=0"
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 37 行で全部 `ok`。`a3-copied`・`l2-guide`・`k1-guide` の画面は、枠と案内が崩れていないことも見る。

### V. ユーザーの確認

自分の端末の `bl` で、添付の画像の行の `y` で記述をコピーし、Web 画面のコメントの入力欄（Markdown）に貼る。`![image][名前]` がそのまま入ることを見る。画像の表示まで見るときは、検証用の課題に送信して確かめる。本体の `y` / `Y` が今までどおり貼れることも見る（Work Item #77 の節の Y9）。リッチテキストの入力欄での動きは、切り替えが提供されてから見る（受入の条件ではない）。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）に加えて `rm -rf "$SHIM"`。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*.args`、`*.script`、`*-issue-*`（`.argc`、`.args123`、`.script`、`.html`（host を伏せたもの）、`.text`、`.match`）、`checks.txt`、`data.txt`、`project-list.*`、`issue-list.*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 A のキー、選んだ画像と画像以外の名前、端末の元の大きさ、各ケースの成否、429 の有無、V の結果（未実施なら未確認）を書く。

### 注意

- 利用者のクリップボードを書き換えないよう、`bl` は shim を PATH の先頭に置いたシェルで起動する（`shim` で確かめる）。
- `see` が NG になると、その後の `hc` は何も送らない。読取りだけなので、原因を直してから新しい run で最初から行ってよい。
- 実物を用意しにくい保証は自動テストが担う（`src/tui/state.rs`）: 名前に `[` `]` を含む画像、Backlog 記法のプロジェクトとプロジェクトの情報が未取得のとき、判定の順（`y_refuses_references_that_would_not_become_images_with_the_reason`）、拡張子が大文字の画像と、課題・URL・外部の画像の行で何もしないこと（`y_on_an_attachment_image_copies_its_reference_and_keeps_the_popup_open`）、親子と関連のタブ、行のない状態（`y_does_nothing_on_the_family_and_related_tabs_or_without_rows`）。
- 本物の `osascript` がテキストだけを書くことは Agent は確かめない（V）。スクリプトの形は `*.script` で見る。

## Work Item #119: 移動のキー（`J`/`K`、`g`/`G`、`N`/`P`、`Ctrl+P`）

- 担当: L・D・C・H・Q は Agent（Worker が実行し、Root が自分で再実行して照合する）。V（自分の端末に `Ctrl+P` が届くこと、使いやすさ）はユーザー。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで、`scripts/question-key.exp` 越しに 100×25 で起動する（`?` は `ctrl+g` で送る。Work Item #78 の節）。期待値は `bl-cli`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。書式が Markdown のプロジェクトに、完了でない課題が 21 件以上あり、下の D と C に当たる課題がある（なければ、そのケースは「実 Backlog では未確認、自動テストで保証」と record に書く。この節では課題もコメントも作らない）。
- 書込み: なし（`bl` は GET だけ。フォームは開かない）。
- 課題の検索 API の回数の制限と 429 の扱いは Work Item #6 の節と同じ。
- 動作（README の「キー」の表、設計書「画面構成」）: `J`/`K` は `PageDown`/`PageUp` の別名（課題一覧は見えている行数ぶん、詳細とコメントは 10 行）。`g`/`G`（`Home`/`End`）は課題一覧のページの先頭 / 末尾の行、詳細とコメントの一番上 / 一番下（表示中のコメントは変わらない）。`N`/`P` は課題一覧の最後 / 最初のページ、コメントの最新 / 最古（詳細のフォーカスでは何もしない）。`Ctrl+P` は課題一覧と詳細の画面でプロジェクトのポップアップ。`P` では開かず、`Ctrl+F`/`Ctrl+B` は何もしない。
- 大文字は `hc keys "$TT" shift+j` の形で送る（`J` は小文字の `j` として届く）。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #78 の節の「準備」の `QK` と関数 `foot` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義、Work Item #101 の節の「準備」の関数 `open_row` の定義、Work Item #102 の節の「準備」の関数 `ok` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '[.items[] | select(.textFormattingRule=="markdown" and (.archived|not))][0].projectKey // empty' "$EV/project-list.stdout")   # 空なら BLOCKED
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# D: 本文が 30 行以上（枠は 8 行）で、最後の行が ASCII だけで 1 行に収まる課題
D=$(jq -r '[.items[] | select(.status.id!=4) | ((.description // "") | gsub("\r";"") | split("\n")) as $l | select(($l|length)>=30)
  | select([$l[] | select(test("\\S"))][-1] | test("^[ -~]{1,98}$")) | .issueKey][0] // empty' "$EV/issue-list.stdout")
D_LAST=$(jq -r --arg k "$D" '.items[] | select(.issueKey==$k).description | gsub("\r";"") | [split("\n")[] | select(test("\\S"))][-1]' "$EV/issue-list.stdout")
# C と I: 本文だけの変更（差分が 30 行以上）で、差分の最後の行が画像でないコメントを、最古でも最新でもない I 件目に持つ課題（M は件数）
C=""
for k in $(jq -r '.items[] | select(.status.id!=4).issueKey' "$EV/issue-list.stdout"); do
  "$BL" issue comment list "$k" --order asc --limit 100 --json > "$EV/comments.json"
  X=$(jq -c '(.items|length) as $m | [.items | to_entries[] | select(.key>0 and .key<$m-1 and (.value.content // "")=="" and [.value.changeLog[].field]==["description"])
    | (.value.changeLog[0].newValue // "" | gsub("\r";"") | split("\n")) as $l | select(($l|length)>=30) | [$l[] | select(test("\\S"))][-1] as $t
    | select($t | test("!\\[") | not) | {i: (.key+1), m: $m, last: $t}][0] // empty' "$EV/comments.json")
  [ -n "$X" ] && { C=$k; I=$(printf '%s' "$X" | jq .i); M=$(printf '%s' "$X" | jq .m); C_LAST=$(printf '%s' "$X" | jq -r .last); break; }
done
echo "P=$P D=$D C=$C I=$I M=$M" | tee "$EV/data.txt"
[ -n "$P" ] && [ -n "$D" ] && [ -n "$C" ] || echo BLOCKED
mkdir -p "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
# keys <画面> <キー>...: キーを送り、1 秒後の画面を保存する
keys() { n=$1; shift; hc keys "$TT" "$@"; sleep 1; "$S" "$EV" "$n" "$TT" > /dev/null; }
same() { ok "$1-same" cmp -s "$EV/$1.screen" "$EV/$2.screen"; }                          # same <画面> <前の画面>
moved() { if cmp -s "$EV/$1.screen" "$EV/$2.screen"; then mark NG "$1-moved"; else mark ok "$1-moved"; fi; }
# last_row <画面> detail|comment: 枠の最下行の文字（左右の枠と空白を除く）
last_row() { awk -v w="$2" '/^└/ { q = p; if (w == "detail") exit } { p = $0 } END { print q }' "$EV/$1.screen" | sed 's/^│//; s/ *│ *$//'; }
foot_is() { ok "$1-foot" test "$(foot "$1")" = "$2"; }
times() { i=0; while [ "$i" -lt "$2" ]; do printf '%s ' "$1"; i=$((i+1)); done; }        # times <キー> <回数>
LIST_FOOT=" ↑↓移動 Enter詳細 ←→ページ /検索 Ctrl+Pプロジェクト c作成 u更新 oブラウザ yコピー ?ヘルプ q終了"
[ "$(hc get "$TT" | jq .cols)" -ge 100 ] || { HA do pane.zoom --pane "$PANE"; sleep 1; }   # 100 桁未満なら自分の pane だけを広げる
hc get "$TT" | jq -c '{cols, rows}' | tee "$EV/size.txt"      # cols が 100 未満なら BLOCKED（画面が折り返して比べられない）
hc send "$TT" "clear; cd $T/work && expect -f $QK $BLT"; see l0-start "課題 $P  ページ 1/" "?ヘルプ"
```

### L. 課題一覧

```sh
foot_is l0-start "$LIST_FOOT"
keys l1-shift-j shift+j; moved l1-shift-j l0-start
keys l2-ctrl-f ctrl+f; same l2-ctrl-f l1-shift-j; keys l3-ctrl-b ctrl+b; same l3-ctrl-b l1-shift-j
keys l4-shift-k shift+k; keys l5-pagedown home pagedown; same l5-pagedown l1-shift-j
keys l6-pageup pageup; same l6-pageup l4-shift-k
keys l7-home home; same l7-home l0-start
keys l8-shift-g shift+g; moved l8-shift-g l0-start; keys l9-g g; same l9-g l0-start
keys l10-end end; same l10-end l8-shift-g; keys l11-home home; same l11-home l0-start
PAGES=$(sed -n 's/.*ページ 1\/\([0-9]*\)（.*/\1/p' "$EV/l0-start.screen"); echo "PAGES=$PAGES" | tee -a "$EV/data.txt"
if [ "$PAGES" -gt 1 ]; then
  sleep 5; hc keys "$TT" shift+n; see l12-last "ページ $PAGES/$PAGES（"; lacks l12-last "取得中"
  keys l13-first shift+p; same l13-first l0-start; keys l14-last-again shift+n; same l14-last-again l12-last; keys l15-first shift+p; same l15-first l0-start
else                                                    # ページの移動は未確認。端で何もしないことだけを見る
  keys l12-shift-n shift+n; same l12-shift-n l0-start; keys l13-shift-p shift+p; same l13-shift-p l0-start
fi
hc keys "$TT" ctrl+p; see l16-popup "┌ プロジェクト" "検索: " "文字で絞り込み"; sleep 2; keys l17-closed esc; same l17-closed l0-start
```

`PAGES` が 1 なら `N`/`P` のページの移動は「実 Backlog では未確認、自動テストで保証」と record に書く（確認のために課題を作らない）。

### D. 詳細のフォーカス

```sh
open_row "$D"; see d0-top "詳細 $D" "Tab切替" "作成者 " " コメント "; sleep 3; "$S" "$EV" d0-top "$TT" > /dev/null
keys d1-shift-j shift+j; moved d1-shift-j d0-top
keys d2-shift-k shift+k; same d2-shift-k d0-top
keys d3-pagedown pagedown; same d3-pagedown d1-shift-j; keys d4-pageup pageup; same d4-pageup d0-top
keys d5-down10 $(times down 10); same d5-down10 d1-shift-j          # 10 行
keys d6-shift-g shift+g; ok d6-last test "$(last_row d6-shift-g detail)" = "$D_LAST"
keys d7-stop shift+j down; same d7-stop d6-shift-g                   # 端で止まる
keys d8-g g; same d8-g d0-top
keys d9-end end; same d9-end d6-shift-g; keys d10-home home; same d10-home d0-top
keys d11-nothing n p shift+n shift+p ctrl+f ctrl+b; same d11-nothing d0-top      # P でポップアップも開かない
hc keys "$TT" ctrl+p; see d12-popup "┌ プロジェクト" "詳細 $D" "文字で絞り込み"; sleep 2; keys d13-closed esc; same d13-closed d0-top
```

### C. コメントのフォーカス

```sh
keys c-list esc g; same c-list l0-start
open_row "$C"; see c-open "詳細 $C" "Tab切替" "作成者 " " コメント $M/$M"
hc keys "$TT" tab; hc keys "$TT" shift+p; see c0-oldest " コメント 1/$M"; keys c0-stop shift+p; same c0-stop c0-oldest
hc keys "$TT" $(times n $((I-1))); see c1-top " コメント $I/$M"; sleep 1; "$S" "$EV" c1-top "$TT" > /dev/null
keys c2-shift-j shift+j; moved c2-shift-j c1-top; ok c2-title grep -qF " コメント $I/$M" "$EV/c2-shift-j.screen"
keys c3-shift-k shift+k; same c3-shift-k c1-top
keys c4-pagedown pagedown; same c4-pagedown c2-shift-j; keys c5-pageup pageup; same c5-pageup c1-top
keys c6-down10 $(times down 10); same c6-down10 c2-shift-j
keys c7-shift-g shift+g; ok c7-title grep -qF " コメント $I/$M" "$EV/c7-shift-g.screen"
ok c7-last test "$(last_row c7-shift-g comment | cut -c2-)" = "$C_LAST"          # 差分の行の先頭の 1 桁（+ - 空白）を除く
keys c8-stop shift+j down; same c8-stop c7-shift-g
keys c9-g g; same c9-g c1-top
keys c10-end end; same c10-end c7-shift-g; keys c11-home home; same c11-home c1-top
hc keys "$TT" ctrl+p; see c12-popup "┌ プロジェクト" "詳細 $C" "文字で絞り込み"; sleep 2; keys c13-closed esc; same c13-closed c1-top
hc keys "$TT" shift+n; see c14-newest " コメント $M/$M"; keys c14-stop shift+n; same c14-stop c14-newest
hc keys "$TT" p; see c15-older " コメント $((M-1))/$M"; hc keys "$TT" n; see c16-newer " コメント $M/$M"; same c16-newer c14-newest
hc keys "$TT" shift+p; see c17-oldest " コメント 1/$M"; same c17-oldest c0-oldest
```

### H. ヘルプ

```sh
# コメント（27 行。選択は 0 から数えて 24 が P、25 が N、26 が e）
keys h1-comment ctrl+g; see h1-comment "> Tab " "Ctrl+P " "PageUp（K） " "PageDown（J） " "Home（g） "; lacks h1-comment "自分のコメントの本文を編集"
keys h2-comment-end $(times j 30); see h2-comment-end "Home（g） " "コメントの一番上へ" "End（G） " "コメントの一番下へ" "最古のコメントへ" "最新のコメントへ" "> e "
keys h3-closed esc; same h3-closed c17-oldest
keys h4-help-n ctrl+g $(times j 25); see h4-help-n "> N "; hc keys "$TT" enter; see h5-newest " コメント $M/$M"; same h5-newest c14-newest
# 詳細（22 行。最後が End）
keys h6-list esc g; same h6-list l0-start
open_row "$D"; see h6-detail "詳細 $D" "作成者 "; sleep 3
keys h7-detail ctrl+g; see h7-detail "> Tab " "Ctrl+P " "PageUp（K） " "PageDown（J） " "Home（g） " "本文の一番上へ"; lacks h7-detail "本文の一番下へ"
keys h8-detail-end $(times j 30); see h8-detail-end "> End（G） " "本文の一番下へ"
keys h9-run-end enter; same h9-run-end d6-shift-g                                 # Enter で一番下へ
# 課題一覧（23 行。11 が Ctrl+P、最後が Ctrl+C）
keys h10-list esc g; same h10-list l0-start
keys h11-help ctrl+g; see h11-help "> PageDown（J） " "PageUp（K） " "Home（g） " "End（G） " "N " "最後のページへ" "P " "最初のページへ" "Ctrl+P "; lacks h11-help "Ctrl+C  "
foot_is h11-help " ↑↓選択 Enter実行 Esc/?閉じる Ctrl+C終了"
keys h12-help-end $(times j 25); see h12-help-end "> Ctrl+C " "終了する"; keys h13-closed esc; same h13-closed l0-start
keys h14-help-p ctrl+g $(times j 11); see h14-help-p "> Ctrl+P "; hc keys "$TT" enter; see h15-popup "┌ プロジェクト" "検索: "; sleep 2; keys h16-closed esc; same h16-closed l0-start
```

### Q. 終了

```sh
hc keys "$TT" q; hc send "$TT" "echo \"bl exit=\$?\""; see q1-quit "bl exit=0"
grep -c '^NG' "$EV/checks.txt"   # 0
```

`checks.txt` は 79 行（`PAGES` が 2 以上なら 82 行）で全部 `ok`。`h1-comment`・`h7-detail`・`h11-help`・`l16-popup`・`d12-popup` の画面は、枠と案内が崩れていないことも見る。

### V. ユーザーの確認

自分の端末の `bl` で、`Ctrl+P` が届いてプロジェクトのポップアップが開くこと、`J`/`K`、`g`/`G`、`N`/`P` が README の「キー」の表のとおりに使いやすく動くこと。

### 後始末

Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`checks.txt`、`data.txt`、`size.txt`、`project-list.*`、`issue-list.*`、`comments.json`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、課題 D と C のキー、`I`・`M`・`PAGES`、各ケースの成否、429 の有無、未確認の範囲（`PAGES` が 1 ならページの移動、V）を書く。

### 注意

- 画面の比較（`same`）は、同じ位置なら画面が 1 文字も違わないことを見る。実行中に他の人が課題やコメントを変えると合わないので、原因を確かめてから新しい run で最初から行う。
- `see` が NG になると、その後の `hc` は何も送らない。
- 自動テストが担う保証（`src/tui/state.rs`）: ページの `N`/`P`（離れたページをその 1 ページだけ取得する、訪問済みなら取得しない、端・取得中では何もしない。`upper_n_and_p_go_to_the_last_and_first_page_without_fetching_between`。総ページ数が不明の間の `N`。`upper_n_does_nothing_while_the_page_count_is_unknown`）、コメントの `N`/`P` の取得のしかた（`moving_past_oldest_in_window_fetches_older_page_with_max_id`、`jumping_to_oldest_outside_window_fetches_only_the_oldest_page`、`comment_count_is_fetched_when_the_window_is_replaced_and_kept_when_extended`）、詳細とコメントのスクロールで取得しないこと（`detail_and_comments_scroll_by_10_lines_and_to_both_ends`）、知らせの 2 文が 100 桁に収まること（`src/tui/view.rs` の `other_project_notices_fit_in_100_columns`）。

## Work Item #122: 課題の作成で補う種別と優先度の既定値

- 担当: 全ケース Agent（Worker が実行し、Root が自分で再実行して照合する）。ユーザーは最終受入だけ。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで 100×25 で起動する。`bl-cli issue create`（`target/debug/bl-cli`）。profile は SKILL.md の前提の `PROF`（開発用スペース。`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #6 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`jq`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトに種別が 1 つ以上、優先度に ID 3 とそれ以外がある（なければ BLOCKED）。種別が 1 つだけなら、先頭以外の種別の確認だけを BLOCKED と record に書く（種別を作らない）。
- 書込み: 1 回の run で課題を 3 件だけ作る（B3、C1、C2。件名の先頭は `[bl-verify] wi122 <日時>`）。ほかの書込みはしない。課題は残る。C3 は入力エラーで送らない。
- 課題の検索 API の回数の制限と 429 の扱いは Work Item #6 の節と同じ。
- 動作（README の「作業ディレクトリの設定」、設計書「設定」）: `issue.create` に指定がない項目だけを補う。`bl` の作成のフォームは、種別が候補の先頭、優先度が「中」（ID 3）を選んだ状態で開き、これは変更に数えない。`bl-cli issue create` は優先度だけを「中」にし、種別がなければ入力エラー。設定の値を優先し、設定の名前の誤りは補わずにエラーを出してその項目を空にする。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し（`P` と `work` の設定は下で作る）、Work Item #97 の節の「準備」の関数 `check` と `rejected` の定義、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義、Work Item #102 の節の「準備」の関数 `ok` と `quit` の定義を行う。続けて:

```sh
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '.items[0].projectKey // empty' "$EV/project-list.stdout")
$R "$EV" issue-type-json "$BL" issue-type list -p "$P" --json
$R "$EV" priority-json "$BL" priority list --json
TY1=$(jq -r '.items[0].id // empty' "$EV/issue-type-json.stdout"); TY1N=$(jq -r '.items[0].name // empty' "$EV/issue-type-json.stdout")
PR3N=$(jq -r '.items[] | select(.id==3).name' "$EV/priority-json.stdout")
PRX=$(jq -r '[.items[] | select(.id!=3)][0].id // empty' "$EV/priority-json.stdout"); PRXN=$(jq -r '[.items[] | select(.id!=3)][0].name // empty' "$EV/priority-json.stdout")
[ -n "$P" ] && [ -n "$TY1" ] && [ -n "$PR3N" ] && [ -n "$PRX" ] || echo BLOCKED
# 設定で指定する種別。2 番目がなければ先頭で代え、先頭以外の種別の確認は BLOCKED と record に書く
TYS=$(jq -r '(.items[1] // .items[0]).id' "$EV/issue-type-json.stdout"); TYSN=$(jq -r '(.items[1] // .items[0]).name' "$EV/issue-type-json.stdout")
[ "$TYS" != "$TY1" ] || echo "BLOCKED: 先頭以外の種別"
mkdir -p "$T/work/.backlog" "$T/work-set/.backlog" "$T/work-bad/.backlog"
jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
jq -n --arg p "$P" --arg t "$TYSN" --arg r "$PRXN" '{project:$p, issue:{create:{issueType:$t, priority:$r}}}' > "$T/work-set/.backlog/settings.json"
jq -n --arg p "$P" '{project:$p, issue:{create:{issueType:"nosuch-blverify"}}}' > "$T/work-bad/.backlog/settings.json"
total() { "$BL" issue list -p "$P" --status all --limit 1 --json | jq .total; }
BEFORE=$(total)
TAG="[bl-verify] wi122 $(date +%Y%m%d-%H%M%S)"
echo "P=$P TY1=$TY1 TYS=$TYS PRX=$PRX BEFORE=$BEFORE TAG=$TAG" | tee "$EV/data.txt"
# checked <画面> <名前>...: 画面の [x] の候補が、挙げた名前だけ（過不足なし）なら ok
checked() {
  local n=$1; shift
  grep -o '\[x\] [^│]*' "$EV/$n.screen" | sed 's/^\[x\] //; s/ *$//' | sort > "$EV/$n.checked"
  ok "$n-checked" test "$(cat "$EV/$n.checked")" = "$(printf '%s\n' "$@" | sort)"
}
# start_in <画面> <作業ディレクトリ>: bl を起動し、課題一覧が出るまで待つ
start_in() { hc send "$TT" "clear; cd $T/$2 && stty rows 25 cols 100 && $BLT"; see "$1" "課題 $P  ページ 1/" "?ヘルプ"; }
# closed <画面>: Esc を押し、破棄の確認なしで課題一覧へ戻れば ok
closed() { hc keys "$TT" esc; see "$1" "課題 $P  ページ 1/" "?ヘルプ"; lacks "$1" "入力を破棄しますか？"; lacks "$1" "課題の作成 $P"; }
hc send "$TT" "clear; stty size"; sleep 1; "$S" "$EV" size "$TT"     # 元の大きさ。後で戻すので record に書く
[ "$(hc get "$TT" | jq .cols)" -ge 100 ] || { HA do pane.zoom --pane "$PANE"; sleep 1; }   # 100 桁未満なら自分の pane だけを広げる
hc get "$TT" | jq -c '{cols, rows}' | tee "$EV/size.txt"             # cols が 100 未満か rows が 25 未満なら BLOCKED
```

### B. `bl` の作成のフォーム

```sh
# B1・B2: issue.create なし。初期値と、変更なしの Esc
start_in b0-list work
hc keys "$TT" c; see b1-form "課題の作成 $P" "[x] $TY1N" "[x] $PR3N"; checked b1-form "$TY1N" "$PR3N"
closed b2-closed
# B3: 件名だけ入れて作成（hc send の Enter で確認画面へ進む）
hc keys "$TT" c; see b3-form "課題の作成 $P" "[x] $TY1N" "[x] $PR3N"
hc send "$TT" "$TAG B3"; see b3-confirm "課題の作成の確認 $P" "$TAG B3" "種別: $TY1N  優先度: $PR3N" "y で送信"
hc keys "$TT" y; see b3-result "作成しました: "
B3=$(sed -n 's/.*作成しました: \([A-Z0-9_]*-[0-9]*\).*/\1/p' "$EV/b3-result.screen"); echo "B3=$B3" | tee -a "$EV/data.txt"   # 空なら止まる（同じ作成を繰り返さない）
hc keys "$TT" esc; see b3-list "課題 $P  ページ 1/" "?ヘルプ"
$R "$EV" b3-view "$BL" issue view "$B3" --json
check b3-view '.summary==$s and .issueType.id==$t and .priority.id==3 and .assignee==null' --arg s "$TAG B3" --argjson t "$TY1"
quit b3-quit
# B4: 設定の値（先頭以外の種別、「中」以外の優先度）が優先
start_in b4-list work-set
hc keys "$TT" c; see b4-form "課題の作成 $P" "[x] $TYSN" "[x] $PRXN"; checked b4-form "$TYSN" "$PRXN"
closed b4-closed; quit b4-quit
# B5: 種別の名前の誤り。種別は空、設定がない優先度は「中」
start_in b5-list work-bad
hc keys "$TT" c; see b5-form "課題の作成 $P" "[x] $PR3N" '入力エラー: issue.create.issueType の "nosuch-blverify" に完全一致する種別がありません'; checked b5-form "$PR3N"
closed b5-closed; quit b5-quit
```

### C. `bl-cli issue create`

```sh
create() { local d=$1 c=$2; shift 2; (cd "$T/$d" && "$R" "$EV" "$c" "$BL" issue create --json --title "$TAG $c" "$@"); }
create work c1-type-only --issue-type "$TY1N"
check c1-type-only '.issueType.id==$t and .priority.id==3' --argjson t "$TY1"
create work-set c2-settings
check c2-settings '.issueType.id==$t and .priority.id==$r' --argjson t "$TYS" --argjson r "$PRX"
create work c3-no-type; rejected c3-no-type
ok c3-message jq -e '.error.message | startswith("種別が指定されていません。")' "$EV/c3-no-type.stderr"
AFTER=$(total); echo "AFTER=$AFTER C1=$(jq -r .issueKey "$EV/c1-type-only.stdout") C2=$(jq -r .issueKey "$EV/c2-settings.stdout")" | tee -a "$EV/data.txt"
ok total test "$AFTER" -eq $((BEFORE + 3))
grep -c '^NG' "$EV/checks.txt"   # 0
```

| ケース | 確かめること |
| --- | --- |
| B1 | `issue.create` なしで、種別の一番上（一覧の応答の先頭）と優先度「中」だけが `[x]` |
| B2 | 開いてすぐの `Esc` は、破棄の確認なしで閉じる |
| B3 | 件名を入れて `Enter` で確認画面へ進み、種別と「中」が出る。その値で課題ができる |
| B4 | `issue.create` の種別と優先度だけが `[x]`。自動の値は入らない |
| B5 | 種別はどれも `[ ]` で、設定のキーを示すエラーが出る。優先度は「中」 |
| C1 | 種別だけの指定で終了 0、優先度の ID が 3 |
| C2 | 設定の種別と「中」以外の優先度で終了 0 |
| C3 | 種別がなければ終了 2、`kind` が `input`、`write` が `not_performed`。課題の総数は B3・C1・C2 の 3 件しか増えない |

`checks.txt` は 31 行で全部 `ok`。`b1-form`・`b4-form`・`b5-form` の画面は、`[x]` が種別と優先度の枠の中にあり、枠と案内が崩れていないことも見る。

### 後始末

`hc send "$TT" "stty rows <元の行> cols <元の桁>"` の後、Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠

`*.screen`、`*.checked`、`checks.txt`、`data.txt`、`size.txt`、`project-list.*`、`issue-type-json.*`、`priority-json.*`、`b3-view.*`、`c1-*`・`c2-*`・`c3-*`、`pane.txt`、`source.txt`、`record.md`。`record.md` に、作った課題キー（B3、C1、C2）と件数、各ケースの期待と観測、429 の有無、BLOCKED と未確認の範囲を書く。

### 注意

- `see` が NG になると、その後の `hc` は何も送らない。B の途中で NG になったら C へ進まず、原因を直して新しい run で最初から行う（前の run で作った課題の件数も record に書く）。
- 書込みが失敗か結果不明なら、再送せずに止まり、一覧で確かめる。
- 総数の比較は、実行中に他の人が課題を作ると合わない。そのときは `"$BL" issue list -p "$P" --status all --limit 100 --json` の件名に `$TAG` を含む課題が 3 件であることで見る。
- 自動テストが担う保証（`src/tui/state.rs` の `create_options_resolve_workdir_defaults_by_exact_name`）: 片方だけ設定があるときにもう片方だけを補う、優先度の名前の誤りを補わない、種別の一覧が空か優先度に ID 3 がなければその項目は空。フラグが設定より優先されることは Work Item #4 の節の M2。`bl-cli` が優先度を補うときに優先度の一覧を取得しないことは、画面と出力では観測できないので `src/bin/bl-cli.rs` の `run_create` のコードで見る。

## Work Item #124: フォームのどの項目からでも `Opt+E` で本文の editor を開く

- 担当: O1〜O5 は Agent（Worker が実行し、Root が自分で再実行して照合する）。V はユーザー。`hc keys` の `alt+e` は端末の Option の設定を通らないので、V の代わりにならない。
- 入口: `bl`（`target/debug/bl`）を herdr-app の pane の中のシェルで 100×25 で起動する。profile は SKILL.md の前提の `PROF`（`make-env.sh "$PROF"`。隔離設定の中では `default`）。
- 前提: Work Item #10 の節と同じ（`HC_TERMINAL_ID`、`herdr-app`、`hc`、`nvim`、API key。なければ BLOCKED。tmux で代用しない）。先頭のプロジェクトの完了でない課題に、本文の1行目が短い（60 文字以下の）ものがある（なければ O4・O5 は BLOCKED）。
- 書込み: なし（確認画面へ進まない。`y` を押すのは破棄の確認だけ）。

### 準備

SKILL.md 手順 1・2、Work Item #6 の節の「準備」のうち `S`・`R`・`BLT` の定義と pane の作成と FIFO での key の受渡し、Work Item #99 の節の「準備」の関数 `mark`・`see`・`lacks` の定義、Work Item #102 の節の「準備」の関数 `ok` と `quit` の定義を行う。pane のシェルの設定は、Work Item #10 の節の「準備」の最後の行（XDG の 4 つを `$T` の下へ向ける）を使う。続けて:

```sh
jq '. + {editor: ["nvim"]}' "$T/xdg/backlog/config.json" > "$T/c.json" && mv "$T/c.json" "$T/xdg/backlog/config.json"
$R "$EV" project-list "$BL" project list --json
P=$(jq -r '.items[0].projectKey // empty' "$EV/project-list.stdout")
mkdir -p "$T/data" "$T/state" "$T/cache" "$T/work/.backlog"; jq -n --arg p "$P" '{project:$p}' > "$T/work/.backlog/settings.json"
$R "$EV" issue-list "$BL" issue list -p "$P" --status all --limit 100 --json
# U: 本文の1行目が短い課題。UI は bl の一覧（完了以外）での位置、UL は本文の1行目
UJ=$(jq -c '[.items[] | select(.status.id!=4)] | to_entries | map({i: .key, k: .value.issueKey, l: ((.value.description // "") | split("\n")[0] // "" | rtrimstr("\r"))})
  | map(select(.l | test("^[^\\s\\p{Cc}][^\\p{Cc}]{0,59}$")))[0] // empty' "$EV/issue-list.stdout")
U=$(printf '%s' "$UJ" | jq -r .k); UI=$(printf '%s' "$UJ" | jq -r .i); UL=$(printf '%s' "$UJ" | jq -r .l)
[ -n "$P" ] && [ -n "$U" ] || echo BLOCKED
echo "P=$P U=$U UI=$UI UL=$UL" | tee "$EV/data.txt"
hc send "$TT" "clear; stty size"; sleep 1; "$S" "$EV" size "$TT"     # 元の大きさ。後で戻すので record に書く
[ "$(hc get "$TT" | jq .cols)" -ge 100 ] || { HA do pane.zoom --pane "$PANE"; sleep 1; }   # 100 桁未満なら自分の pane だけを広げる
hc get "$TT" | jq -c '{cols, rows}' | tee "$EV/size.txt"             # cols が 100 未満か rows が 25 未満なら BLOCKED
```

### O. 操作

```sh
hc send "$TT" "clear; cd $T/work && stty rows 25 cols 100 && $BLT"; see o0-list "課題 $P  ページ 1/" "?ヘルプ"
# O1: 件名に文字を入れて alt+e（hc send は Enter で確認画面へ進むので、1文字ずつ送る）
hc keys "$TT" c; see o1-form "課題の作成 $P" "[x] "
hc keys "$TT" w i 1 2 4 alt+e; see o1-nvim "bl-body-"
# O2: 書いて保存して終了
hc keys "$TT" i b o d y esc; hc keys "$TT" shift+z shift+z
see o2-body "課題の作成 $P" "件名* (T): wi124 " "本文 (E): 1行 body" " e editor で編集"
# O3: 件名へ戻り、最下行を見る
hc keys "$TT" shift+t; see o3-summary " 文字を入力  Tab/Shift+Tab 項目  Opt+E 本文を編集  Enter 確認へ  Esc 取消  Ctrl+C 終了" "件名* (T): wi124 "
# O4: 破棄し、U の更新のフォームで値が届いたらすぐ alt+e
hc keys "$TT" esc; see o4-discard "入力を破棄しますか？"
hc keys "$TT" y; see o4-list "課題 $P  ページ 1/" "?ヘルプ"; lacks o4-list "課題の作成 $P"
i=0; while [ "$i" -lt "$UI" ]; do hc keys "$TT" down; i=$((i+1)); done
hc keys "$TT" u; see o4-form "課題の更新 $U" "行 $UL" " 文字を入力"
hc keys "$TT" alt+e; see o4-nvim "bl-body-" "$UL"
# O5: 変えずに閉じて Esc
hc keys "$TT" shift+z shift+z; see o5-form "課題の更新 $U" "行 $UL" " e editor で編集"
hc keys "$TT" esc; see o5-closed "課題 $P  ページ 1/" "?ヘルプ"; lacks o5-closed "入力を破棄しますか？"; lacks o5-closed "課題の更新 $U"
quit o6-quit
ok nvim-isolated test -d "$T/state/nvim"
grep -c '^NG' "$EV/checks.txt"   # 0
```

| ケース | 確かめること |
| --- | --- |
| O1 | 件名の入力中の `alt+e` で nvim が本文の一時ファイルを開く |
| O2 | 保存して終了すると本文の項目に戻り、書いた本文が出る。件名は入れたまま（`e` が入らない） |
| O3 | 件名の最下行に `Opt+E 本文を編集` が出て、`Ctrl+C 終了` まで切れない |
| O4 | 更新のフォームの件名から、課題の今の本文が nvim に出る |
| O5 | 変えずに閉じた後の `Esc` は、破棄の確認なしで閉じる |
| V（ユーザー） | 自分の端末で `c` と `u` を開き、実際の `Opt+E`（Ghostty の `macos-option-as-alt = left` では左の Option）で editor が開く |

`checks.txt` は 16 行で全部 `ok`。

### 後始末

`hc send "$TT" "stty rows <元の行> cols <元の桁>"` の後、Work Item #6 の節の後始末（自分の `$PANE` だけを閉じる）。続けて SKILL.md 手順 4、手順 5。

### 証拠と注意

- `*.screen`、`checks.txt`、`data.txt`、`size.txt`、`project-list.*`、`issue-list.*`、`pane.txt`、`source.txt`、`record.md`（各ケースの期待と観測、元の大きさ、V の未確認）。
- `see` が NG になると、その後の `hc` は何も送らない。原因を直して新しい run で最初から行う。
- 自動テストが担う保証（`src/tui/state.rs`）: 期限日・候補・添付の項目から開くことと、作成の候補が届く前（`alt_e_opens_the_body_editor_from_any_field`）、受け付けない場面（`alt_e_is_ignored_while_awaiting_values_typing_a_path_or_confirming`）、件名の `Ctrl+E`（`ctrl_e_in_the_summary_moves_the_cursor_to_the_end`）。

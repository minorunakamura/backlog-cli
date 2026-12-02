# Feature Map

手順と期待結果だけを書く。今回の観測結果と成否は `.pi/verification-evidence/<run>/record.md` に書き、この Map を成功の履歴として使わない。

- 初期対象: `bl-cli` の一覧（受入の観点 #1）と、key の未設定などの設定エラー（観点 #5 の一部）。
- 対象外（まだ節がない）: `user list`、課題とコメントの操作、TUI `bl`、配布物。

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

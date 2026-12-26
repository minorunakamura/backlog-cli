---
name: verify-project
description: backlog-cli（Backlog の TUI `bl` と非対話 CLI `bl-cli`）の実動作を、実 Backlog の開発用スペースと隔離した設定で確かめる手順。Feature Map から今回の対象機能の節を選んで実行し、証拠を残す。bl-cli の一覧や設定エラー、課題とコメントの書込み、TUI の起動・課題一覧・端末の復元（herdr の pane で操作）など、機能を足した・変えたときの受入確認に使う。
---

# backlog-cli の実動作確認

[Feature Map](references/feature-map.md) から、今回の依頼に関係する節だけを選んで実行する。Map にない機能や、実行しなかった節を検証済みと扱わない。全節の実行や製品の変更を、この Skill は許可しない。

このファイルの相対パスは Skill の配置（`.pi/skills/verify-project/`）基準、コマンドは repository の root を cwd とする。

## 保証の対象と対象外

- 対象: Feature Map に節がある機能を、利用者の入口（`bl-cli` と `bl` の実行ファイル。`bl` は herdr の pane の中で操作する）から実 Backlog に対して操作した結果。
- 対象外: 通常の自動テストと正式チェック（`cargo fmt` / `clippy` / `test`）の代わり、Root・ユーザーの最終受入、Map にない機能。

## 前提

- `jq` と Rust（`rust-toolchain.toml` の版）がある。
- 利用者の共通設定（`$XDG_CONFIG_HOME/backlog/config.json`、未設定なら `~/.config/backlog/config.json`）に、検証に使う profile がある。
- 検証に使う profile の名前を決める（以下 `PROF`。手順 2 の `make-env.sh` にも同じ名前を渡す）。API key の渡し方は、その profile の `apiKeyEnv` で決まる。どちらも、key が得られなければ BLOCKED で止まる（代わりの key を探さない）。
  - 環境変数の名前: その環境変数が、Pi を起動したシェルにある。
  - `op://` で始まる 1Password の参照: 1Password CLI（`op`）があり、手順 2 の `op read` をユーザーが承認できる。隔離設定では環境変数の名前 `BL_VERIFY_API_KEY` に置き換わる（コマンドごとに承認を求めず、script からも key を読めるようにするため）。
- TUI `bl` の節は、Pi が Herdr の desktop app の pane の中で動いている（`HC_TERMINAL_ID` が空でない）ことを前提とする。なければ BLOCKED で止まる（tmux で代用しない）。手順は Map の節に書く。
- 実 Backlog は開発用スペース、または節が「有料プランのスペース」と明記したときはその profile のスペースを使う（profile の名前は書かず、実行時に `PROF` で渡す。手順 2 の `make-env.sh "$PROF"`）。読取り以外の操作は、その節に明記がある場合だけ行う。大量の要求や意図的な障害を起こさない。

## 機密と公開

この repository は public。次を Skill・Map・証拠・報告に書かない: API key、スペース URL、課題へのリンク。接続先は profile 名で指す。プロジェクトキーや検証用の課題のキーなどの識別子は証拠（git 管理外）には残してよいが、この Skill と Map には書かない（実行時に取得した値を変数で使う）。

## 手順

### 1. 版の記録と build

```sh
RUN=$(date +%Y%m%d-%H%M%S)-<節の短い名前>
EV=$PWD/.pi/verification-evidence/$RUN
mkdir -p "$EV"
{ echo "head: $(git rev-parse --short HEAD)"; echo "dirty:"; git status --short; } > "$EV/source.txt"
cargo build --locked
BL=$PWD/target/debug/bl-cli
```

使用可能の確認: `"$BL" --version` が終了コード 0 で版を出すこと。

### 2. 隔離した設定を作る

```sh
PROF=default   # 前提の profile 名
REF=$(jq -r --arg p "$PROF" '.profiles[$p].apiKeyEnv // empty' "${XDG_CONFIG_HOME:-$HOME/.config}/backlog/config.json")   # 利用者の設定から読む
T=$(.pi/skills/verify-project/scripts/make-env.sh "$PROF")
case $REF in
  op://*) BL_VERIFY_API_KEY=$(op read --no-newline "$REF") && export BL_VERIFY_API_KEY ;;   # 1Password の承認はユーザー
esac
export XDG_CONFIG_HOME=$T/xdg
export XDG_STATE_HOME=$T/state   # bl の状態ファイル（最後のプロジェクト）を利用者の ~/.local/state/backlog/ に書かない
hc() { env -u XDG_STATE_HOME hc "$@"; }   # hc は XDG_STATE_HOME の下に socket を探すので、外して呼ぶ
K=$(jq -r .profiles.default.apiKeyEnv "$XDG_CONFIG_HOME/backlog/config.json")   # API key の環境変数名（値ではない）
[ -n "$(printenv "$K")" ] && echo set   # set が出なければ BLOCKED
```

- API key の値は、表示もコマンド行への埋め込みもしない（`echo`、`set -x` を使わない）。`op read` が承認されない、失敗する、空になるときは BLOCKED で止まる。key はこのシェルとその子だけにあるので、以降の手順は同じシェルで続ける（別のシェルで続けると承認からやり直しになる）。

- `make-env.sh` は一時ディレクトリを作り、利用者の共通設定から指定 profile だけを読み取って `$T/xdg/backlog/config.json` の `default` に写す（`op://` の `apiKeyEnv` は `BL_VERIFY_API_KEY` に置き換える）。利用者の設定は変更しない。`$T/work` は作業ディレクトリの設定を置く場所。
- 作業ディレクトリの設定が要る操作は `$T/work/.backlog/settings.json` を置き、`cd "$T/work"` してから実行する。repository の root に `.backlog/` を置かない。
- `hc`（herdr-core）は `XDG_STATE_HOME` の下に自分の socket を探す。`XDG_STATE_HOME` を隔離した後は、上の関数 `hc` で外して呼ぶ（`scripts/screen.sh` も外して呼ぶ）。`herdr-app` は `XDG_CONFIG_HOME` を外す `HA`（Map の Work Item #6 の節）で呼ぶ。
- 設定エラーを確かめる節では、`$T` の下に別の `XDG_CONFIG_HOME` を作って壊した設定を置く。`$T/xdg` の正しい設定は他の節のために残す。

### 3. 操作と観測

各操作は `scripts/run-case.sh` で実行し、コマンド・終了コード・標準出力・標準エラーを `$EV` に残す。

```sh
.pi/skills/verify-project/scripts/run-case.sh "$EV" <ケース名> <コマンド> [引数...]
```

API key を子プロセスだけから外すときは `env -u "$K" "$BL" ...`、空にするときは `env "$K=" "$BL" ...` を使う（`$K` は手順 2 で隔離設定から得た環境変数名）。シェルの環境は変えない。

期待結果と観測方法は Map の節に従う。終了コードは `<ケース名>.exit`、JSON は `jq` で形を確かめる。失敗したら、`"$BL" --version` と `$XDG_CONFIG_HOME` の設定を確かめてから再実行する。

### 4. 証拠と実行記録

- 保存先は `.pi/verification-evidence/<run>/`（git 管理外）。run ごとに新しいディレクトリにする。
- `run-case.sh` の出力に加えて、`$EV/record.md` に次を書く: 対象の節、版と dirty（`source.txt`）、前提の確認結果、各ケースの期待と観測、成否、未確認の範囲。
- 保存前に、出力に API key とスペース URL が含まれないことを確かめる。例: `printenv "$K" | grep -rlFf - "$EV"`（値は `printenv` から pipe で渡し、表示もコマンド行にも出さない）と、スペース URL の host での `grep -rl` が何も出さないこと（host は `jq -r .profiles.default.spaceUrl "$XDG_CONFIG_HOME/backlog/config.json"` から得て、表示しない）。含まれたら、そのファイルの該当部分を伏せる。
- 古い run の成功を、今回の結果として使わない。

### 5. 後始末

```sh
unset XDG_CONFIG_HOME XDG_STATE_HOME BL_VERIFY_API_KEY
rm -rf "$T"
```

- 消すのは自分が作った `$T` だけ。証拠（`$EV`）は消さない。
- 後始末の後に `ls "$EV"` と `cat "$EV/record.md"` で証拠が読めることを確かめる。

## 再利用

Pi をこの repository で起動し（project trust を確認）、`/skill:verify-project <対象の節>` で呼ぶか、このファイルを明示的に読む。Skill を足したり変えたりした後は、新しいセッションを起動するか `/reload` する。機能を足す Work Item は、その機能の節を Map に足し、その節だけ実行する。

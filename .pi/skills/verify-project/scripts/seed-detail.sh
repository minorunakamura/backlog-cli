#!/bin/sh
# TUI の課題の詳細の確認（Work Item #7 の節）に使う検証用の課題を、開発用スペースに冪等に1件用意する。
# 件名は "[bl-verify] blverifydetail D1 <CSI>31m"。本文は Markdown の見出し、リスト、表、コードブロック、日本語、
# 制御文字を含む長い本文（スクロールの確認用）。
# 制御文字は U+009B（8bit の CSI）を使う。Backlog は保存時に ESC などの C0 の制御文字と DEL を落とし、
# U+0085、U+009B などの C1 の制御文字は残す（2026-12-02 に確認）。件名と本文は端末に出さない。
# プロジェクトの新しい100件から件名が "[bl-verify] blverifydetail D1" で始まる課題を探す。なければ作り、
# 件名か本文が期待と違えば `bl-cli issue update` で直す。種別と優先度はそれぞれの一覧の1番目。
# 接続先は $XDG_CONFIG_HOME（隔離設定）の default profile。
# 使い方: seed-detail.sh <bl-cli> <プロジェクトキー>
# 出力: "<課題キー> <created|updated|unchanged>"
set -eu
bl=$1 project=$2
: "${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}"
csi=$(printf '\302\233')
prefix="[bl-verify] blverifydetail D1"
summary="$prefix ${csi}31m"
body=$(mktemp -t bl-detail-body)
trap 'rm -f "$body"' EXIT
{
  printf '## 概要\n\n検証用の課題です。**太字**と `インラインのコード` を含みます。\n\n'
  printf '### リスト\n\n- 項目その1\n- 項目その2\n  - 入れ子の項目\n\n1. 番号つき\n2. 二番目\n\n'
  printf '### 表\n\n| 名前 | 状態 | 備考 |\n| --- | --- | --- |\n| 日本語の名前 | 未対応 | 長めの説明の文章がここに入ります |\n| ascii | done | short |\n\n'
  printf '### コード\n\n```rust\nfn main() {\n\tprintln!("こんにちは");\n}\n```\n\n'
  printf '### 制御文字\n\nここに CSI があります: %s2J 終わり\n\n' "$csi"
  printf '### 長い本文\n\n'
  i=1
  while [ "$i" -le 40 ]; do
    printf -- '- スクロール確認の行 %02d\n' "$i"
    i=$((i + 1))
  done
  printf '\n最後の行です。\n'
} > "$body"
# 件名のキーワード検索は作成直後に出ないことがあるので、新しい100件から件名の接頭辞で探す。
issue=$("$bl" issue list -p "$project" --status all --limit 100 --json |
  jq -c --arg p "$prefix" '[.items[] | select(.summary | startswith($p))] | sort_by(.id) | .[0]')
if [ "$issue" = null ]; then
  issue_type=$("$bl" issue-type list -p "$project" --json | jq -e '.items[0].id')
  priority=$("$bl" priority list --json | jq -e '.items[0].id')
  key=$("$bl" issue create -p "$project" --title "$summary" --body-file "$body" \
    --issue-type-id "$issue_type" --priority-id "$priority" --json | jq -r .issueKey)
  echo "$key created"
  exit 0
fi
key=$(printf '%s\n' "$issue" | jq -r .issueKey)
# 期待と比べる（本文は末尾の改行を含めて完全一致）。
same=$(printf '%s\n' "$issue" | jq --arg s "$summary" --rawfile b "$body" '.summary == $s and .description == $b')
if [ "$same" = true ]; then
  echo "$key unchanged"
else
  "$bl" issue update "$key" --title "$summary" --body-file "$body" --json > /dev/null
  echo "$key updated"
fi

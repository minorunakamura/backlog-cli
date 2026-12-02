#!/bin/sh
# TUI の課題一覧のページ移動の確認（Work Item #6 の節）に要る課題数（既定 21 = 2ページ目に1件）を、開発用スペースに用意する。
# プロジェクトの課題の総数（状態の条件なし）が足りないときだけ、足りない件数を `bl-cli issue create` で作る。
# 件名は "[bl-verify] blverifypages <日時>-<連番>"。種別と優先度はそれぞれの一覧の1番目。足りていれば何も作らない。
# 接続先は $XDG_CONFIG_HOME（隔離設定）の default profile。課題の検索 API の回数の制限があるので、作成の間を2秒あける。
# 使い方: seed-pages.sh <bl-cli> <プロジェクトキー> [必要な件数]
# 出力: "total <作成前の件数> created <作った件数>"
set -eu
bl=$1 project=$2 need=${3:-21}
: "${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}"
total=$("$bl" issue list -p "$project" --status all --limit 1 --json | jq -e .total)
# jq 1.6 の -e は入力が空でも 0 で終わるので、数値かどうかも確かめる。
case $total in ''|*[!0-9]*) echo "total が数値ではありません: $total" >&2; exit 1 ;; esac
missing=$((need - total))
created=0
if [ "$missing" -gt 0 ]; then
  issue_type=$("$bl" issue-type list -p "$project" --json | jq -e '.items[0].id')
  priority=$("$bl" priority list --json | jq -e '.items[0].id')
  for id in "$issue_type" "$priority"; do
    case $id in ''|*[!0-9]*) echo "種別か優先度の ID が数値ではありません: '$issue_type' '$priority'" >&2; exit 1 ;; esac
  done
  stamp=$(date +%Y%m%d-%H%M%S)
  while [ "$created" -lt "$missing" ]; do
    created=$((created + 1))
    "$bl" issue create -p "$project" --title "[bl-verify] blverifypages $stamp-$created" \
      --issue-type-id "$issue_type" --priority-id "$priority" --json > /dev/null
    sleep 2
  done
fi
echo "total $total created $created"

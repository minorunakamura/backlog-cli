#!/bin/sh
# TUI のコメントと変更履歴の確認（Work Item #8 の節）に使う検証用の課題を、開発用スペースに冪等に1件用意する。
# 件名は "[bl-verify] blverifycomments C1"。作成時の本文は長い本文の版1（2000行）。
# コメントは古い順に次の24件（1件 = 1回の書込み）:
#   1〜20: 本文だけ（"wi8 本文だけ #01 最古のコメント"、"wi8 本文だけ #02" …）
#   21: 変更履歴だけ（状態を状態一覧の2番目へ。本文なし）
#   22: 変更履歴だけ（期限日を 2026-12-31 に。`issue update --due-date`。項目名は limitDate）
#   23: 本文と変更履歴の両方（"wi8 本文と状態の変更"、状態を状態一覧の1番目へ。`comment add` の1回）
#   24: 本文の変更（`issue update --body-file` で長い本文の版2へ。項目名は description）
# 新しい100件から件名の接頭辞で課題を探し、なければ作る。すでにあるコメントの件数 n を数え、n+1 番目以降の手順だけを行う
# （この課題に他のコメントを足さないこと）。種別と優先度はそれぞれの一覧の1番目。
# 接続先は $XDG_CONFIG_HOME（隔離設定）の default profile。書込みの間を1秒あける。
# 使い方: seed-comments.sh <bl-cli> <プロジェクトキー> <長い本文の版1の出力先> <版2の出力先>
# 出力: "<課題キー> <created|existing> before <作業前のコメント数> added <足した数>"
set -eu
bl=$1 project=$2 v1=$3 v2=$4
: "${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}"
prefix="[bl-verify] blverifycomments C1"
steps=24

# 長い本文。版2は10行に1行を書き換え、末尾に50行を足す。
awk 'BEGIN { for (i = 1; i <= 2000; i++) printf "行 %04d: 長い本文の差分の確認に使う行です。ASCII text and 日本語.\n", i }' > "$v1"
awk 'BEGIN {
  for (i = 1; i <= 2000; i++) {
    if (i % 10 == 0) printf "行 %04d: 版2で書き換えた行です。\n", i
    else printf "行 %04d: 長い本文の差分の確認に使う行です。ASCII text and 日本語.\n", i
  }
  for (i = 1; i <= 50; i++) printf "追加した行 %02d\n", i
}' > "$v2"

issue=$("$bl" issue list -p "$project" --status all --limit 100 --json |
  jq -c --arg p "$prefix" '[.items[] | select(.summary | startswith($p))] | sort_by(.id) | .[0]')
if [ "$issue" = null ]; then
  issue_type=$("$bl" issue-type list -p "$project" --json | jq -e '.items[0].id')
  priority=$("$bl" priority list --json | jq -e '.items[0].id')
  key=$("$bl" issue create -p "$project" --title "$prefix" --body-file "$v1" \
    --issue-type-id "$issue_type" --priority-id "$priority" --json | jq -r .issueKey)
  how=created
else
  key=$(printf '%s\n' "$issue" | jq -r .issueKey)
  how=existing
fi
before=$("$bl" issue comment list "$key" --order asc --limit 100 --json | jq -e '.items | length')
case $before in ''|*[!0-9]*) echo "コメント数が数値ではありません: $before" >&2; exit 1 ;; esac
statuses=$("$bl" status list -p "$project" --json)
st1=$(printf '%s\n' "$statuses" | jq -e '.items[0].id')
st2=$(printf '%s\n' "$statuses" | jq -e '.items[1].id')

step=$((before + 1))
while [ "$step" -le "$steps" ]; do
  if [ "$step" -le 20 ]; then
    label=$(printf 'wi8 本文だけ #%02d' "$step")
    [ "$step" -eq 1 ] && label="$label 最古のコメント"
    "$bl" issue comment add "$key" --body "$label" --json > /dev/null
  else
    case $step in
      21) "$bl" issue comment add "$key" --status-id "$st2" --json > /dev/null ;;
      22) "$bl" issue update "$key" --due-date 2026-12-31 --json > /dev/null ;;
      23) "$bl" issue comment add "$key" --body "wi8 本文と状態の変更" --status-id "$st1" --json > /dev/null ;;
      24) "$bl" issue update "$key" --body-file "$v2" --json > /dev/null ;;
    esac
  fi
  step=$((step + 1))
  sleep 1
done
added=$((steps - before))
[ "$added" -lt 0 ] && added=0
echo "$key $how before $before added $added"

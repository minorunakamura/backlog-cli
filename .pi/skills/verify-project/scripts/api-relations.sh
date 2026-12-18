#!/bin/sh
# bl-cli にない、子の一覧と関連課題の一覧の読み取り（Work Item #84 以降の節）。GET だけ。
# 接続先は $XDG_CONFIG_HOME（隔離設定）の default profile。API key とスペース URL は curl の設定として
# 標準入力（-K -）で渡し、argv と出力に出さない。出力はユーザー情報を含まない項目だけ。
# 課題の行は {issueKey, keyId, id, statusId, dueDate, parentIssueId, childIssueSummary}。
# 使い方:
#   api-relations.sh children <親の課題 ID>...    子の一覧（parentIssueId[]、sort=dueDate&order=asc、
#                                                expand[]=childIssueSummary、count=100。bl の詳細の要求と同じ）
#   api-relations.sh related <課題キー>           関連課題の一覧（API の順）
set -eu
: "${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}"
config="$XDG_CONFIG_HOME/backlog/config.json"
env_name=$(jq -r .profiles.default.apiKeyEnv "$config")
space=$(jq -r '.profiles.default.spaceUrl | sub("/+$"; "")' "$config")
row='{issueKey, keyId, id, statusId: .status.id, dueDate, parentIssueId, childIssueSummary}'
mode=${1:-}
[ "$#" -gt 0 ] && shift
case "$mode" in
  children)
    [ "$#" -gt 0 ] || { echo "親の課題 ID がありません" >&2; exit 2; }
    query=
    for id in "$@"; do
      case "$id" in *[!0-9]* | '') echo "ID は数字: $id" >&2; exit 2 ;; esac
      query="${query}parentIssueId%5B%5D=$id&"
    done
    path="issues?${query}sort=dueDate&order=asc&expand%5B%5D=childIssueSummary&count=100"
    ;;
  related)
    [ "$#" -eq 1 ] || { echo "課題を 1 つ指定してください" >&2; exit 2; }
    case "$1" in *[!A-Za-z0-9_-]* | '') echo "課題キーの形ではありません: $1" >&2; exit 2 ;; esac
    path="issues/$1/relatedIssues"
    ;;
  *)
    echo "使い方: api-relations.sh children <id>... | related <key>" >&2
    exit 2
    ;;
esac
# 値は printenv から渡し、コマンド行に出さない。失敗したら API のエラーの message だけを標準エラーに出す。
if ! response=$({
  printf 'url = "%s/api/v2/%s"\n' "$space" "$path"
  printf 'header = "Backlog-API-Key: %s"\n' "$(printenv "$env_name")"
} | curl -K - -sS --fail-with-body -X GET); then
  printf '%s' "$response" | jq -r '.errors[]?.message' >&2
  exit 1
fi
printf '%s' "$response" | jq -c "[.[] | $row]"

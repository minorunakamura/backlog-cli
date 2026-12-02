#!/bin/sh
# 課題の検索の確認に使う3件の検証用課題を、開発用スペースに冪等に用意する（Work Item #3 の節）。
# 件名は "[bl-verify] blverifysearch S1" など。自分が作った課題から件名の完全一致で既存の課題を探して再利用する
# （作成直後はキーワード検索に出ないことがあるので、キーワード検索では探さない）。
# 期待の状態・担当者・マイルストーンとずれていれば、その課題だけを PATCH で直す。毎回は作らない。
#   S1: 状態 = 状態一覧の1番目、担当者 = 自分、マイルストーン = [A]
#   S2: 状態 = 状態一覧の2番目、担当者 = なし、マイルストーン = [B]
#   S3: 状態 = 状態一覧の2番目、担当者 = 自分、マイルストーン = [A, B]
# A と B はマイルストーン一覧の1番目と2番目。新規作成の種別と優先度は、それぞれの一覧の1番目。
# 接続先と API key は $XDG_CONFIG_HOME/backlog/config.json の default profile（隔離設定）から読む。key は表示しない。
# 製品の書込みが未実装のため curl で API を直接呼ぶ。
# 使い方: seed-search.sh <プロジェクトキー>
# 出力: 1件1行で "<S1|S2|S3> <課題キー> <created|updated|unchanged>"
set -eu
project=$1
cfg="${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}/backlog/config.json"
base="$(jq -r .profiles.default.spaceUrl "$cfg" | sed 's:/*$::')/api/v2"
key_env=$(jq -r .profiles.default.apiKeyEnv "$cfg")
[ -n "$(printenv "$key_env")" ] || { echo "API key の環境変数がありません" >&2; exit 1; }

# api <METHOD> <path> [curl の引数...]。key は標準入力からヘッダーとして渡し、コマンド行に出さない。
api() {
  method=$1 path=$2
  shift 2
  printf 'Backlog-API-Key: %s\n' "$(printenv "$key_env")" |
    curl -s --fail-with-body -X "$method" -H @- "$@" "$base$path" ||
    { echo "Backlog API の呼び出しに失敗しました: $method $path" >&2; exit 1; }
}

project_id=$(api GET "/projects/$project" | jq '.id')
myself=$(api GET /users/myself | jq '.id')
statuses=$(api GET "/projects/$project/statuses")
versions=$(api GET "/projects/$project/versions")
[ "$(printf '%s\n' "$statuses" | jq length)" -ge 2 ] || { echo "状態が2つ未満です" >&2; exit 1; }
[ "$(printf '%s\n' "$versions" | jq length)" -ge 2 ] || { echo "マイルストーンが2つ未満です" >&2; exit 1; }
st1=$(printf '%s\n' "$statuses" | jq '.[0].id')
st2=$(printf '%s\n' "$statuses" | jq '.[1].id')
ma=$(printf '%s\n' "$versions" | jq '.[0].id')
mb=$(printf '%s\n' "$versions" | jq '.[1].id')

# shortcut: 自分が作った新しい100件だけから探す。検証用の課題が100件を超えたら offset で全件をたどる
existing=$(api GET "/issues?projectId%5B%5D=$project_id&createdUserId%5B%5D=$myself&sort=created&order=desc&count=100")

# seed <名前> <状態ID> <担当者ID か空> <マイルストーンID（空白区切り）>
seed() {
  name=$1 status=$2 assignee=$3 milestones=$4
  summary="[bl-verify] blverifysearch $name"
  issue=$(printf '%s\n' "$existing" | jq -c --arg s "$summary" '[.[] | select(.summary == $s)] | sort_by(.id) | .[0]')
  milestone_args=""
  for m in $milestones; do milestone_args="$milestone_args --data-urlencode milestoneId[]=$m"; done
  result=unchanged
  if [ "$issue" = null ]; then
    issue_type=$(api GET "/projects/$project/issueTypes" | jq '.[0].id')
    priority=$(api GET /priorities | jq '.[0].id')
    assignee_arg=""
    [ -z "$assignee" ] || assignee_arg="--data-urlencode assigneeId=$assignee"
    # shellcheck disable=SC2086
    issue=$(api POST /issues --data-urlencode "projectId=$project_id" --data-urlencode "summary=$summary" \
      --data-urlencode "issueTypeId=$issue_type" --data-urlencode "priorityId=$priority" \
      $assignee_arg $milestone_args | jq -c .)
    result=created
  fi
  want=$(jq -cn --argjson s "$status" --arg a "$assignee" --arg m "$milestones" \
    '{s: $s, a: (if $a == "" then null else ($a | tonumber) end), m: ($m | split(" ") | map(select(. != "") | tonumber) | sort)}')
  have=$(printf '%s\n' "$issue" | jq -c '{s: .status.id, a: .assignee.id, m: ([.milestone[].id] | sort)}')
  issue_key=$(printf '%s\n' "$issue" | jq -r .issueKey)
  if [ "$want" != "$have" ]; then
    # shellcheck disable=SC2086
    api PATCH "/issues/$issue_key" --data-urlencode "statusId=$status" \
      --data-urlencode "assigneeId=$assignee" $milestone_args > /dev/null
    [ "$result" = created ] || result=updated
  fi
  echo "$name $issue_key $result"
}

seed S1 "$st1" "$myself" "$ma"
seed S2 "$st2" "" "$mb"
seed S3 "$st2" "$myself" "$ma $mb"

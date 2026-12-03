#!/bin/sh
# bl-cli で変えられない課題の項目（カテゴリー、発生バージョン、予定時間、実績時間）の変更履歴を作るための、
# Backlog API の最小の呼出し（Work Item #31 の節）。接続先は $XDG_CONFIG_HOME（隔離設定）の default profile。
# API key とスペース URL は curl の設定として標準入力（-K -）で渡し、argv と出力に出さない。
# 使い方:
#   api-issue-extra.sh categories <プロジェクトキー>      カテゴリーの一覧（GET。各要素の id と name だけを出す）
#   api-issue-extra.sh patch <課題キー> <名前=値>...      PATCH /issues/:key。名前は categoryId[]、versionId[]、
#                                                        estimatedHours、actualHours だけ。応答は課題キーと送った4項目だけを出す
#                                                        （応答のユーザー情報を出さない）
set -eu
: "${XDG_CONFIG_HOME:?XDG_CONFIG_HOME を隔離設定に向けてください}"
config="$XDG_CONFIG_HOME/backlog/config.json"
env_name=$(jq -r .profiles.default.apiKeyEnv "$config")
space=$(jq -r '.profiles.default.spaceUrl | sub("/+$"; "")' "$config")
mode=$1 target=$2
shift 2
case "$mode" in
  categories) method=GET path="projects/$target/categories" filter='[.[] | {id, name}]' ;;
  patch)
    method=PATCH path="issues/$target"
    filter='{issueKey, category: [.category[].name], versions: [.versions[].name], estimatedHours, actualHours}'
    count=$#
    for arg in "$@"; do
      case "$arg" in
        'categoryId[]='* | 'versionId[]='* | estimatedHours=* | actualHours=*) ;;
        *) echo "許可しない項目: $arg" >&2; exit 2 ;;
      esac
      set -- "$@" --data-urlencode "$arg"
    done
    shift "$count"
    ;;
  *) echo "使い方: api-issue-extra.sh categories <project> | patch <issue> <name=value>..." >&2; exit 2 ;;
esac
set -- -sS --fail-with-body -X "$method" "$@"
# 値は printenv から渡し、コマンド行に出さない。失敗したら API のエラーの message だけを標準エラーに出す。
if ! response=$({
  printf 'url = "%s/api/v2/%s"\n' "$space" "$path"
  printf 'header = "Backlog-API-Key: %s"\n' "$(printenv "$env_name")"
} | curl -K - "$@"); then
  printf '%s' "$response" | jq -r '.errors[]?.message' >&2
  exit 1
fi
printf '%s' "$response" | jq -c "$filter"

#!/bin/sh
# 検証用の一時ディレクトリを作り、そのパスを標準出力に出す。
# 利用者の共通設定から指定 profile（既定 default）だけを読み取って <tmp>/xdg/backlog/config.json に写す。利用者の設定は変更しない。
# apiKeyEnv が 1Password の参照（op://）なら、隔離設定では環境変数の名前 BL_VERIFY_API_KEY に置き換える（値を入れる手順は SKILL.md の手順 2）。
# 使い方: T=$(.pi/skills/verify-project/scripts/make-env.sh [profile])
set -eu
profile=${1:-default}
src="${XDG_CONFIG_HOME:-$HOME/.config}/backlog/config.json"
tmp=$(mktemp -d -t bl-verify)
mkdir -p "$tmp/xdg/backlog" "$tmp/work"
jq --arg p "$profile" '{profiles: {default: .profiles[$p]}} | if .profiles.default == null then error("profile not found") else . end
  | .profiles.default.apiKeyEnv |= if startswith("op://") then "BL_VERIFY_API_KEY" else . end' \
  "$src" > "$tmp/xdg/backlog/config.json"
echo "$tmp"

#!/bin/sh
# 検証用の一時ディレクトリを作り、そのパスを標準出力に出す。
# 利用者の共通設定から指定 profile（既定 default）だけを読み取って <tmp>/xdg/backlog/config.json に写す。利用者の設定は変更しない。
# 使い方: T=$(.pi/skills/verify-project/scripts/make-env.sh [profile])
set -eu
profile=${1:-default}
src="${XDG_CONFIG_HOME:-$HOME/.config}/backlog/config.json"
tmp=$(mktemp -d -t bl-verify)
mkdir -p "$tmp/xdg/backlog" "$tmp/work"
jq --arg p "$profile" '{profiles: {default: .profiles[$p]}} | if .profiles.default == null then error("profile not found") else . end' \
  "$src" > "$tmp/xdg/backlog/config.json"
echo "$tmp"

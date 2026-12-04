#!/bin/sh
# herdr の pane の terminal の見えている画面を、証拠ディレクトリへ保存して表示する（Work Item #6 の節）。
# 使い方: screen.sh <evidence-dir> <case-name> <terminal>
# 画面のテキストを <case>.screen に保存し、標準出力にも出す。
set -eu
dir=$1 name=$2 terminal=$3
mkdir -p "$dir"
# hc は XDG_STATE_HOME の下に socket を探すので、隔離した XDG_STATE_HOME を外して呼ぶ。
env -u XDG_STATE_HOME hc read "$terminal" --lines 0 > "$dir/$name.screen"
cat "$dir/$name.screen"

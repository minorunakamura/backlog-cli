#!/bin/sh
# 1つの操作を実行し、コマンド・終了コード・標準出力・標準エラーを証拠ディレクトリへ保存する。
# 使い方: run-case.sh <evidence-dir> <case-name> <command> [args...]
# 終了コードを <case>.exit に、出力を <case>.stdout / <case>.stderr に保存し、要約を1行で出す。
set -u
dir=$1 name=$2
shift 2
mkdir -p "$dir"
printf '%s\n' "$*" > "$dir/$name.cmd"
"$@" > "$dir/$name.stdout" 2> "$dir/$name.stderr"
code=$?
echo "$code" > "$dir/$name.exit"
echo "$name exit=$code stdout_lines=$(wc -l < "$dir/$name.stdout" | tr -d ' ') stderr_lines=$(wc -l < "$dir/$name.stderr" | tr -d ' ')"

#!/bin/sh
# 画面のテキスト（screen.sh の .screen）の中の kitty graphics の画像の行を要約する（Work Item #69 の節）。
# hc read は kitty の Unicode placeholder（U+10EEEE と、画像の中の行・列・id を表す結合文字）をそのまま返す。
# 使い方: image-rows.sh <screen-file>
# 出力: placeholder を含む行ごとに「<画面の行番号> IMG cells=<個数> row=U+<1 つ目の結合文字（画像の中の行）> id=U+<3 つ目（id の上位）>」。
set -eu
perl -CSD -ne 'if (/\x{10EEEE}(\p{Mn})?(\p{Mn})?(\p{Mn})?/) { my ($r, $i) = (defined $1 ? ord($1) : 0, defined $3 ? ord($3) : 0); my $n = () = /\x{10EEEE}/g; printf "%d IMG cells=%d row=U+%04X id=U+%04X\n", $., $n, $r, $i }' "$1"

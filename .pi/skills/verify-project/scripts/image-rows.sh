#!/bin/sh
# 画面のテキスト（screen.sh の .screen）の中の kitty graphics の画像の行を要約する（Work Item #69、#111 の節）。
# hc read は kitty の Unicode placeholder（U+10EEEE と、画像の中の行・列・id を表す結合文字）をそのまま返す。
# 結合文字は画像の各行の左端のセルにだけ付くので、それを 1 つの画像の始まりとして数える。
# 使い方: image-rows.sh <screen-file>
# 出力: 画面の行の中の画像ごとに「<画面の行番号> IMG cells=<次の画像の前までの個数> row=U+<1 つ目の結合文字（画像の中の行）>
# col=<左端の画面の桁（1 から。全角は 2 桁で数える）> id=U+<3 つ目（id の上位）>」を 1 行。左から順に出す。
# 画像の左端が隠れた行は、残ったセルを row と id が U+0000 の 1 行で出す。
set -eu
perl -CSD -ne '
  my ($col, @images) = (1);
  while (/\G(\X)/g) {
    my $c = $1;
    if ($c =~ /^\x{10EEEE}(\p{Mn})?(\p{Mn})?(\p{Mn})?/) {
      push @images, [0, defined $1 ? ord($1) : 0, $col, defined $3 ? ord($3) : 0] if defined $1 || !@images;
      $images[-1][0]++;
    }
    $col += $c =~ /^[\p{EA=W}\p{EA=F}]/ ? 2 : 1;
  }
  printf "%d IMG cells=%d row=U+%04X col=%d id=U+%04X\n", $., @$_ for @images;
' "$1"

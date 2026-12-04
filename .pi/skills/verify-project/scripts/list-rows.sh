#!/bin/sh
# TUI の課題一覧の各行の期待（Work Item #37、#42 の節）。`bl-cli issue list --limit 100 --json`（1ページ 100 件）から、
# 端末の幅 <cols> での行の正規表現を作る。キーの列の幅は全件（ページ）の一番長いキーで決め、行の期待は 25 行の端末で
# 見える先頭 20 件だけを作る。列は 種別 キー 件名 担当者 状態 と、右端の2列の組 <set>
# （1 優先度 更新日、2 カテゴリー マイルストーン、3 開始日 期限日、4 登録者 登録日。省略時は 1）。
# 使い方: list-rows.sh <issue-list-json> <cols> <color|no-color> [<set>]
# 出力: 1行目 `key_width <キーの列の幅> summary_width <件名の列の幅>`、続いて 1課題1行 `<キー><TAB><ellipsis|full><TAB><grep -E の正規表現>`。
# 表示幅は東アジアの全角の主な範囲を 2 桁、他を 1 桁と数える近似（合わない文字は record に書く）。
set -eu
json=$1 cols=$2 mode=$3 set=${4:-1}
case $set in 1|2|3|4) ;; *) echo "set は 1〜4: $set" >&2; exit 2 ;; esac
jq -r --argjson cols "$cols" --arg mode "$mode" --argjson set "$set" '
  def cw: if (. >= 4352 and . <= 4447) or (. >= 11904 and . <= 42191) or (. >= 44032 and . <= 55203)
            or (. >= 63744 and . <= 64255) or (. >= 65072 and . <= 65103) or (. >= 65280 and . <= 65376)
            or (. >= 65504 and . <= 65510) or (. >= 127744 and . <= 129791) or . >= 131072
          then 2 else 1 end;
  def width: [explode[] | cw] | add // 0;
  # 先頭から n 桁に入るだけ（切れる列）。
  def cut(n): reduce explode[] as $c ({s: [], u: 0, done: false};
      if .done then . elif .u + ($c | cw) > n then .done = true else .s += [$c] | .u += ($c | cw) end)
    | .s | implode;
  # 入らなければ末尾を `…` にする（件名）。
  def ellipsis(n): if width <= n then . else
      (reduce explode[] as $c ({s: [], u: 0, done: false};
        if .done then . elif .u + ($c | cw) + 1 > n then .done = true else .s += [$c] | .u += ($c | cw) end)
      | .s | implode) + "…" end;
  def re: gsub("(?<c>[][\\\\.*^$+?(){}|/])"; "\\\(.c)");
  def badge: if $mode == "color" then cut(10) else "[\(.)]" | cut(10) end;
  # API の日時を JST の日付に。null や空は空。
  def jstdate: if (. // "") == "" then "" else
      sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601 + 32400 | strftime("%Y-%m-%d") end;
  # 右端の2列の幅（組ごと）。
  ({"1": [6, 10], "2": [10, 14], "3": [10, 10], "4": [10, 10]}[$set | tostring]) as $rw
  | [.items[:20][]] as $items
  | ($cols - 2 - 2 - 6 - 10 - 10 - 10 - $rw[0] - $rw[1]) as $ks
  | ([4, (.items[] | .issueKey | width)] | max) as $longest
  | ([$longest, $ks - 25] | min) as $kw
  | ($ks - $kw) as $sw
  | "key_width \($kw) summary_width \($sw)",
    ($items[] |
      (.summary | ellipsis($sw)) as $s
      | ({"2": "↑", "3": "→", "4": "↓"}[(.priority.id // 0) | tostring] // (.priority.name // "")) as $arrow
      | (if $set == 1 then [$arrow, (.updated | jstdate)]
         elif $set == 2 then [([.category[]?.name] | join(", ")), ([.milestone[]?.name] | join(", "))]
         elif $set == 3 then [(.startDate | jstdate), (.dueDate | jstdate)]
         else [(.createdUser.name // ""), (.created | jstdate)] end) as $right
      | [ (.issueType.name | badge | re),
          (.issueKey | cut($kw) | re),
          ($s | re),
          (if (.assignee.name // "") == "" then empty else (.assignee.name | cut(10) | re) end),
          (.status.name | badge | re),
          ($right[0] | cut($rw[0]) | if . == "" then empty else re end),
          ($right[1] | cut($rw[1]) | if . == "" then empty else re end) ] as $cells
      | "\(.issueKey)\t\(if ($s | endswith("…")) and (.summary | endswith("…") | not) then "ellipsis" else "full" end)\t\($cells | join(" +"))")
' "$json"

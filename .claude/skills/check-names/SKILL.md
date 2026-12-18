---
name: check-names
description: crates/core に型・関数・フィールド・variant を足した・名前を変えた後、コミットや PR の前に、電脳麻将の名前と照合する。レビューで名前を直すときにも使う。
---

# 名前の照合

AGENTS.md「名前」の照合の手順。名前の根拠は、電脳麻将のソースの該当行だけ。名前が電脳麻将とずれると、読む人が移植元を名前で探せなくなる。書く前に読んでも、書くうちに名前が外れていくので、書いた後に全部を比べる。

## 手順

1. **対象を挙げる。** `git diff origin/main...HEAD -- crates/core/src` から、新しく足した・変えた名前を全部書き出す。型、enum の variant、関数、メソッド、モジュール、フィールド、定数。private も含める。テスト関数は除く。main にある名前は対象外。
2. **電脳麻将のソースを用意する。** 移植元は `majiang-core` v1.4.1 と、CPU の `majiang-ai` の commit `8c7b67d`。`ghq list -p | rg 'kobalab/(majiang-core|majiang-ai)$'` で clone の場所を引く。なければ `ghq get kobalab/majiang-core`・`ghq get kobalab/majiang-ai`。`git -C <majiang-core> describe --tags` が `v1.4.1`、`git -C <majiang-ai> rev-parse --short HEAD` が `8c7b67d` であること。違えば `git -C <clone> checkout` で合わせる。
3. **対応を探す。** Rust の名前が表す役割（持つ値・する処理）に、電脳麻将が付けている名前を、役割を表す語で clone 全体（`lib/`・`test/`、majiang-ai は `legacy/`）を `rg` で引いて探す。名前の似かたでなく役割で対応づける。名前だけで探すと、役割が同じで名前が違うもの（河を持つ `he`）を見落とすため。
4. **名前ごとに1行の表を作る。** 列は `Rust の名前 | 電脳麻将の名前（ファイル:行） | 判定`。
   - 判定は、`同じ`、`ずれ`、`対応なし` のどれか。
   - 比べるのは語。表記は Rust の慣習（PascalCase・snake_case・SCREAMING_SNAKE_CASE、先頭の `_` なし）に従う。`neng_rong` に当たる `NengRong` は `同じ`。`zhenbaopai` のようにピンインを続けた語は、分けずに1語として比べる。
   - 電脳麻将の名前は、ソースの該当行を読んで書く。
   - `対応なし` は、手順3で、対応する役割が見つからなかったときだけ。
5. **ずれを直す。** `ずれ` の行は、電脳麻将の名前に直す。直せないときは、行と理由をユーザーに見せて、判断をもらう。理由は、計画書や既存コードの名前と同じ、では成り立たない。
6. **表を会話に出す。** 全行を出す。`同じ` の行も省かない。

## 終わりの条件

手順1の名前の数と、表の行数が同じ。`ずれ` の行が、直したか、ユーザーの判断が済んでいる。

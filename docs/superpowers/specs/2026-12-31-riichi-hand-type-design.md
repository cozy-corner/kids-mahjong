# リーチ中の手牌を型で区別する（issue 61）

## 目的

手牌がリーチ中かどうかは `HandBody` の `riichi: bool` だけにあり、型に出ていない。そのため、次の操作で不正な手牌が作れる。型で作れないようにする（AGENTS.md「型」）。

- リーチ中の副露（`WaitingZimo::fulou`）
- リーチ中の手出し（`AfterZimo::dapai`）
- リーチ中の、ツモ牌と違う牌の暗槓（`AfterZimo::gang`）
- 副露した手でのリーチ（`AfterZimo::dapai`・`AfterFulou::dapai` に `DiscardKind::Riichi`）
- 表記の読み込みで、リーチ中の副露直後（`m123p456s789z45*,m1111,`）

## 案

| 案 | 形 | 得るもの・代償 |
|---|---|---|
| 1 | `Hand` に、リーチ中のツモ待ちとツモ後の2状態を足す | 型を見ればリーチが分かる。手牌を読むだけの箇所も両方を受ける形に直す |
| 2（採用） | `Hand` は3状態のまま、`WaitingZimo`・`AfterZimo` の中をリーチの有無で分ける | 直すのは副露・打牌・槓を呼ぶ箇所。読むだけの箇所はほぼそのまま |
| 3 | 型は変えず、各操作に `assert!` を足す | 変更は最小。型で区別できない |

案2にする。issue の「型で区別」を満たし、直す箇所が案1より少ない。

## 形

`WaitingZimo` と `AfterZimo` から中の型を取り出し、`fulou`・`dapai`・`gang` は中の型にだけ置く。外側に残るのは、読み取り、`zimo`、候補を返す関数（リーチ中の扱いは今のまま）。

| 手牌 | 副露 | 打牌 | 槓 |
|---|---|---|---|
| ツモ待ち・リーチなし | `fulou(call)` | | |
| ツモ待ち・リーチ中 | なし | | |
| ツモ後・リーチなし | | `dapai(discard, kind)` | `gang(kan)` |
| ツモ後・リーチ中 | | 引数なし。ツモ切りだけ | 引数なし。ツモ牌の暗槓だけ。4枚なければ panic |
| 副露直後 | | `dapai(discard)`。`kind` はない | |

- 副露した手でのリーチは、`AfterZimo` のリーチなしの `dapai` が `assert!` で止める。門前かどうかは型で分けない。
- `from_notation` は、リーチ中の副露直後を `ParseError::InvalidMeld` にする。
- `HandBody` の `riichi` と `is_riichi()` は残す。値は、手牌を作る操作が型と揃える。
- 通知などで打牌を受けてリーチ中の手牌を進める箇所は、ツモ切りでなければ panic する。

## テスト

- 消す: `fulou_after_riichi_is_not_checked`、`dapai_after_riichi_may_discard_from_hand`。電脳麻将の「チェックしない」仕様の移植で、型で書けなくなる。
- 直す: `ankan_is_allowed_in_riichi` は、ツモ牌でない `m1111` を暗槓している。ツモ牌の暗槓にする。
- 足す: 副露した手でのリーチが panic すること、リーチ中の副露直後の表記が `Err` になること。

## やらないこと

- 他席の手牌 `OpenHand` の `riichi: bool`。
- 暗槓で待ちが変わらないかの確認。ルール設定によるので、`choice.rs` に置いたまま。
- リーチ宣言の聴牌の確認。同じく `choice.rs` に置いたまま。

## 合わせて直す文書

`docs/superpowers/plans/2026-12-14-game-and-cpu.md` の、手牌の操作の説明。

## 実装に任せること

中の型と取り出す関数の名前（`check-names` で確かめる）。

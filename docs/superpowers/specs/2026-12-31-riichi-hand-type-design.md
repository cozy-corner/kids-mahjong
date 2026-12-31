# 不正な手牌を型で表せないようにする（issue 61）

## 目的

リーチの有無は `HandBody` の `riichi: bool` だけにあり、副露もツモ牌も全状態で共通のデータにある。そのため、不正な手牌が値として表せる。状態ごとに持てる中身を型で決めて、表せないようにする（AGENTS.md「型」）。

## 案

| 案 | 形 | 表せてしまうもの | 代償 |
|---|---|---|---|
| 操作だけを型で分ける | 共通の `HandBody` を各型が包む | リーチと副露など、データのすべて | 変更は小さい。穴を検査で1つずつ塞ぐ |
| A（採用） | データを状態ごとの型に分け、`HandBody` は読み取りの trait にする | 下の「型で表せずに残るもの」 | 読む関数の引数の型と、`melds()` の戻り値が変わる |
| B | データを分け、読むときに `HandBody` の写しを作る | 写しがリーチとポンを同時に持てる | 読む関数はそのまま |

## 型

```rust
pub struct Menqian { concealed: Concealed, ankans: Vec<Ankan> }
pub struct Riichi  { concealed: Concealed, ankans: Vec<Ankan> }
pub struct Fulou   { concealed: Concealed, melds: OpenMelds }
pub struct Zimo<S> { hand: S, tile: Tile }

pub enum WaitingZimo { Menqian(Menqian), Fulou(Fulou), Riichi(Riichi) }
pub enum AfterZimo   { Menqian(Zimo<Menqian>), Fulou(Zimo<Fulou>), Riichi(Zimo<Riichi>) }
pub struct AfterFulou { concealed: Concealed, melds: Vec<Meld>, called: /* チーかポン */ }
```

- `OpenMelds` は、鳴いた面子を1つ以上含む副露の列。順は表記のまま。
- `AfterFulou` は、直前の副露をチーかポンとして持つ。大明槓・暗槓の直後の形は表せない。
- `riichi: bool`、`drawn: Option`、`meld_count` はなくなる。

## 遷移

```rust
Menqian::zimo(self, Tile)  -> Zimo<Menqian>
Fulou::zimo(self, Tile)    -> Zimo<Fulou>
Riichi::zimo(self, Tile)   -> Zimo<Riichi>
Menqian::fulou(self, Call) -> Hand   // チー・ポンは AfterFulou、大明槓は WaitingZimo::Fulou
Fulou::fulou(self, Call)   -> Hand

Zimo<Menqian>::dapai(self, Discard, DiscardKind) -> WaitingZimo  // Menqian か Riichi
Zimo<Menqian>::gang(self, Ankan)  -> Menqian
Zimo<Fulou>::dapai(self, Discard) -> Fulou
Zimo<Fulou>::gang(self, Kan)      -> Fulou
Zimo<Riichi>::dapai(self)         -> Riichi   // ツモ切り
Zimo<Riichi>::gang(self)          -> Riichi   // ツモ牌の暗槓

AfterFulou::dapai(self, Discard)  -> Fulou
```

`Hand` を持つ側（卓）は、`match` で中の型を取り出して遷移させる。

## 読み取り

- `HandBody` を trait にする。`xiangting`・`hule`・画面への変換などは、これを受ける。
- `melds()` は、副露の列を値で返す。
- 候補を返す関数は、`WaitingZimo`・`AfterZimo`・`AfterFulou` に残す。リーチ中の扱いは今のまま。

## 表記の読み込み

`from_notation` は、表記が当てはまる型を作る。当てはまる型がなければ `Err`。リーチ中の副露直後と、鳴いた面子のない副露直後は、ここで `Err` になる。

## 型で表せずに残るもの

非公開のフィールドと、作る関数で守る。

- 手の内の枚数と副露の数の対応、副露は4つまで
- 同じ牌は4枚まで、赤は5の枚数まで
- ツモ牌が手の内にあること
- `OpenMelds` に鳴いた面子があること（検査する型）

実行時の確認も2つ残る。通知の打牌・槓がその型にない操作のときと、リーチ中の暗槓でツモ牌が4枚ないときは、panic する。

## テスト

- 消す: `fulou_after_riichi_is_not_checked`、`dapai_after_riichi_may_discard_from_hand`。
- 直す: `ankan_is_allowed_in_riichi` を、ツモ牌の暗槓にする。
- 足す: 表記と各遷移の結果が、上の型になること。当てはまる型のない表記が `Err` になること。

## やらないこと

- 他席の手牌 `OpenHand` は変えない。`riichi: bool` と副露を持つので、リーチと副露を同時に持つ値は表せるまま。
- 暗槓で待ちが変わらないかと、リーチ宣言の聴牌の確認は、`choice.rs` に置いたまま。

## 合わせて直す文書

`docs/superpowers/plans/2026-12-14-game-and-cpu.md` の、手牌の操作の説明。

## 実装に任せること

型の名前（`check-names` で確かめる）。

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
pub struct MenqianShoupai { concealed: Concealed, ankans: Vec<Ankan> }
pub struct RiichiShoupai  { concealed: Concealed, ankans: Vec<Ankan> }
pub struct FulouShoupai   { concealed: Concealed, melds: OpenMelds }
pub struct ZimoShoupai<S> { hand: S, tile: Tile }

pub enum WaitingZimo { Menqian(MenqianShoupai), Fulou(FulouShoupai), Riichi(RiichiShoupai) }
pub enum AfterZimo {
    Menqian(ZimoShoupai<MenqianShoupai>),
    Fulou(ZimoShoupai<FulouShoupai>),
    Riichi(ZimoShoupai<RiichiShoupai>),
}
pub struct AfterFulou { concealed: Concealed, melds: Vec<Meld>, called: /* チーかポン */ }
```

- `OpenMelds` は、鳴いた面子を1つ以上含む副露の列。順は表記のまま。
- `AfterFulou` は、直前の副露をチーかポンとして持つ。大明槓・暗槓の直後の形は表せない。
- `riichi: bool`、`drawn: Option`、`meld_count` はなくなる。
- 上の型はすべて `HandBody` を実装する。3つの型から `WaitingZimo` へ、`ZimoShoupai` から `AfterZimo` へ `From` で変換できる。

## 遷移

```rust
MenqianShoupai::zimo(self, Tile) -> ZimoShoupai<MenqianShoupai>   // Fulou・Riichi も同じ形
MenqianShoupai::fulou(self, Call) -> Hand   // チー・ポンは AfterFulou、大明槓は WaitingZimo::Fulou
FulouShoupai::fulou(self, Call) -> Hand

ZimoShoupai<MenqianShoupai>::dapai(self, Discard, DiscardKind) -> WaitingZimo  // Menqian か Riichi
ZimoShoupai<MenqianShoupai>::gang(self, Ankan) -> MenqianShoupai
ZimoShoupai<FulouShoupai>::dapai(self, Discard) -> FulouShoupai
ZimoShoupai<FulouShoupai>::gang(self, Kan) -> FulouShoupai
ZimoShoupai<RiichiShoupai>::dapai(self) -> RiichiShoupai   // ツモ切り
ZimoShoupai<RiichiShoupai>::gang(self) -> RiichiShoupai    // ツモ牌の暗槓

AfterFulou::dapai(self, Discard) -> FulouShoupai
```

外側の型に残るのは、`WaitingZimo::new`・`zimo`・`get_chi_mianzi`・`get_peng_mianzi`・`get_daiminkan_mianzi`、`AfterZimo::zimo`・`get_dapai`・`get_gang_mianzi`、`AfterFulou::get_dapai`。リーチ中の候補は今のまま。

通知や候補の値で手牌を進める分岐は、`hand.rs` のクレート内の3関数に集める。`board.rs` と `game/ju.rs` の同じ分岐は、これに置き換える。

```rust
fn dapai_shoupai(hand: Hand, discard: Discard, kind: DiscardKind) -> WaitingZimo
fn fulou_shoupai(hand: WaitingZimo, call: Call) -> Hand
fn gang_shoupai(hand: AfterZimo, kan: Kan) -> WaitingZimo
```

## 読み取り

```rust
pub trait HandBody {
    fn is_riichi(&self) -> bool;
    fn melds(&self) -> Vec<Meld>;
    fn is_menqian(&self) -> bool;
    fn drawn_tile(&self) -> Option<Tile>;
    fn concealed_tiles(&self) -> Vec<Tile>;
    fn to_notation(&self) -> String;
}
```

- 外のクレートは実装できない。`Deref` は消し、`xiangting`・`hule`・画面への変換などは `&impl HandBody` を受ける。
- クレート内だけで使う読み取り（`meld_count`・`kind_counts`・`has_drawn`・`awaits_tile`・`drawn_from_meld`）は公開しない。

## 表記の読み込み

`from_notation` は、表記が当てはまる型を作る。当てはまる型がなければ `Err`。リーチ中の副露直後と、鳴いた面子のない副露直後は、ここで `Err` になる。

## 型で表せずに残るもの

非公開のフィールドと、作る関数で守る。

- 手の内の枚数と副露の数の対応、副露は4つまで
- 同じ牌は4枚まで、赤は5の枚数まで
- ツモ牌が手の内にあること
- `OpenMelds` に鳴いた面子があること（検査する型）

実行時の確認も残る。3関数は、打牌待ちでない手への打牌、門前でない手の `Riichi`、リーチ中のツモ切りでない打牌、リーチ中の副露、門前の加槓、リーチ中のツモ牌の暗槓でない槓で panic する。`ZimoShoupai<RiichiShoupai>::gang` は、ツモ牌が4枚なければ panic する。

## やらないこと

- 他席の手牌 `OpenHand` は変えない。`riichi: bool` と副露を持つので、リーチと副露を同時に持つ値は表せるまま。
- 暗槓で待ちが変わらないかと、リーチ宣言の聴牌の確認は、`choice.rs` に置いたまま。

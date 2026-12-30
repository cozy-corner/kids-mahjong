# 符の内訳の表示 実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 和了の結果画面に、どの牌が何符になったかを出す。

**Architecture:** コアが、点数に採用した面子の分け方と待ちから内訳の行と切り上げ前の合計を作り、符はその合計から求める。WASM の和了の通知が行と合計を運び、画面は牌の絵と言葉で描くだけにする。

**Tech Stack:** Rust（serde、tsify、wasm-bindgen）、TypeScript、Vite、Vitest（happy-dom）

**Spec:** `docs/superpowers/specs/2026-12-30-fu-breakdown-design.md`

## Global Constraints

- 1タスク = 1PR。Task 2 は Task 1 の PR がマージされてから始める。コミットは Conventional Commits の件名だけ（trailer も付けない）。
- 符が0の行は作らない。役満は内訳なし。満貫以上は内訳あり。七対子は `7くみ 25` の1行で、切り上げない。
- 画面側で符を計算しない。足し算も切り上げもせず、コアが渡す合計と符を出す。
- 牌の絵は手牌の実際の牌（赤5は赤5）。
- 日本語の表示はひらがなと数字だけ。
- 名前: `majiang-core` の `get_hudi`（`lib/hule.js`）は合計の `fu` だけを持ち、内訳がない。`HuleDetail`・`HudiList`・`HudiRow`・`HudiItem`・`hudi_total` は独自の名前で、語は `hudi`・`kezi`・`ankezi`・`jiangpai`・`danqi`・`kanzhang`・`bianzhang`・`fudi`・`zimo`・`rong`・`menqian`・`fulou`・`qiduizi` を使う。コアの変更の後は `check-names` を実行する。
- 完了の前に `mise run check`。

## Review Focus

1. 赤5が面子に入る、または和了牌が赤5 → 内訳の絵でも、その面子の赤5が赤5になる（Task 1）。
2. 役牌の雀頭の単騎待ち → `じゃんとう` と `たんき` の2行で、同じ2枚を出す（Task 1）。
3. 同じ牌が待ちの面子と別の面子の両方にある → 和了牌の印は待ちの行だけに付く（Task 1）。
4. 1つの打牌で2人が和了する → 2人目の画面に1人目の行が残らない（Task 2）。
5. 通常の和了の後に役満が出る → 内訳が消える（Task 2）。

---

### Task 1: コアが符の内訳を作る

**Files:**
- Modify: `crates/core/src/hule/hudi.rs`, `crates/core/src/hule.rs`, `crates/core/src/lib.rs`
- Modify（`HuleResult` の形に合わせる）: `crates/core/src/board.rs`, `crates/core/src/hule/yakuman.rs`, `crates/wasm/src/board.rs`, `crates/wasm/src/notation.rs`
- Test: `crates/core/src/hule.rs`（`mod tests`）, `crates/core/tests/oracle_hule.rs`

**Interfaces:**
- Produces（`mahjong_core` から公開）:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HudiItem {
    Fudi, MenqianRong, Zimo, FulouRong,
    Ankezi, FulouKezi, RongKezi, // Ankezi・FulouKezi は槓子も含む
    Jiangpai, Kanzhang, Bianzhang, Danqi, Qiduizi,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudiRow { /* フィールドは非公開。コアだけが作る */ }

impl HudiRow {
    pub fn item(&self) -> HudiItem;
    pub fn fu(&self) -> u8;
    /// 数字順で、赤5は同じ数字の先（`concealed_tiles()` と同じ）。和了牌が同じ牌の中にあれば最後。牌を持たない項目は空。
    pub fn tiles(&self) -> &[Tile];
    /// 待ちの行と `RongKezi` の行で、和了牌が `tiles` の何番目か。
    pub fn hulepai(&self) -> Option<usize>;
    /// 鳴いた組と暗槓の行の副露。
    pub fn fulou(&self) -> Option<Meld>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudiList { /* フィールドは非公開。コアだけが作る */ }

impl HudiList {
    pub fn rows(&self) -> &[HudiRow];
    /// 行の符の合計。切り上げる前の値。
    pub fn total(&self) -> u8;
    /// 切り上げた後の符。
    pub fn fu(&self) -> Fu;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HuleDetail {
    Han { han: Han, hudi: HudiList },
    Yakuman(YakumanCount),
}

impl HuleResult {
    pub fn value(&self) -> HuleValue;
}
```

- `HuleResult` の `value` フィールドを `pub detail: HuleDetail` に置き換え、`HuleValue` は `value()` で返す。内訳は翻と符の和了だけが持つ。
- 行の順: `Fudi`、`MenqianRong`/`Zimo`/`FulouRong`、刻子・槓子（面子の分け方の順。手の内が先、副露が後）、`Jiangpai`、待ち。`Qiduizi` は1行だけ。

- [ ] **Step 1: `hule.rs` の `mod tests` に失敗するテストを書く**

`param()` は場風が東、自風が南。表記は `(item, fu, 牌, hulepai)`。

```rust
fn rows(h: &str, win: Win) -> Vec<(HudiItem, u8, String, Option<usize>)> {
    let result = hule(&hand(h), win, &param()).unwrap().unwrap();
    let HuleDetail::Han { hudi, .. } = result.detail else { panic!("役満") };
    assert_eq!(u32::from(hudi.total()), hudi.rows().iter().map(|r| u32::from(r.fu())).sum::<u32>());
    hudi.rows()
        .iter()
        .map(|r| {
            let tiles: Vec<_> = r.tiles().iter().map(|t| t.to_string()).collect();
            (r.item(), r.fu(), tiles.join(" "), r.hulepai())
        })
        .collect()
}

fn row(item: HudiItem, fu: u8, tiles: &str, hulepai: Option<usize>) -> (HudiItem, u8, String, Option<usize>) {
    (item, fu, tiles.to_string(), hulepai)
}
```

`ron(s, Relative::Next)` を `Win::Ron` に包んで渡す。

| テスト名 | 手牌 / 和了 | 期待する行 |
|---------|-------------|-----------|
| `a_closed_ron_lists_every_source_of_fu` | `m46p234s789z66777` / ロン `m0` | `Fudi 20`、`MenqianRong 10`、`Ankezi 8 "z7 z7 z7"`、`Jiangpai 2 "z6 z6"`、`Kanzhang 2 "m4 m0 m6" hulepai 1` |
| `red_fives_stay_in_their_group` | `m055p234s78z66777` / ロン `s9` | `Fudi 20`、`MenqianRong 10`、`Ankezi 4 "m0 m5 m5"`、`Ankezi 8 "z7 z7 z7"`、`Jiangpai 2 "z6 z6"` |
| `a_pinfu_tsumo_has_only_the_base` | `m23p456s789m567z44m1` / ツモ | `Fudi 20` |
| `a_single_wait_on_a_value_pair_makes_two_rows` | `m123567p456s789z11` / ツモ | `Fudi 20`、`Zimo 2`、`Jiangpai 2 "z1 z1"`、`Danqi 2 "z1 z1" hulepai 1` |
| `an_open_ron_without_fu_is_raised_to_thirty` | `m34p456s678p88,m567-` / ロン `m2` | `Fudi 20`、`FulouRong 10` |
| `a_triplet_completed_by_ron_counts_as_open` | `m234s678s33z66,p222=` / ロン `z6` | `Fudi 20`、`RongKezi 4 "z6 z6 z6" hulepai 2`、`FulouKezi 2 "p2 p2 p2"` |
| `a_concealed_quad_and_an_edge_wait` | `m12p456s789z44,z7777` / ロン `m3` | `Fudi 20`、`MenqianRong 10`、`Ankezi 32 "z7 z7 z7 z7"`、`Bianzhang 2 "m1 m2 m3" hulepai 2` |
| `the_winning_tile_is_marked_only_in_the_wait` | `m46m555s789z66777` / ロン `m5` | `Fudi 20`、`MenqianRong 10`、`Ankezi 4 "m5 m5 m5"`（hulepai なし）、`Ankezi 8 "z7 z7 z7"`、`Jiangpai 2 "z6 z6"`、`Kanzhang 2 "m4 m5 m6" hulepai 1` |
| `seven_pairs_are_one_row` | `m2255p88s1166z115z5` / ツモ | `Qiduizi 25` |

副露の刻子（`p222=`）は、手の内の刻子より後に並ぶ。`the_winning_tile_is_marked_only_in_the_wait` は、嵌張（合計46）と双碰（合計42）がどちらも50符の同点で、先に見つかる嵌張の読みが残ることに頼る。

- [ ] **Step 2: 失敗を確認する**

Run: `cargo test --locked -p mahjong-core hule`
Expected: `HudiItem` と `hudi` がないのでコンパイルエラー

- [ ] **Step 3: 内訳を作る**

- `hudi.rs`: `get_hudi` は、内訳（項目・符・面子の番号）を先に作り、`fu` をその合計の切り上げにする。合計の求め方を2つ持たず、`HudiList.total` もこの値にする。`pinghu` は、ツモの2符を足す前の合計が20の門前。戻り値を `(Hudi, Vec<Part>)` にし、`Hudi` は `Copy` のままにする。
- 牌の割り当て: `hand.concealed_tiles()`（ロンは和了牌を含まない。ツモは和了牌を1枚除く）から、行の順に取る。和了牌は先に取り分けて、待ちの面子か `RongKezi` に入れる。`Jiangpai` と `Danqi` は同じ2枚。副露（暗槓を含む）は、分け方の末尾の `melds.len()` 個が `hand.melds()` と同じ順なので、`Meld::tiles()` を使う。
- `hule.rs`: `regular_result` に `hand` と和了牌を渡して `HuleDetail::Han` の `hudi` を埋める。七対子は `Qiduizi` の1行（合計25）。
- `lib.rs`: `HuleDetail`・`HudiItem`・`HudiList`・`HudiRow` を公開する。

- [ ] **Step 4: 全件で合計と符の一致を確かめる**

`oracle_hule.rs` の `(Some(e), Some(a))` に足す。

```rust
if let HuleDetail::Han { hudi, .. } = a.detail {
    let sum: u32 = hudi.rows().iter().map(|r| u32::from(r.fu())).sum();
    assert_eq!(u32::from(hudi.total()), sum, "hudi total #{i} {n}");
    let rounded = if hudi.fu().get() == 25 { sum } else { sum.div_ceil(10) * 10 };
    assert_eq!(rounded, u32::from(hudi.fu().get()), "hudi #{i} {n}");
}
```

- [ ] **Step 5: 確認して照合する**

Run: `cargo fmt --check && cargo test --locked && cargo clippy --locked --all-targets -- -D warnings`
Expected: すべて成功
`check-names` を実行して、表を会話に出す。

- [ ] **Step 6: コミット**

`feat(core): list the sources of fu in a win result`

---

### Task 2: 結果画面に内訳を出す

**Files:**
- Modify: `crates/wasm/src/notation.rs`
- Modify: `web/index.html`, `web/src/dialog.ts`, `web/src/i18n/{index,ja,en}.ts`, `web/src/style/{board,tablet}.css`
- Test: `crates/wasm/src/notation.rs`（`mod tests`）, `web/tests/dialog.test.ts`

**Interfaces:**
- Consumes: Task 1 の `HuleResult.detail`（`HuleDetail::Han` の `han` と `hudi`、符は `hudi.fu()`）
- Produces:
  - `notation.rs`: `pub enum HudiItem`（Task 1 と同じ variant 名）、`pub struct HudiRow { item: HudiItem, fu: u8, tiles: Vec<String>, hulepai: Option<u8>, fulou: Option<String> }`（`hulepai` と `fulou` は `None` なら出さない。`fulou` は鳴いた組と暗槓の副露の表記で、画面は `mianzi.ts` で手牌と同じに描く）。`Msg::Hule` に `hudi: Vec<HudiRow>` と `hudi_total: Option<u8>`（役満は、`hudi` が空で `hudi_total` を出さない）。
  - `Dictionary` に `hudi: Record<wire.HudiItem, string>`、`hudi_gang: Record<'Ankezi' | 'FulouKezi', string>`、`total: string`

- [ ] **Step 1: 通知のテストを直して失敗させる**

`the_end_of_a_hand_is_written`（手 `m46p234s789z66777` のロン `m0` を `hule()` に通した結果を使う）の期待する JSON に `hudi` と `hudi_total` を足し、`hudi[0]` が `{"item": "Fudi", "fu": 20, "tiles": []}`、`hudi[4]` が `{"item": "Kanzhang", "fu": 2, "tiles": ["m4", "m0", "m6"], "hulepai": 1}`、`hudi_total` が `42` であることを確かめる。

Run: `cargo test --locked -p mahjong-wasm`
Expected: FAIL

- [ ] **Step 2: `notation.rs` を実装して通す**

Run: `cargo test --locked -p mahjong-wasm`
Expected: PASS

- [ ] **Step 3: 画面の失敗するテストを書く**

`dialog.test.ts` の `hule()` の初期値に `hudi: []` を足し、次を足す。

```ts
const rows: Hule['hudi'] = [
  { item: 'Fudi', fu: 20, tiles: [] },
  { item: 'MenqianRong', fu: 10, tiles: [] },
  { item: 'Ankezi', fu: 8, tiles: ['z7', 'z7', 'z7'] },
  { item: 'Jiangpai', fu: 2, tiles: ['z6', 'z6'] },
  { item: 'Kanzhang', fu: 2, tiles: ['m4', 'm0', 'm6'], hulepai: 1 },
];
const cells = (c: string) => [...document.querySelectorAll(`.hudi ${c}`)].map((e) => e.textContent);

it('shows the tiles behind each part of the fu', () => {
  dialog().hule(hule({ fu: 50, hudi: rows, hudi_total: 42 }), board());
  expect(cells('.name')).toEqual(['ふーてい', 'めんぜんかふ', 'あんこ', 'じゃんとう', 'かんちゃん']);
  expect(cells('.fu')).toEqual(['20', '10', '8', '2', '2']);
  expect(document.querySelectorAll('.hudi .pai')).toHaveLength(8);
  expect($('.hudi .hulepai').dataset.pai).toBe('m0');
  expect(text('.hudi .total')).toBe('あわせて 42 → 50 ふ');
});

it('drops the arrow when nothing is rounded', () => {
  dialog().hule(hule({ fu: 30, hudi_total: 30, hudi: [{ item: 'Fudi', fu: 20, tiles: [] }, { item: 'FulouRong', fu: 10, tiles: [] }] }), board());
  expect(text('.hudi .total')).toBe('あわせて 30 ふ');
});

it('shows seven pairs as a single row', () => {
  dialog().hule(hule({ fu: 25, hudi_total: 25, hudi: [{ item: 'Qiduizi', fu: 25, tiles: [] }] }), board());
  expect(cells('.name')).toEqual(['7くみ']);
  expect(document.querySelector('.hudi .total')).toBeNull();
});

it('replaces the rows of the last win, and clears them for a yakuman', () => {
  const view = dialog();
  view.hule(hule({ fu: 50, hudi: rows, hudi_total: 42 }), board());
  view.hule(hule({ fu: 20, hudi: [rows[0]], hudi_total: 20 }), board());
  expect(cells('.fu')).toEqual(['20']);
  view.hule(hule({ hudi: [], damanguan: 1, fu: undefined, fanshu: undefined }), board());
  expect($('.hudi').textContent).toBe('');
});
```

`board.test.ts` の `hule` の通知は、`as wire.Msg` で型を通しているので、`hudi: []` を足す。

Run: `cd web && npm test`
Expected: FAIL

- [ ] **Step 4: 画面を実装する**

- `index.html`: `table.hupai` のすぐ下に `<table class="hudi" role="presentation"></table>`。
- `dialog.ts`: `_hudi(hule: Hule)`。行は `.tiles`・`.name`・`.fu` の3セル。和了牌の `.pai` に `hulepai`。最後の行は `.total`（`colSpan = 3`）で、`hudi_total` と `fu` が違うときは `→` で並べる。`hudi` が空なら何も出さない。`Qiduizi` のときは `.total` の行を出さない。
- 言葉:

| `HudiItem` | ja | en |
|-----------|----|----|
| `Fudi` | ふーてい | Base |
| `MenqianRong` | めんぜんかふ | Closed ron |
| `Zimo` | つもふ | Tsumo |
| `FulouRong` | ないて ろん | Open ron |
| `Ankezi` | あんこ | Concealed triplet |
| `FulouKezi` | みんこ | Open triplet |
| `RongKezi` | みんこ | Open triplet |
| `Jiangpai` | じゃんとう | Pair |
| `Kanzhang` | かんちゃん | Middle wait |
| `Bianzhang` | ぺんちゃん | Edge wait |
| `Danqi` | たんき | Single wait |
| `Qiduizi` | 7くみ | Seven pairs |

  `total`: ja `あわせて`、en `Total`。
  4枚の `Ankezi`・`FulouKezi` は `hudi_gang`: ja `あんかん`／`みんかん`、en `Concealed kan`／`Open kan`。
- CSS: `.hule-dialog .hudi` は中央寄せで、`.hupai` より小さい文字（`board.css` 18px、`tablet.css` 16px）。牌の高さは `board.css` 35px、`tablet.css` 28px。`.hulepai` は枠線で目立たせる。

Run: `cd web && npm test && npm run typecheck && npm run build`
Expected: すべて成功

- [ ] **Step 5: 実際の画面で確かめる**

worktree に `mise.local.toml` がなければ、本体のものを写す（コミットしない）。`mise run dev` で起動し、牌の絵がある状態で和了まで進めて、PC とスマホ横向きの大きさで、内訳が読め、下の持ち点までスクロールできることを確かめる。

- [ ] **Step 6: `mise run check` を通してコミット**

`feat(web): show the fu breakdown on the win screen`

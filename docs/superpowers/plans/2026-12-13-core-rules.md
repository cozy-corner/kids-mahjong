# コアのルール判定 実装計画（計画1）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 手牌の表記、シャンテン数、和了判定（役・符・点数）を Rust で実装し、電脳麻将のテストデータと全件一致することを確かめる。

**Architecture:** `crates/core`（Rust）に純粋なルール判定を置く。電脳麻将（`kobalab/majiang-core`）が公開しているテストデータ（`test/data/`）をコピーし、Rust のテストが読んで一致を確かめる。電脳麻将は動かさない。アルゴリズムは `lib/xiangting.js`・`lib/hule.js` に倣って書き直す。

**Tech Stack:** Rust（edition 2024）、`serde` / `serde_json`（テスト用）。

**Spec:** `docs/superpowers/specs/2026-12-13-mahjong-design.md`

**後続の計画（この計画の完了後に書く）:** 計画2 = 局進行・`Player`・CPU（0201）、計画3 = WASM の公開口・Web UI・牌画像・日本語/英語。計画1の型に依存するため、先に書かない。

## Global Constraints

- **1タスク = 1PR。** タスクは、レビューする人が一度に読んで判断できる、1つの成果で切る。確認の中心は、型の設計か、電脳麻将との一致のどちらか1つ。タスクの中身は、そのPRの中で1つか複数のコミットにしてよい。前のPRのマージ後に、次のPRを始める。
- 牌画像、牌絵の元になった作品の名前、素材の情報（ファイル名・サイズ・枚数）を、リポジトリ（コード・コメント・識別子・文書・履歴）に入れない。
- ライセンスは MIT。`LICENSE` に `Copyright (c) 2026 cozy-corner` と `Copyright (c) 2017, 2021 Satoshi Kobayashi` を併記する。
- ルールの設定項目と初期値は、電脳麻将の `lib/rule.js` に揃える。赤牌も設定項目の1つで、例外にしない。赤は5だけで、ルールが決めるのは色ごとの赤5の枚数。
- `core` は表示用の文言を持たない。役は ID（`enum Yaku`）で表す。
- 電脳麻将の JavaScript を、そのまま引き継がない。電脳麻将は動かさない。
- **型:** 範囲が決まる値・意味の違う値・数値コードで選ぶ項目は、`enum` か範囲を検査する型にする。公開の構築手段で不正な値を作れないようにする。電脳麻将の数値・フラグ・位置で意味が決まる配列を、`u8`・`bool`・配列のまま写さない。電脳麻将のデータ（文字列・数値）との変換は、`tests/common/mod.rs` の1か所にまとめる。
- コミットは Conventional Commits の件名のみ（例: `feat(core): ...`）。

## Review Focus

1. 不正な牌表記（`z8`、`z0`、余分な文字）→ パニックせず `Err(ParseError)`（Task 1）。
2. 同じ牌が5枚以上 → `Err(ParseError::TooMany)`（Task 1）。
3. 13枚の手牌のシャンテン数と待ち牌。14枚（ツモ牌あり）の手牌の `tingpai` は `None`（Task 3）。
4. 同じ手が複数の面子分解で和了できるとき、最高点の解釈を選ぶ。二盃口と七対子の両方で和了できる手は、データに無いので、`test/hule.js` の手書きケースを移して試す（Task 5）。
5. 赤牌（`0`）を含む手牌 → 赤ドラとして数える。赤5以外の牌を赤にする構築は、型で作れない（Task 1・4）。

## PR の区切り

| PR | タスク | 確認の中心 |
|---|---|---|
| PR 1 | Task 1: 土台と、牌・手牌の型 | 型の設計、表記の読み書き |
| PR 2 | Task 2: ルール設定 | `lib/rule.js` の全項目と初期値 |
| PR 3 | Task 3: シャンテンと待ち牌 | シャンテン数の全件一致 |
| PR 4 | Task 4: 和了の基盤と基本の役 | 基本の役の和了判定の全件一致 |
| PR 5 | Task 5: 残りの役（通常役と役満） | 和了判定の全件一致 |
| PR 6 | Task 6: 型の見直し（Task 1〜3 のコード） | 意味のある型への置き換え。既存のテストが全部通る |
| PR 7 | Task 7: ドキュメントコメント | 公開項目の責務と、電脳麻将の名前の対応 |

## ファイル構成

```
LICENSE  .gitignore  Cargo.toml  (workspace)
crates/core/
  Cargo.toml
  src/lib.rs  tile.rs  meld.rs  hand.rs  rule.rs  seat.rs  xiangting.rs  yaku.rs  hule.rs
  tests/common/mod.rs      電脳麻将のデータ → 型への変換
  tests/fixtures/          xiangting_1〜4.json（Task 3）  hule.json（Task 4）
  tests/                   notation.rs  oracle_xiangting.rs  oracle_hule.rs
  単体テストは各 src ファイルの `#[cfg(test)] mod tests`。tests/ は結合テスト（公開APIだけを使う）
```

### Task 1: 土台と、牌・手牌の型（PR 1）

**Files:**
- Create: `.gitignore`, `LICENSE`, `Cargo.toml`, `crates/core/Cargo.toml`, `crates/core/src/lib.rs`, `crates/core/src/tile.rs`, `meld.rs`, `hand.rs`、`crates/core/tests/notation.rs`、`.github/workflows/ci.yml`

**Interfaces:**
- Produces:
  - ワークスペース（member は `crates/core`、パッケージ名 `mahjong-core`）。
  - `pub enum Suit { Man, Pin, Sou }`、`pub enum Honor { East, South, West, North, White, Green, Red }`、`pub struct Rank`（1〜9。`Rank::new(u8) -> Option<Rank>`）、`pub enum TileKind { Number(Suit, Rank), Honor(Honor) }`。
  - `pub struct Tile`（フィールドは非公開）。`Tile::new(kind: TileKind, red: bool) -> Result<Tile, ParseError>`（赤にできるのは5だけ）、`kind()`、`is_red()`、`Tile::parse(&str)`、`Display`（`m1`、赤5は `m0`）。
  - `pub enum Relative { Next, Across, Prev }`（副露・ロンの相手。表記の `+`・`=`・`-` に対応）。
  - `pub enum Meld`（チー・ポン・大明槓・加槓・暗槓。表記は `majiang-core` の `Shoupai.valid_mianzi`、`lib/shoupai.js:12-57` と同じ）。
  - `pub enum ParseError { InvalidTile, InvalidMeld, TooMany }`（`std::error::Error` を実装）。
  - `pub struct Hand`。`Hand::from_notation(&str) -> Result<Hand, ParseError>`、`to_notation(&self) -> String`、`is_riichi(&self) -> bool`。

- [ ] **Step 1: 土台:** `.gitignore` に `target/`、`tiles/`、`.worktrees/`、`.superpowers/`。`LICENSE` に MIT 本文と、Global Constraints の2行の著作権表示。ワークスペースと `mahjong-core`（空の `lib.rs`）。`cargo test` が成功し、`mkdir tiles && touch tiles/x.png && git check-ignore tiles/x.png` が `tiles/x.png` を出力すること（確認後に `tiles/` を削除）。設計書、この計画と合わせて `chore: initialize workspace and license`。（済）
- [ ] **Step 2: テストを書く（単体テストは各ファイルの `mod tests`、往復の確認は `tests/notation.rs`）:** `from_notation("m123p456s789z1122").unwrap().to_notation() == "m123p456s789z1122"`、`"m123p456s789z11,m555="` のラウンドトリップ、`"m123p456s789z1122*"` で `is_riichi()` が true、赤牌 `"m055"` が `to_notation` で保たれる、`from_notation("m10")` が `Ok`（m1 と赤 m0。電脳麻将は `0` を赤5の数字として受け付ける）、`Tile::new(TileKind::Honor(Honor::East), true)` と `Tile::parse("z0")` が `Err`、`Tile::new` で3に `red = true` を指定すると `Err`、`from_notation("z8")` が `Err(ParseError::InvalidTile)`、`from_notation("m11111")` が `Err(ParseError::TooMany)`。
- [ ] **Step 3:** `cargo test -p mahjong-core` が失敗すること。
- [ ] **Step 4:** 実装する。`Hand` の内部は、牌種ごとの枚数の配列（`majiang-core` の `_bingpai` に倣う）+ 副露の列 + ツモ牌 + リーチ。
- [ ] **Step 5:** 同じテストが通ること。
- [ ] **Step 6: CI:** `.github/workflows/ci.yml` で、プルリクエストと main への push のとき、`cargo fmt --check`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings` を実行する。
- [ ] **Step 7: Commit:** `feat(core): add typed tiles and hand notation`。

### Task 2: ルール設定（PR 2）

**Files:**
- Create: `crates/core/src/rule.rs`（単体テストは同じファイルの `mod tests`）
- Modify: `crates/core/src/lib.rs`（`pub mod`）

**Interfaces:**
- Produces: `pub struct Rule`（`lib/rule.js` の全項目を、英語の snake_case のフィールドで持つ）。数値のコードで選ぶ項目は、すべて `enum`（`場数` → `GameLength { OneRound, East, EastSouth, Full }`、`連荘方式`・`延長戦方式`・`最大同時和了数`・`喰い替え許可レベル`・`リーチ後暗槓許可レベル` も同様）。赤牌は `RedTiles`（色ごとの赤5の枚数。初期値は各1）。`impl Default for Rule`（初期値は `rule.js` のまま）。

- [ ] **Step 1: テストを書く（`rule.rs` の `mod tests`）:** `Rule::default()` の全フィールドが `rule.js` の初期値と等しいこと（値は、テストに `rule.js` のとおり書く）。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add rule settings with majiang defaults`。（済）

### Task 3: シャンテン数と待ち牌（PR 3）

**Files:**
- Create: `crates/core/src/xiangting.rs`、`crates/core/tests/common/mod.rs`、`crates/core/tests/oracle_xiangting.rs`、`crates/core/tests/fixtures/xiangting_{1,2,3,4}.json`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Consumes: `Hand`、`Tile`（Task 1）。
- Produces: `pub struct Shanten`（`i8` を包む。和了形は -1。`Ord`）。`pub fn xiangting_regular(&Hand) -> Shanten`、`xiangting_kokushi(&Hand) -> Option<Shanten>`、`xiangting_chiitoi(&Hand) -> Option<Shanten>`（副露のある手は `None`）、`xiangting(&Hand) -> Shanten`（作れる形の最小値）、`pub fn tingpai(&Hand) -> Option<Vec<Tile>>`（14枚なら `None`）。`lib/xiangting.js` に倣う。
- データ: `xiangting_N.json` は `[{ "q": ["m3","m5",...14枚], "x": [一般手, 国士, 七対子] }]`、各10000件。`https://raw.githubusercontent.com/kobalab/majiang-core/v1.4.1/test/data/xiangting_N.json` から取得する。

- [ ] **Step 1:** 4ファイルを取得して置く。各ファイルの配列の長さが10000であること。
- [ ] **Step 2: テストを書く:** 全件で、`q` を連結した手牌について、3つの関数が `x[0]`・`x[1]`・`x[2]` と一致すること。`tingpai` は、`test/xiangting.js` の `tingpai` の手書きケース（1つ目は「打牌可能な状態のとき `None`」）を移して試す。
- [ ] **Step 3:** 失敗を確認 → **Step 4:** 実装 → **Step 5:** 全件一致。
- [ ] **Step 6: Commit:** `feat(core): add shanten and tingpai`。

### Task 4: 和了判定の基盤と基本の役（PR 4）

**Files:**
- Create: `crates/core/src/seat.rs`、`yaku.rs`、`hule.rs`、`hule/param.rs`・`mianzi.rs`・`hudi.rs`・`defen.rs`、`crates/core/tests/oracle_hule.rs`、`crates/core/tests/fixtures/hule.json`
- Modify: `crates/core/src/lib.rs`、`crates/core/tests/common/mod.rs`

**Interfaces:**
- Consumes: `Hand`、`Relative`（Task 1）、`Rule`（Task 2）。
- Produces:
  - `pub enum Wind { East, South, West, North }`、`pub struct Seats<T>`（4席の値。`Index<Wind>`）。
  - `pub enum Yaku`。バリアント名は、電脳麻将の `lib/hule.js` の役の関数名（ピンイン）を CamelCase にしたもの。電脳麻将が日本語名で分ける役（国士無双／十三面、四暗刻／単騎、大四喜／小四喜、九蓮宝燈／純正、天和／地和）は、同じバリアントに種類を持たせて区別する（ダブル役満なしのルールでは倍数が同じになるため）。このタスクの分: `Lizhi`・`DoubleLizhi`・`Yifa`・`Haidi(LastTile)`・`Lingshang`・`Qianggang`・`Menqianqing`・`Fanpai(FanpaiKind)`・`Pinghu`・`Duanyaojiu`・`Baopai`・`Hongpai`・`Fubaopai`。`FanpaiKind { RoundWind(Wind), SeatWind(Wind), Dragon(Dragon) }`、`Dragon { White, Green, Red }`。以降のタスクがバリアントを足す。既存の `src/yaku.rs` を読んで、名前を合わせる。
  - `pub enum Win { Tsumo, Rinshan, Haitei, Ron(Ron), Chankan(Ron), Houtei(Ron) }`、`pub struct Ron { pub tile: Tile, pub from: Relative }`。海底・河底・嶺上・搶槓は、和了の種類で決まる（不正な組み合わせは作れない）。
  - `pub struct Riichi { pub kind: RiichiKind, pub ippatsu: bool, pub ura_dora: Vec<Tile> }`、`RiichiKind { Single, Double }`、`LastTile { Haitei, Houtei }`、`pub struct Deposits { pub honba: u16, pub riichi_sticks: u16 }`。
  - `pub struct HuleParam`（フィールドは非公開）。`HuleParam::new(rule, round_wind, seat_wind, dora, Option<Riichi>, Deposits) -> Result<HuleParam, HuleParamError>`。`HuleParamError { DoraCount, UraDoraCount, IppatsuDisabled }`（ドラ表示牌は、カンドラありのとき1〜5枚、なしのとき1枚。裏ドラの枚数はそれに合う）。
  - `pub enum Value { Han(NonZeroU8), Yakuman(NonZeroU8) }`、`pub struct HuleResult { yaku: Vec<(Yaku, Value)>, fu: u8, value: Value, score: i32, payments: Seats<i32> }`。
  - `pub fn hule(hand: &Hand, win: Win, param: &HuleParam) -> Result<Option<HuleResult>, HuleError>`。`HuleError { TileCount, FifthTile, RiichiMismatch, RinshanWithoutKan, IppatsuOnRinshan }`。`Ok(None)` は、正しい手だが和了でない（役なしを含む）。`lib/hule.js` の `hule_mianzi`（一般形の面子分解）、`get_hudi`（符）、`get_defen`（点数）に倣い、複数の解釈から最高点を選ぶ。
- データ: `hule.json` は `[{ "in": { "shoupai", "rongpai"?, "param": { "zhuangfeng", "menfeng", "hupai", "baopai", "fubaopai", "jicun": { "changbang", "lizhibang" } } }, "out": { "hupai": [{ "name", "fanshu" }], "fu", "fanshu", "damanguan", "defen", "fenpei" } }]`、10000件。`.../v1.4.1/test/data/hule.json` から取得する。
- テストの変換（`tests/common/mod.rs`）: `in.param` の数値・フラグ → 上の型。役の日本語名（`name`）→ `Yaku`（役満の倍数は `Value`）の対応表。

- [ ] **Step 1:** `hule.json` を取得して置く。配列の長さが10000であること。
- [ ] **Step 2: テストを書く（`oracle_hule.rs`）:** 期待される役が、すべてこのタスクの `Yaku` の集合に入る件（`out.damanguan` が null）だけを対象に、役・符・翻・点数・`payments` が一致すること。和了できない件（`out` が無い）は `None`。対象の件数が、1000件以上あること。
- [ ] **Step 3:** 失敗を確認 → **Step 4:** 実装 → **Step 5:** 対象の全件一致。
- [ ] **Step 6: Commit:** `feat(core): add hule basics with simple yaku`。

### Task 5: 残りの役（通常役と役満）（PR 5）

**Files:**
- Create: `crates/core/src/hule/hupai.rs`（通常役）、`hule/yakuman.rs`（役満）
- Modify: `crates/core/src/hule.rs`、`hule/*.rs`、`yaku.rs`、`crates/core/tests/common/mod.rs`、`crates/core/tests/oracle_hule.rs`

**Interfaces:**
- Produces: `Yaku` に、通常役 `Yibeikou`・`Sansetongshun`・`Yiqitongguan`・`Hunquandaiyaojiu`・`Qiduizi`・`Duiduihu`・`Sananke`・`Sangangzi`・`Sansetongke`・`Hunlaotou`・`Xiaosanyuan`・`Hunyise`・`Chunquandaiyaojiu`・`Erbeikou`・`Qingyise`、役満 `Tianhu`・`Guoshiwushuang`・`Sianke`・`Dasanyuan`・`Sixihu`・`Ziyise`・`Lvyise`・`Qinglaotou`・`Sigangzi`・`Jiulianbaodeng` を足す。役満のバリアントの形は `Tianhu(Heavenly)`・`Guoshiwushuang(GuoshiWait)`（`GuoshiWait { Single, Thirteen }`）・`Sianke(SiankeWait)`（`SiankeWait { Shanpon, Tanki }`）・`Sixihu(FourWinds)`（`FourWinds { Little, Big }`）・`Jiulianbaodeng(JiulianWait)`（`JiulianWait { Single, Nine }`）。翻は `Han`（0でない `u32`。上限は設けない。役の翻、ドラの枚数、合計に使う）、役満の倍数は `YakumanMultiple { Single, Double }`、合計の倍数は `YakumanCount`（1〜20。役満の種類10 × 最大2倍）で、`Value { Han(Han), Yakuman(YakumanMultiple) }`。`Heavenly { Tenhou, Chiihou }` は、ツモだけの和了 `Win::Heavenly(Heavenly)` にして、ロン・嶺上・海底とは組み合わせられない形にする。親でない天和・親の地和は `HuleError::HeavenlySeat`、立直・自分の副露（暗槓を含む）・2枚以上のドラ表示牌があれば `HuleError::HeavenlyInterrupted`。最初のツモが他家の副露やカンで中断されていないことは、局の進行が確かめてから `Win::Heavenly` を渡す。符のない役満を表せる型にする: `HuleResult { yaku, value: HuleValue, score, payments }`、`HuleValue { Han { han: Han, fu: Fu }, Yakuman(YakumanCount) }`（`Fu` は 20〜170 の10の倍数と七対子の25だけを作れる）。役満の責任払い（`Rule::yakuman_pao`）は `payments` に入る。`hule` が、七対子の分解（`hule_mianzi_qidui`）、国士（`hule_mianzi_guoshi`）、九蓮（`hule_mianzi_jiulian`）、複合・ダブル役満（`Rule` の設定に従う）を扱う。役満の `fanshu`（`'*'`、`'**'`）は、`YakumanMultiple` の `Single`・`Double` にする。

- [ ] **Step 1: テストを書く:** 対象を `hule.json` の全件に広げ、全件が一致すること。加えて、`test/hule.js` の手書きケース（二盃口と七対子の両方で和了できる手）を移して、高い点の解釈になること。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 全件一致、`cargo test` が全部通る。
- [ ] **Step 5: Commit:** `feat(core): add remaining yaku`。

### Task 6: 型の見直し（Task 1〜3 のコード）（PR 6）

**Files:**
- Modify: `crates/core/src/hand.rs`、`tile.rs`、`meld.rs`、`rule.rs`、`xiangting.rs`、`hule/mianzi.rs`、`hule/hupai.rs`（上の型を使う箇所）、各ファイルの `mod tests`、`crates/core/tests/common/mod.rs`

**Interfaces:**
- Produces: 添字や位置で意味が決まる配列・生の数値を、意味ごとの型にする。対象:
  - `hand.rs`: `counts: [u8; 34]`・`reds: [u8; 3]` と、`kind_counts()` が返す生の配列。牌種・色を添字にする型（配列の添字を型で包む）にする。
  - `tile.rs`: `TileKind::index`／`from_index` の `usize` の往復、`Suit::index`、`Honor::number() -> u8`、`from_chars` の `as u8`、`Rank::ALL`（数字のループを生の `1..=9` にしない）。
  - `rule.rs`: `RankPoints` の4つの `f64`、`starting_points: u32`、`RedTiles` の取得が返す生の `u8`（0〜4を検査する型）。
  - `xiangting.rs`: 計算の生の `i32` と2つの `expect`、`[u8; 34]` の枚数、`melds: usize`、`TileKind::is_yaojiu` と重複する `is_terminal_or_honor(usize)`。
  - `meld.rs`: `Meld::tiles() -> Vec<Tile>` が失う、3枚か4枚という固定のサイズ。
- 公開 API の形が変わるものは、変更後の形に、この計画の該当箇所を直す。

- [ ] **Step 1:** 既存のテスト（電脳麻将との全件一致を含む）が、すべて通ることを、変更の前に確かめる。
- [ ] **Step 2:** 上の対象を、ファイルごとに1コミットで置き換える。型で消せる `expect`・`unreachable!` を残さない。
- [ ] **Step 3:** 全件一致の件数が変わらず、`cargo fmt --check`・`cargo test --locked`・`cargo clippy --locked --all-targets -- -D warnings` が通る。
- [ ] **Step 4: Commit:** ファイルごとに `refactor(core): ...`。

### Task 7: ドキュメントコメント（PR 7）

**Files:**
- Modify: `crates/core/src/` の全ファイル、`crates/core/src/lib.rs`

**Interfaces:**
- Produces: 公開する項目（`pub` の関数・型・モジュール）の責務を書く `///`。各モジュールの先頭に、電脳麻将の名前（`hupai`・`mianzi`・`hudi`・`defen`・`xiangting` など）と、日本語の対応を書く `//!`。`#![warn(missing_docs)]`（CI の `-D warnings` で、書き忘れを検出する）。
- 実装の中のコメントは、読み手が意図的な書き方を直してしまう恐れがあるときだけ。このタスクで増やさない。

- [ ] **Step 1:** `#![warn(missing_docs)]` を `lib.rs` に足し、`cargo clippy` が、書き忘れを検出することを確かめる。
- [ ] **Step 2:** 公開する項目に、責務を1〜2文で書く。モジュールの先頭に、名前の対応を書く。
- [ ] **Step 3:** `cargo doc` に警告が出ず、`cargo fmt --check`・`cargo test --locked`・`cargo clippy --locked --all-targets -- -D warnings` が通る。
- [ ] **Step 4: Commit:** `docs(core): document public items`。

## Self-Review

- **設計書との対応:** 「構成」`crates/core` の牌・手牌・ルール・シャンテン・役・点数 = Task 1〜7、「テスト」の電脳麻将の期待値 = Task 3〜5、「制約」のライセンス・牌画像の除外 = Task 1。局進行・`Player`・CPU・WASM・牌画像・翻訳は計画2・3に回した。
- **PR の切れ目:** 1タスク = 1PR。確認の中心を1つにして切った（上の表）。データは使うタスクに含めた（Task 3、4）。Task 4・5 は、テストの対象を、実装した役の集合に絞り、機能を積み上げる。各PRが単独でマージできる。
- **型の整合:** `Hand`・`Tile`・`Relative`（Task 1）を Task 3〜5 が使う。`Rule`（Task 2）を Task 4 の `HuleParam` が持つ。`Wind`・`Seats` は、使う Task 4 で定義する。
- **規模:** 設計書107行に対して、この計画は約150行。コードの本体は書いていない。

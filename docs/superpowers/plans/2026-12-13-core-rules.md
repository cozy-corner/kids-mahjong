# コアのルール判定 実装計画（計画1）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 手牌の表記、シャンテン数、和了判定（役・符・点数）を Rust で実装し、電脳麻将のテストデータと全件一致することを確かめる。

**Architecture:** `crates/core`（Rust）に純粋なルール判定を置く。電脳麻将（`kobalab/majiang-core`）が公開しているテストデータ（`test/data/`）をコピーし、Rust のテストが読んで一致を確かめる。電脳麻将は動かさない。アルゴリズムは `lib/xiangting.js`・`lib/hule.js` に倣って書き直す。

**Tech Stack:** Rust（edition 2024）、`serde` / `serde_json`（テスト用）。

**Spec:** `docs/superpowers/specs/2026-12-13-mahjong-design.md`

**後続の計画（この計画の完了後に書く）:** 計画2 = 局進行・`Player`・CPU（0201）、計画3 = WASM の公開口・Web UI・牌画像・日本語/英語。計画1の型に依存するため、先に書かない。

## Global Constraints

- **PR は大きさから決める。** 1本は、データを除いて Rust で約600行前後、確認の中心は、型の設計か、電脳麻将との全件一致のどちらか1つ。タスクは、PR の中のコミット（1タスク = 1コミット）。前のPRのマージ後に、次のPRを始める。
- 牌画像、牌絵の元になった作品の名前、素材の情報（ファイル名・サイズ・枚数）を、リポジトリ（コード・コメント・識別子・文書・履歴）に入れない。
- ライセンスは MIT。`LICENSE` に `Copyright (c) 2026 cozy-corner` と `Copyright (c) 2017, 2021 Satoshi Kobayashi` を併記する。
- ルールの設定項目と初期値は、電脳麻将の `lib/rule.js` に揃える。赤牌も設定項目の1つで、例外にしない。赤は5だけで、ルールが決めるのは色ごとの赤5の枚数。
- `core` は表示用の文言を持たない。役は ID（`enum Yaku`）で表す。
- 電脳麻将の JavaScript を、そのまま引き継がない。電脳麻将は動かさない。
- **型:** 範囲が決まる値・意味の違う値・数値コードで選ぶ項目は、`enum` か範囲を検査する型にする。公開の構築手段で不正な値を作れないようにする。電脳麻将の数値・フラグ・位置で意味が決まる配列を、`u8`・`bool`・配列のまま写さない。電脳麻将のデータ（文字列・数値）との変換は、`tests/common/mod.rs` の1か所にまとめる。
- コミットは Conventional Commits の件名のみ（例: `feat(core): ...`）。

## Review Focus

1. 不正な牌表記（`z8`、`m10`、余分な文字）→ パニックせず `Err(ParseError)`（Task 2）。
2. 同じ牌が5枚以上 → `Err(ParseError::TooMany)`（Task 2）。
3. 13枚の手牌のシャンテン数と待ち牌。14枚（ツモ牌あり）の手牌の `tingpai` は `None`（Task 3）。
4. 同じ手が複数の面子分解で和了できるとき、最高点の解釈を選ぶ。二盃口と七対子の両方で和了できる手は、データに無いので、`test/hule.js` の手書きケースを移して試す（Task 5）。
5. 赤牌（`0`）を含む手牌 → 赤ドラとして数える。赤5以外の牌を赤にする構築は、型で作れない（Task 2・4）。

## PR の区切り

| PR | タスク | 確認の中心 |
|---|---|---|
| PR 1 | Task 1・2 | 土台、型の設計、ルール設定の初期値 |
| PR 2 | Task 3 | シャンテン数の全件一致 |
| PR 3 | Task 4 | 基本の役の和了判定の全件一致 |
| PR 4 | Task 5・6 | 全件一致（通常役と役満） |

## ファイル構成

```
LICENSE  .gitignore  Cargo.toml  (workspace)
crates/core/
  Cargo.toml
  src/lib.rs  tile.rs  hand.rs  rule.rs  seat.rs  xiangting.rs  yaku.rs  hule.rs
  tests/common/mod.rs      電脳麻将のデータ → 型への変換
  tests/fixtures/          xiangting_1〜4.json（Task 3）  hule.json（Task 4）
  tests/                   notation.rs  rule_defaults.rs  oracle_xiangting.rs  oracle_hule.rs
```

### Task 1: リポジトリの土台（PR 1）

**Files:**
- Create: `.gitignore`, `LICENSE`, `Cargo.toml`, `crates/core/Cargo.toml`, `crates/core/src/lib.rs`

**Interfaces:**
- Produces: ワークスペース（member は `crates/core`、パッケージ名 `mahjong-core`）。

- [ ] **Step 1:** （済: `git init`、空の初期コミット、リモート `cozy-corner/kids-mahjong` への push、作業ブランチ `feat/core-types` の作成。作業ツリーは `.worktrees/feat-core-types`。）`.gitignore` に `target/`、`tiles/`、`.worktrees/`、`.superpowers/` を書く。
- [ ] **Step 2:** `LICENSE` に MIT 本文と、Global Constraints の2行の著作権表示を書く。
- [ ] **Step 3:** ワークスペースと `mahjong-core`（空の `lib.rs`）を作る。
- [ ] **Step 4: 確認:** `cargo test` が成功すること。`mkdir tiles && touch tiles/x.png && git check-ignore tiles/x.png` が `tiles/x.png` を出力すること（確認後に `tiles/` を削除）。
- [ ] **Step 5: Commit:** 設計書、この計画、土台をまとめて `chore: initialize workspace and license`。

### Task 2: 牌・手牌・ルール設定の型（PR 1）

**Files:**
- Create: `crates/core/src/tile.rs`, `hand.rs`, `rule.rs`、`crates/core/tests/notation.rs`, `rule_defaults.rs`
- Modify: `crates/core/src/lib.rs`（`pub mod`）

**Interfaces:**
- Produces:
  - `pub enum Suit { Man, Pin, Sou }`、`pub enum Honor { East, South, West, North, White, Green, Red }`、`pub struct Rank`（1〜9。`Rank::new(u8) -> Option<Rank>`）、`pub enum TileKind { Number(Suit, Rank), Honor(Honor) }`。
  - `pub struct Tile`（フィールドは非公開）。`Tile::new(kind: TileKind, red: bool) -> Result<Tile, ParseError>`（赤にできるのは5だけ）、`kind()`、`is_red()`、`Tile::parse(&str)`、`Display`（`m1`、赤5は `m0`）。
  - `pub enum Relative { Next, Across, Prev }`（副露・ロンの相手。表記の `+`・`=`・`-` に対応）。
  - `pub enum Meld`（チー・ポン・大明槓・加槓・暗槓。表記は `majiang-core` の `Shoupai.valid_mianzi`、`lib/shoupai.js:12-57` と同じ）。
  - `pub enum ParseError { InvalidTile, InvalidMeld, TooMany }`（`std::error::Error` を実装）。
  - `pub struct Hand`。`Hand::from_notation(&str) -> Result<Hand, ParseError>`、`to_notation(&self) -> String`、`is_riichi(&self) -> bool`。
  - `pub struct Rule`（`lib/rule.js` の全項目を、英語の snake_case のフィールドで持つ）。数値のコードで選ぶ項目は、すべて `enum`（`場数` → `GameLength { OneRound, East, EastSouth, Full }`、`連荘方式`・`延長戦方式`・`最大同時和了数`・`喰い替え許可レベル`・`リーチ後暗槓許可レベル` も同様）。赤牌は `RedTiles { man: u8, pin: u8, sou: u8 }`（色ごとの赤5の枚数。初期値は各1）。`impl Default for Rule`（初期値は `rule.js` のまま）。

- [ ] **Step 1: テストを書く（`notation.rs`）:** `from_notation("m123p456s789z1122").unwrap().to_notation() == "m123p456s789z1122"`、`"m123p456s789z11,m555="` のラウンドトリップ、`"m123p456s789z1122*"` で `is_riichi()` が true、赤牌 `"m055"` が `to_notation` で保たれる、`Tile::new(TileKind::Honor(Honor::East), true)` と `Tile::parse("z0")` が `Err`、`Tile::new` で3に `red = true` を指定すると `Err`、`from_notation("z8")`・`from_notation("m10")` が `Err(ParseError::InvalidTile)`、`from_notation("m11111")` が `Err(ParseError::TooMany)`。別に、`rule_defaults.rs` で、`Rule::default()` の全フィールドが `rule.js` の初期値と等しいこと（値は、テストに `rule.js` のとおり書く）。
- [ ] **Step 2:** `cargo test -p mahjong-core` が失敗すること。
- [ ] **Step 3:** 実装する。`Hand` の内部は、牌種ごとの枚数の配列（`majiang-core` の `_bingpai` に倣う）+ 副露の列 + ツモ牌 + リーチ。
- [ ] **Step 4:** 同じテストが通ること。
- [ ] **Step 5: Commit（2つに分ける）:** 牌・手牌とその表記のテスト = `feat(core): add typed tiles and hand notation`、ルール設定とそのテスト = `feat(core): add rule settings with majiang defaults`。

### Task 3: シャンテン数と待ち牌（PR 2）

**Files:**
- Create: `crates/core/src/xiangting.rs`、`crates/core/tests/common/mod.rs`、`crates/core/tests/oracle_xiangting.rs`、`crates/core/tests/fixtures/xiangting_{1,2,3,4}.json`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Consumes: `Hand`、`Tile`（Task 2）。
- Produces: `pub struct Shanten`（`i8` を包む。和了形は -1。`Ord`）。`pub fn xiangting_regular(&Hand) -> Shanten`、`xiangting_kokushi(&Hand) -> Shanten`、`xiangting_chiitoi(&Hand) -> Shanten`、`xiangting(&Hand) -> Shanten`（3つの最小値）、`pub fn tingpai(&Hand) -> Option<Vec<Tile>>`（14枚なら `None`）。`lib/xiangting.js` に倣う。
- データ: `xiangting_N.json` は `[{ "q": ["m3","m5",...14枚], "x": [一般手, 国士, 七対子] }]`、各10000件。`https://raw.githubusercontent.com/kobalab/majiang-core/v1.4.1/test/data/xiangting_N.json` から取得する。

- [ ] **Step 1:** 4ファイルを取得して置く。各ファイルの配列の長さが10000であること。
- [ ] **Step 2: テストを書く:** 全件で、`q` を連結した手牌について、3つの関数が `x[0]`・`x[1]`・`x[2]` と一致すること。`tingpai` は、`test/xiangting.js` の `tingpai` の手書きケース（1つ目は「打牌可能な状態のとき `None`」）を移して試す。
- [ ] **Step 3:** 失敗を確認 → **Step 4:** 実装 → **Step 5:** 全件一致。
- [ ] **Step 6: Commit:** `feat(core): add shanten and tingpai`。

### Task 4: 和了判定の基盤と基本の役（PR 3）

**Files:**
- Create: `crates/core/src/seat.rs`、`yaku.rs`、`hule.rs`、`crates/core/tests/oracle_hule.rs`、`crates/core/tests/fixtures/hule.json`
- Modify: `crates/core/src/lib.rs`、`crates/core/tests/common/mod.rs`

**Interfaces:**
- Consumes: `Hand`、`Relative`、`Rule`（Task 2）。
- Produces:
  - `pub enum Wind { East, South, West, North }`、`pub struct Seats<T>`（4席の値。`Index<Wind>`）。
  - `pub enum Yaku`。バリアント名は、電脳麻将の `lib/hule.js` の役の関数名（ピンイン）を CamelCase にしたもの。電脳麻将が日本語名の違いを倍数で表す役（国士無双／十三面、四暗刻／単騎、大四喜／小四喜、九蓮宝燈／純正）は、同じバリアントで、`Value::Yakuman` の倍数で区別する。このタスクの分: `Lizhi`・`DoubleLizhi`・`Yifa`・`Haidi(LastTile)`・`Lingshang`・`Qianggang`・`Menqianqing`・`Fanpai(FanpaiKind)`・`Pinghu`・`Duanyaojiu`・`Baopai`・`Hongpai`・`Fubaopai`。`FanpaiKind { RoundWind(Wind), SeatWind(Wind), Dragon(Honor) }`。以降のタスクがバリアントを足す。既存の `src/yaku.rs` を読んで、名前を合わせる。
  - `pub struct HuleParam { round_wind: Wind, seat_wind: Wind, riichi: Option<RiichiKind>, ippatsu: bool, chankan: bool, rinshan: bool, last_tile: Option<LastTile>, heavenly: Option<Heavenly>, dora: Vec<Tile>, ura_dora: Option<Vec<Tile>>, honba: u32, riichi_sticks: u32, rule: Rule }`。`RiichiKind { Single, Double }`、`LastTile { Haitei, Houtei }`、`Heavenly { Tenhou, Chiihou }`。
  - `pub struct Ron { pub tile: Tile, pub from: Relative }`、`pub enum Value { Han(u8), Yakuman(u8) }`、`pub struct HuleResult { yaku: Vec<(Yaku, Value)>, fu: u8, value: Value, score: i32, payments: Seats<i32> }`。
  - `pub fn hule(hand: &Hand, ron: Option<Ron>, param: &HuleParam) -> Option<HuleResult>`。`lib/hule.js` の `hule_mianzi`（一般形の面子分解）、`get_hudi`（符）、`get_defen`（点数）に倣い、複数の解釈から最高点を選ぶ。
- データ: `hule.json` は `[{ "in": { "shoupai", "rongpai"?, "param": { "zhuangfeng", "menfeng", "hupai", "baopai", "fubaopai", "jicun": { "changbang", "lizhibang" } } }, "out": { "hupai": [{ "name", "fanshu" }], "fu", "fanshu", "damanguan", "defen", "fenpei" } }]`、10000件。`.../v1.4.1/test/data/hule.json` から取得する。
- テストの変換（`tests/common/mod.rs`）: `in.param` の数値・フラグ → 上の型。役の日本語名（`name`）→ `Yaku`（役満の倍数は `Value`）の対応表。

- [ ] **Step 1:** `hule.json` を取得して置く。配列の長さが10000であること。
- [ ] **Step 2: テストを書く（`oracle_hule.rs`）:** 期待される役が、すべてこのタスクの `Yaku` の集合に入る件（`out.damanguan` が null）だけを対象に、役・符・翻・点数・`payments` が一致すること。和了できない件（`out` が無い）は `None`。対象の件数が、1000件以上あること。
- [ ] **Step 3:** 失敗を確認 → **Step 4:** 実装 → **Step 5:** 対象の全件一致。
- [ ] **Step 6: Commit:** `feat(core): add hule basics with simple yaku`。

### Task 5: 残りの通常役（PR 4）

**Files:**
- Modify: `crates/core/src/hule.rs`、`yaku.rs`、`crates/core/tests/oracle_hule.rs`

**Interfaces:**
- Produces: `Yaku` に、`Yibeikou`・`Sansetongshun`・`Yiqitongguan`・`Hunquandaiyaojiu`・`Qiduizi`・`Duiduihu`・`Sananke`・`Sangangzi`・`Sansetongke`・`Hunlaotou`・`Xiaosanyuan`・`Hunyise`・`Chunquandaiyaojiu`・`Erbeikou`・`Qingyise` を足す。`hule` が、七対子の分解（`hule_mianzi_qidui`）を扱う。

- [ ] **Step 1: テストを書く:** 対象を、`out.damanguan` が null の全件に広げ、全件が一致すること。加えて、`test/hule.js` の手書きケース（二盃口と七対子の両方で和了できる手）を移して、高い点の解釈になること。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通常役の全件一致、Task 4 のテストも通る。
- [ ] **Step 5: Commit:** `feat(core): add remaining standard yaku`。

### Task 6: 役満（PR 4）

**Files:**
- Modify: `crates/core/src/hule.rs`、`yaku.rs`、`crates/core/tests/oracle_hule.rs`

**Interfaces:**
- Produces: `Yaku` に、`Tianhu(Heavenly)`・`Guoshiwushuang`・`Sianke`・`Dasanyuan`・`Sixihu`・`Ziyise`・`Lvyise`・`Qinglaotou`・`Sigangzi`・`Jiulianbaodeng` を足す。`hule` が、国士（`hule_mianzi_guoshi`）、九蓮（`hule_mianzi_jiulian`）、複合・ダブル役満（`Rule` の設定に従う）を扱う。役満の `fanshu`（`'*'`、`'**'`）は、文字列の長さを `Value::Yakuman` の倍数にする。

- [ ] **Step 1: テストを書く:** 対象を `hule.json` の全件に広げ、全件が一致すること。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 全件一致、`cargo test` が全部通る。
- [ ] **Step 5: Commit:** `feat(core): add yakuman and special hands`。

## Self-Review

- **設計書との対応:** 「構成」`crates/core` の牌・手牌・シャンテン・役・点数 = Task 2〜6、「テスト」の電脳麻将の期待値 = Task 3〜6、「制約」のライセンス・牌画像の除外 = Task 1。局進行・`Player`・CPU・WASM・牌画像・翻訳は計画2・3に回した。
- **PR の切れ目:** 大きさから決めた（上の表）。データは使う最初のタスクに含めた（Task 3、4）。Task 4〜6 は、テストの対象を、実装した役の集合に絞り、機能を積み上げる。各PRが単独でマージできる。
- **型の整合:** `Hand`・`Tile`・`Relative`（Task 2）を Task 3〜6 が使う。`Rule`（Task 2）を Task 4 の `HuleParam` が持つ。`Wind`・`Seats` は、使う Task 4 で定義する。
- **規模:** 設計書107行に対して、この計画は約150行。コードの本体は書いていない。

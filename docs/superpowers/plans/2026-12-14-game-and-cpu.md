# 局進行・Player・CPU 実装計画（計画2）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 4席の卓で、1回の対局を最後まで進める `Game` と、各席が受け取る通知・返答の型、`Player` の土台、CPU（majiang-ai 0201）を Rust で実装する。画面と WASM は含まない。

**Architecture:** `crates/core` に足す。`Hand` に手牌の操作（`majiang-core` の `Shoupai`）を足し、山・河・卓の情報（`Board`）・通知の型を置く。`Game` は同期で1手ずつ進み、人間の返答が要るときは待ち状態で止まる。CPU は `Player` の実装で、判断の6関数を `Strategy` に切り出して版を差し替えられるようにする。ルールの移植元は電脳麻将 `majiang-core` v1.4.1 の `lib/shoupai.js`・`shan.js`・`he.js`・`board.js`・`game.js`・`player.js`、CPU は `majiang-ai` の 0201（commit `8c7b67d`、`legacy/player-0201.js` と `legacy/suanpai-0101.js`）。電脳麻将は動かさない。

**Tech Stack:** Rust（edition 2024）。依存は足さない。

**Spec:** `docs/superpowers/specs/2026-12-13-mahjong-design.md`（「席とプレイヤー」「進行」「テスト」）。前提の型は `docs/superpowers/plans/2026-12-13-core-rules.md`（計画1）。

**後続の計画（この計画の完了後に書く）:** 計画3 = WASM の公開口・Web UI・牌画像・日本語/英語。この計画の `Game::step`・`Message`・`Reply` の型に依存するため、先に書かない。

## Global Constraints

- **席の2つの添字:** `Wind`（`Seats<T>` の添字）は電脳麻将の `l`（その局の門風。0 = 親）。`PlayerId`（`Players<T>` の添字）は固定の席 `id`（電脳麻将の `player_id`）。対応は Task 4 の `Seating` に1か所だけ置く。
- 依存を足さない。乱数は自前の SplitMix64（Task 2）。OS の乱数（`getrandom` など）を `core` に入れない（のちに WASM にするため）。同じ種（`Seed`）と同じ返答なら、`qijia` を含めて同じ対局になる。
- 牌譜（`paipu.log`）は作らない（設計書のノンゴール）。`title`・`player`（表示名）・`view`・`say`・`delay`・`speed`・タイマーは移さない。`Game` は時間に依存しない。
- **不正な返答:** 電脳麻将は、不正な返答を黙って別の打牌に差し替える。ここでは `Err(StepError::InvalidReply)` を返し、状態を変えず待ち続ける。理由: 5〜6歳の誤タップで牌が勝手に切られるのを避ける。この差分のテスト（Task 5）以外は、電脳麻将のテストの期待値のまま。
- **テストの出典:** 電脳麻将には全件一致の JSON がない。Rust のテストは、電脳麻将の mocha テストを移す。`majiang-core` v1.4.1 の `test/shoupai.js`・`shan.js`・`he.js`・`board.js`・`game.js`・`player.js`、`majiang-ai` の commit `8c7b67d` の `test/player.js`・`test/suanpai.js`。移した各テストは、元の `test()` の名前を Rust の関数名にする（ローマ字にしない。英語にして、元の名前を `///` に書く）。

## Review Focus

1. 見逃したロン・自分の打牌が待ち牌のときは、以後ロンできない（フリテン）。リーチ後は、同巡の見逃しも次の自分の打牌まで続く（`neng_rong`）（Task 5、Task 8）。
2. リーチ宣言牌にロンされたら、リーチ棒は出ない（Task 5）。
3. 途中流局なし（`abortive_draws = false`）では、九種九牌・四風連打・四家立直・四開槓のどれも起きない。三家和は `abortive_draws` によらず、`simultaneous_wins` が `Double` のときに起きる（電脳麻将の `最大同時和了数`）（Task 6）。
4. 山が尽きた打牌には、チー・ポン・カンができず、ロンはできる（Task 3、Task 5）。
5. 赤5と普通の5が手牌にあるとき、打牌・副露の候補に両方が出る。同じ形を2回出さない（Task 1）。
6. 人間が不正な返答を渡しても、卓の状態が変わらず、続けて正しい返答を渡せる（Task 5）。
7. 同じ種で、4人の CPU が、100回の対局を、毎回最後まで完走し、持ち点と供託の合計が変わらない（Task 9）。

## タスクと PR

| タスク | 確認の中心 |
|---|---|
| Task 1: 手牌の操作 | `Shoupai` の操作・候補の型。`test/shoupai.js` |
| Task 2: 山・河・乱数 | 種で決まる山。`test/shan.js`・`test/he.js` |
| Task 3: ルールに従う選択肢 | `Game` の静的関数。`test/game.js` の該当部分 |
| Task 4: 通知・返答・卓の情報 | 型の設計（席ごとの見える範囲）。`test/board.js` |
| Task 5: 1局の進行（和了・荒牌平局） | `Game::step`、待ち状態。`test/game.js` の流れ |
| Task 6: 途中流局と流し満貫 | 流局の判定。`test/game.js` の該当部分 |
| Task 7: 局から局へ・終局 | 連荘・延長・終局・順位点。`test/game.js` の該当部分 |
| Task 8: `Player` の土台と牌数の把握 | 卓の情報の追跡。`test/player.js`、`test/suanpai.js` |
| Task 9: CPU（0201） | 0201 の判断。majiang-ai の `test/player.js` |
| Task 10: CPU（0102） | 0102 の判断。majiang-ai の `test/player.js` |

## ファイル構成

```
crates/core/src/
  hand.rs                 Task 1 で操作を足す
  shan.rs  he.rs  rng.rs                   Task 2
  choice.rs                                     Task 3
  seating.rs  message.rs  board.rs              Task 4
  game.rs  game/{ju,kaiju,qipai,zimo,dapai,fulou,gang,hule,pingju}.rs  last.rs   Task 5〜7
  player.rs  suanpai.rs        Task 8
  cpu.rs  cpu/player_0201.rs                    Task 9
  cpu/player_0102.rs                            Task 10
crates/core/tests/
  common/mod.rs           表記の変換（Task 4 から）
  game_flow.rs            Task 5〜7、Task 9 の結合テスト
単体テストは各 src ファイルの `#[cfg(test)] mod tests`。
```

### Task 1: 手牌の操作

**Files:**
- Modify: `crates/core/src/hand.rs`、`crates/core/src/lib.rs`

**Interfaces:**
- Consumes: `Hand`、`Meld`・`Chi`・`Pon`・`Daiminkan`・`Kakan`・`Ankan`、`Relative`、`Tile`、`Kuikae`（`rule.rs`）。
- Produces（`lib/shoupai.js` の `Shoupai` に対応。名前も揃える）:
  - `pub enum DiscardFrom { Hand, Drawn }`、`pub struct Discard { pub tile: Tile, pub from: DiscardFrom }`（電脳麻将の候補の `p` と `p_`）、`pub enum DiscardKind { Normal, Riichi }`（`*`）。
  - 手牌は状態ごとの型で表す。`WaitingZimo`（ツモ待ち）・`AfterZimo`（ツモ後）・`AfterFulou`（副露直後）と、それを包む `enum Hand`。`Hand::from_notation` が `Hand` を返し、`HandBody`（状態によらない読み取り）へ `Deref` する。状態を進める操作は、その状態の型が持つ: `WaitingZimo::zimo(self, Tile) -> AfterZimo`・`fulou(self, Call) -> Hand`（チー・ポンは `AfterFulou`、大明槓は `WaitingZimo`）、`AfterZimo::dapai(self, Discard, DiscardKind) -> WaitingZimo`・`gang(self, Kan) -> WaitingZimo`、`AfterFulou::dapai`。`is_menqian(&self) -> bool`。`Call` と `Kan` は `meld.rs` の enum（`Meld` に変換できる）で、面子の種類の取り違えを型で防ぐ。状態に合わない操作は型で作れない。手の内にない牌・元のポンがない加槓・同じ牌の5枚目は、呼び出し側のコードの誤りでしか起きないので、`Result` にせず panic する。
  - 候補は、使える状態の型にだけある（ない状態の呼び出しは型で作れない）: `AfterZimo::get_dapai(&self) -> Vec<Discard>`・`get_gang_mianzi(&self) -> Vec<Kan>`（加槓・暗槓）、`AfterFulou::get_dapai(&self, kuikae) -> Vec<Discard>`、`WaitingZimo::get_chi_mianzi(&self, Tile, Relative, Kuikae) -> Vec<Chi>`・`get_peng_mianzi(&self, Tile, Relative) -> Vec<Pon>`・`get_daiminkan_mianzi(&self, Tile, Relative) -> Vec<Daiminkan>`。
  - 手牌の内部に、牌種ごとの枚数と赤の枚数がある。`pub(crate)` で `Hand` から読めるものは、そのまま使う（Task 8 の `xiangting` の派生が使う）。

- [ ] **Step 1: テストを書く（`hand.rs` の `mod tests`）:** `test/shoupai.js` の `zimo`・`dapai`・`fulou`・`gang`・`menqian`・`get_dapai`・`get_chi_mianzi`・`get_peng_mianzi`・`get_gang_mianzi` の各 `test()` を移す。Review Focus 5 のため、`"m055"` の手牌に5を足して `get_dapai` が `m0` と `m5` の両方を1つずつ返すこと、`get_chi_mianzi` が赤5を含む候補と含まない候補を別々に返すこと。
- [ ] **Step 2:** `cargo test -p mahjong-core hand` が失敗すること。
- [ ] **Step 3:** 実装する。`Hand` の既存の内部（枚数の配列 + 副露の列 + ツモ牌 + リーチ）を使う。
- [ ] **Step 4:** 通ること。`cargo fmt --check`・`cargo test --locked`・`cargo clippy --locked --all-targets -- -D warnings`。
- [ ] **Step 5: Commit:** `feat(core): add hand operations and discard candidates`。

### Task 2: 山・河・乱数

**Files:**
- Create: `crates/core/src/shan.rs`、`he.rs`、`rng.rs`
- Modify: `crates/core/src/lib.rs`、`crates/core/src/hule/hupai.rs`（`TileKind::zhenbaopai` を使う）、`crates/core/src/tile.rs`

**Interfaces:**
- Consumes: `Rule`（`red_tiles`・`ura_dora`・`kan_dora`・`kan_ura_dora`）、`Tile`、`Call`・`Relative`、`Discard`・`DiscardKind`（Task 1）。
- Produces:
  - `pub struct Seed(pub u64)`、`pub struct Rng`（SplitMix64。`Rng::new(Seed)`。`Shan::new` が公開で、引数に取るため公開する）。
  - `pub struct TilesLeft`（0〜122を検査する型。山を作った直後が122で、配牌で減る。`get()`、`is_empty()`）。
  - `pub struct Shan`。`Shan::new(&Rule, &mut Rng)`、`zimo(&mut self) -> Tile`、`gangzimo(&mut self) -> Tile`（嶺上牌。先頭から取る）、`kaigang(&mut self)`、`close(&mut self)`、`paishu(&self) -> TilesLeft`、`baopai(&self) -> Vec<Tile>`（ドラ表示牌。槓の数は、電脳麻将と同じく内部の `baopai` の長さで数える）、`fubaopai(&self) -> Option<&[Tile]>`（`close` の後だけ `Some`）。`shan.js` が `throw` する条件は、呼び出し側のコードの誤りでしか起きないので、`Result` にせず panic する（Task 1 と同じ）。
  - `pub struct He`。`dapai(&mut self, Discard, DiscardKind)`、`fulou(&mut self, Call)`（直前の捨て牌に、取られた相手を付ける）、`find(&self, Tile) -> bool`（赤と普通の5は同じ牌として探す）、`iter()`（`Discarded { discard, kind, called_from }`）。
  - `TileKind::zhenbaopai(indicator: TileKind) -> TileKind`（`Shan.zhenbaopai`。計画1の `hupai.rs` の `dora_of` を移す）。

- [ ] **Step 1: テストを書く:** `test/shan.js`・`test/he.js` の各 `test()` を移す。ただし乱数に依存する期待値は、「136枚で、`red_tiles` の枚数どおりの赤5がある」「同じ `Seed` は同じ山、違う `Seed` は違う山」にする。`Rng::new(Seed(0))` の最初の3つの出力が `0xE220A8397B1DCDAF`・`0x6E789E6AA1B965F4`・`0x06C45D188009454F`。`zhenbaopai` は、`z4` → `z1`、`z7` → `z5`、`m9` → `m1`、`s0`（赤5）→ `s6`（`shan.js` の `zhenbaopai` のテスト）。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること（`hule` の既存テストも変わらず通る）。
- [ ] **Step 5: Commit:** `feat(core): add shan, he and seeded rng`。

### Task 3: ルールに従う選択肢

**Files:**
- Create: `crates/core/src/choice.rs`
- Modify: `crates/core/src/lib.rs`、`crates/core/src/hule.rs`（面子の分け方の数 `hule_mianzi_count` を `pub(crate)` で出す）

**Interfaces:**
- Consumes: `Hand`・`Discard`（Task 1）、`TilesLeft`（Task 2）、`Rule`、`xiangting`・`tingpai`、`hule`・`HuleParam`・`Win`。
- Produces（`game.js` の `Game.get_*`・`Game.allow_*` の静的関数に対応）:
  - `get_dapai(&Rule, &Hand) -> Option<Vec<Discard>>`、`get_chi_mianzi(&Rule, &Hand, Tile, Relative, TilesLeft) -> Option<Vec<Chi>>`、`get_peng_mianzi(&Hand, Tile, Relative, TilesLeft) -> Option<Vec<Pon>>`、`get_daiminkan_mianzi(&Hand, Tile, Relative, TilesLeft, NGang) -> Option<Vec<Daiminkan>>`、`get_gang_mianzi(&Rule, &Hand, TilesLeft, NGang) -> Option<Vec<Kan>>`（`Hand` の `get_*` と同じ分け方で、ツモ牌・副露直後の牌の有無が合わないときは `None`）。山が尽きている（`is_empty`）か、カンが4つ目（`NGang` が上限）なら空。リーチ後の暗槓は `Rule::riichi_ankan`（`RiichiAnkan`）の3つの水準に従う。`get_peng_mianzi` は、電脳麻将でも使わない `rule` を取らない。
  - `allow_lizhi(&Rule, &Hand, paishu: TilesLeft, defen: i32) -> Vec<Discard>`（宣言できる打牌の一覧。空なら宣言できない）、`allow_lizhi_with(&Rule, &Hand, Discard, TilesLeft, defen: i32) -> bool`。
  - `allow_hule(&Rule, &Hand, Win, zhuangfeng: Wind, menfeng: Wind, neng_rong: NengRong) -> bool`、`pub enum NengRong { Yes, Furiten }`。電脳麻将の `hupai` 引数（役を調べずに通す近道）は移さない。`Win`（`Haitei`・`Houtei`・`Rinshan`・`Chankan`・`Heavenly`）を正しく渡せば、リーチは手牌から決める。`hule` が役あり（`Ok(Some(_))`）と判定する。
  - `allow_pingju(&Rule, &Hand, diyizimo: Diyizimo) -> bool`（九種九牌）、`allow_no_daopai(&Rule, &Hand, TilesLeft) -> bool`。`pub enum Diyizimo { Yes, No }`。
  - `pub struct NGang`（0〜4を検査する型。`is_max`）。

- [ ] **Step 1: テストを書く:** `test/game.js` の `static get_dapai`・`get_chi_mianzi`・`get_peng_mianzi`・`get_gang_mianzi`・`allow_lizhi`・`allow_hule`・`allow_pingju`・`allow_no_daopai` の各 `describe` の `test()` を移す。Review Focus 4 のため、`TilesLeft` が0のとき、`get_chi_mianzi`・`get_peng_mianzi`・`get_daiminkan_mianzi`・`get_gang_mianzi` が空で、`allow_hule`（ロン）は `true` のまま。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add rule-aware choices`。

### Task 4: 通知・返答・卓の情報

**Files:**
- Create: `crates/core/src/seating.rs`、`message.rs`、`board.rs`
- Modify: `crates/core/src/lib.rs`、`crates/core/src/seat.rs`、`crates/core/src/shan.rs`

**Interfaces:**
- Consumes: `Hand`・`Discard`・`DiscardKind`（Task 1）、`He`・`TilesLeft`（Task 2）、`Seats`・`Wind`、`Deposits`、`HuleResult`、`Call`・`Kan`、`Rule`。
- Produces:
  - `seat.rs`: `pub struct PlayerId`（0〜3。`PlayerId::new(u8) -> Option`、`ALL`）、`pub struct Players<T>`（`Index<PlayerId>`）。
  - `seating.rs`: `pub struct Jushu`（0〜3。`Jushu::new`、`ALL`）、`pub struct Round { pub zhuangfeng: Wind, pub jushu: Jushu, pub deposits: Deposits }`、`pub struct Seating`（`Seating::new(qijia, jushu)`、`menfeng(PlayerId) -> Wind`、`player_id(Wind) -> PlayerId`）。
  - `message.rs`: `pub enum Message { Kaiju(Kaiju), Qipai(Qipai), Zimo(Zimo), Dapai(Dapai), Fulou(Fulou), Gang(Gang), Gangzimo(Zimo), Kaigang(Kaigang), Hule(Hule), Pingju(Pingju), Jieju(Jieju) }`。各構造体は `majiang-core` の同名の通知（`game.js` の `paipu`）のフィールドに対応する。席は `menfeng: Wind`（電脳麻将の `l`）、牌は `tile`（`p`）、副露は `meld`（`m`）。
    - `Kaiju { id: PlayerId, rule: Rule, qijia: PlayerId }`、`Qipai { round: Round, defen: Seats<i32>, baopai: Tile, shoupai: Hand }`（自席の配牌）、`Zimo { menfeng, tile: Option<Tile> }`（他席の自摸は `None`）。`Game` が作る全席ぶんは、`QipaiAll { …, shoupai: Seats<Hand> }`・`ZimoAll { menfeng, tile: Tile }`、`Dapai { menfeng, discard: Discard, kind: DiscardKind }`、`Fulou { menfeng, meld: Call }`、`Gang { menfeng, meld: Kan }`、`Kaigang { baopai }`。
    - `Hule { menfeng, shoupai: Hand, baojia: Option<Wind>, fubaopai: Option<Vec<Tile>>, result: HuleResult }`、`Pingju { kind: PingjuKind, shoupai: Seats<Option<Hand>>, fenpei: Seats<i32> }`（`PingjuKind` は荒牌平局・流し満貫・九種九牌・四風連打・四開槓・四家立直・三家和）、`Jieju { defen: Players<i32>, rank: Players<Placing>, point: Players<RankPoint> }`。表示名・牌譜は持たない。
  - `QipaiAll::view_for(&self, Wind) -> Qipai`・`ZimoAll::view_for(self, Wind) -> Zimo`（その席に見えないものを消す）。
  - `pub enum Reply { None, Hule, Daopai, Gang(Kan), Dapai(Discard, DiscardKind), Fulou(Call) }`。
  - `board.rs`: `pub struct OpenHand`（他席の手牌。`melds()`・`concealed()`（伏せた牌の数）・`is_riichi()`）。`pub struct Board`。`Board::new(&Kaiju)`、`apply(&mut self, &Message)`（`board.js` の `kaiju`・`qipai`・`zimo`・`dapai`・`fulou`・`gang`・`kaigang`・`hule`・`pingju`・`jieju` に対応。`Gangzimo` は `zimo` と同じ。リーチ棒は次の自摸・副露で出す）、`last(&mut self)`（和了・流局の点数の移動と本場・供託の更新。一度だけ反映する）、`menfeng(PlayerId)`、`shoupai(&self) -> &Hand`（自席）、`open_hand(&self, Wind) -> &OpenHand`（自席も含む）、`revealed(Wind) -> Option<&Hand>`（和了・流局で倒された手牌）、`he(&self, Wind) -> &He`、`paishu()`、`baopai()`、`fubaopai()`、`defen() -> &Players<i32>`、`round()`、`lunban() -> Option<Wind>`。自席の `Hand` は `zimo`・`dapai`・`fulou`・`gang`（Task 1）で更新する。配牌の前に `shoupai` などを呼ぶと panic する。

- [ ] **Step 1: テストを書く:** `test/board.js` の各 `test()` を、自席の手牌と他席の `OpenHand` に分けて移す。加えて、`view_for` が、他席の `Zimo.tile` を `None` にし、`Qipai.shoupai` を自席のものだけにすること。`Seating::menfeng` と `player_id` が、4人×4局×（`first_dealer` 0〜3）の全組み合わせで互いに逆写像であること。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add messages, replies and board`。

### Task 5: 1局の進行（和了・荒牌平局）

**Files:**
- Create: `crates/core/src/game.rs`、`game/round.rs`、`crates/core/tests/game_flow.rs`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Consumes: Task 1〜4 の型すべて、`hule`。
- Produces:
  - `pub trait Player { fn action(&mut self, msg: &Message) -> Response; }`、`pub enum Response { Reply(Reply), Pending }`。`Pending` は、人間の返答を待つ。
  - `pub struct Game`。`Game::new(Rule, Seed, Players<Box<dyn Player>>) -> Game`、`step(&mut self, reply: Option<(PlayerId, Reply)>) -> Result<Step, StepError>`。`pub struct Step { pub delivered: Vec<(PlayerId, Message)>, pub state: State }`、`pub enum State { Waiting(Vec<PlayerId>), Finished }`、`pub enum StepError`（`InvalidReply` を含む）。
  - `step` は、全席の返答が揃うまで、またはどれかが `Pending` を返すまで進める。`delivered` は、前の `step` の後に各席へ届けた通知（`view_for` で見える範囲にしたもの）を、届けた順に全席ぶん入れる。`Waiting` は、返答がまだの `Pending` の席。`Err(InvalidReply)` のとき、状態は変わらない。
  - `kaiju`・`qipai`・`zimo`・`dapai`・`fulou`・`gang`・`gangzimo`・`kaigang`・`hule`・`pingju`（荒牌平局まで）、`reply_zimo`・`reply_dapai`・`reply_fulou`・`reply_gang`・`reply_hule`・`reply_pingju` を、`game.js` のとおりに移す（返答の優先順位、同時ロンの順、`Rule::simultaneous_wins`、カンドラ、`Rule::dealer_continuation`、`neng_rong`、一発、ダブルリーチ）。`hule` は、`HuleParam`・`Win`・`Riichi` を組み立てて、計画1の `hule` を呼ぶ。

- [ ] **Step 1: テストを書く（テスト用の `Player` は、決めた通りに返す関数）:** `test/game.js` の `kaiju`・`qipai`・`zimo`・`dapai`・`fulou`・`gang`・`gangzimo`・`kaigang`・`hule`・`reply_*` の各 `describe` の流れの `test()` を、山を決めて移す。山を差し込む口（`Shan::stacked`、`#[cfg(test)]`）は `crate` の中でしか使えないため、山を決めるテストは `game.rs` の `mod tests` に置く。`tests/game_flow.rs` は、公開 API だけで書ける、種で走らせるテストと人間の不正な返答のテストにする。Review Focus 1・2・4・6 のため、次の4つを足す。
  - ロンを見逃した席は、同じ打牌の後にロンできない（`neng_rong`）。リーチ後は次の自分の打牌まで同様。
  - リーチ宣言牌にロンされたとき、`Deposits::riichi_sticks` が増えず、リーチ者の持ち点が引かれない。
  - 山が尽きた打牌に、他家のチー・ポン・カンの返答が `InvalidReply`、ロンは通る。
  - 人間（常に `Pending`）が不正な返答を渡すと `Err(InvalidReply)`、その後の正しい返答で進む。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add round progression with hule and exhaustive draw`。

### Task 6: 途中流局と流し満貫

**Files:**
- Modify: `crates/core/src/game.rs`、`game/round.rs`、`message.rs`、`crates/core/tests/game_flow.rs`

**Interfaces:**
- Produces: 流局の種類 `PingjuKind` と `Pingju { kind, shoupai, fenpei }` は Task 4 で定義済み。`Game` が、`Rule::abortive_draws`・`nagashi_mangan`・`noten_declaration`・`noten_penalty`・`dealer_continuation` に従って判定する。

- [ ] **Step 1: テストを書く:** `test/game.js` の `pingju` と、各 `reply_*` の流局に当たる `test()` を移す。Review Focus 3 のため、`abortive_draws = false` のとき、九種九牌の返答（`Reply::Daopai`）が `InvalidReply`、四風連打・四家立直・四開槓の局面が、続行になること。三家和は `simultaneous_wins` が `Double` のとき流局になること。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add abortive draws and nagashi mangan`。

### Task 7: 局から局へ・終局

**Files:**
- Create: `crates/core/src/game/last.rs`
- Modify: `crates/core/src/game.rs`、`message.rs`、`crates/core/tests/game_flow.rs`

**Interfaces:**
- Produces: `last`（親の連荘・局の進み・延長・終局の判定）と `jieju`（順位・順位点）を、`game.js` のとおりに移す。`Jieju { defen: Players<i32>, rank: Players<Placing>, point: Players<RankPoint> }`（`Placing` は1〜4、`point` は順位点を足した最終得点で `RankPoint`（`Rule::rank_points` の型）。牌譜は持たない）。`Game` は、`State::Finished` で `step` を止める。`Rule::game_length`・`extension`・`end_on_bust`・`stop_at_last_round` に従う。

- [ ] **Step 1: テストを書く:** `test/game.js` の `last`・`jieju` の各 `test()` を移す。加えて、全員が毎回ツモ切りだけで流局する対局を、`East`・`EastSouth`・`Full` で走らせ、`State::Finished` になること、`Jieju.defen` の合計が `starting_points × 4` に（供託を加えて）等しいこと。一局戦は、和了がなければ流局のたびに連荘して終わらない（電脳麻将も同じ）ので、ツモ切りの対局には含めず、親の和了で終局することを別に確かめる。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add round transitions and match end`。

### Task 8: `Player` の土台と牌数の把握

**Files:**
- Create: `crates/core/src/player.rs`、`suanpai.rs`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Consumes: `Board`・`Message`・`Reply`（Task 4）、`choice`（Task 3）、`Player`・`Response`（Task 5）。
- Produces:
  - `pub struct Player`（`player.rs`。`majiang-core` の `Player` の土台で、`crate::Player` の trait とは別。`Board`（`model`）に、`diyizimo`・`n_gang`・`neng_rong` を足す）。`player::Player::new(&Kaiju)`、`on_message(&mut self, &Message)`、`action(&mut self, &Message, respond)`（返答を決める `respond` を呼んでから、フリテンと第一ツモを更新する）、`model()`・`id()`・`menfeng()`・`rule()`・`shoupai()`・`he()`・`hulepai()`・`diyizimo()`・`n_gang()`・`neng_rong()`、`get_dapai`・`get_chi_mianzi`・`get_peng_mianzi`・`get_daiminkan_mianzi`・`get_gang_mianzi`・`allow_lizhi`・`allow_lizhi_with`・`allow_hule`・`allow_pingju`・`allow_no_daopai`（`Player` の同名の関数。手牌を引数に取り、`Board` と `Rule` を渡して `choice` を呼ぶ）。人間の席（計画3）も、これを使う。
  - `pub struct SuanPai`（`suanpai-0101.js`）。`SuanPai::new(&Rule)`、`qipai(&mut self, &Qipai, menfeng: Wind)`（`menfeng` は自席の門風。配牌で数え直す）、`on_message(&mut self, &Message)`（配牌以外の通知）、`paijia(Tile) -> u32`（`paijia`）、`suan_weixian(Tile, Wind) -> u32`、`paishu(TileKind) -> u8`。`paijia` は、`TileKind::zhenbaopai`（Task 2）を使う。

- [ ] **Step 1: テストを書く:** `test/player.js`（`majiang-core`）の `qipai`・`zimo`・`dapai`・`fulou`・`gang` の `neng_rong`・`diyizimo`・`n_gang` に関する `test()`、`majiang-ai` commit `8c7b67d` の `test/suanpai.js` の `test()` を移す。Review Focus 1 のため、自分の捨て牌が待ち牌だったとき、`neng_rong` が `false` になり、`allow_hule`（ロン）が `false` を返すこと。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add player state and tile counting`。

### Task 9: CPU（0201）

**Files:**
- Create: `crates/core/src/cpu.rs`、`cpu/player_0201.rs`
- Modify: `crates/core/src/lib.rs`、`crates/core/tests/game_flow.rs`

**Interfaces:**
- Consumes: `player::Player`・`SuanPai`（Task 8）、`Player`・`Response`（Task 5）、`xiangting`・`tingpai`（計画1）。
- Produces:
  - `pub trait Strategy`（判断の6関数）。`select_hule(&self, &player::Player, win: Win) -> bool`、`select_pingju(&self, &player::Player) -> bool`、`select_fulou(&self, &player::Player, Tile, Relative) -> Option<Call>`、`select_gang(&self, &player::Player) -> Option<Kan>`、`select_dapai(&self, &player::Player) -> (Discard, DiscardKind)`、`select_daopai(&self, &player::Player) -> bool`。`fn on_message(&mut self, &player::Player, &Message)`（既定は何もしない）。
  - `pub struct cpu::Player<S: Strategy>`（`majiang-ai` の `Player`）。`crate::Player` を実装する。`player-0201.js` の `action_zimo`・`action_dapai`・`action_fulou`・`action_gang`（どの通知にどの `select_*` を呼ぶか）を移す。版の違いは `S` だけ。
  - `pub struct Player0201`（`Strategy`）。`xiangting`（役ありのシャンテン数。`menqian`・役牌・断幺・対々・染め手の最小値）、`tingpai`（役あり）、`select_fulou`・`select_gang`・`select_dapai`・`select_hule`・`select_pingju`・`select_daopai` を、`player-0201.js` に倣う。

- [ ] **Step 1: テストを書く:** `majiang-ai` commit `8c7b67d` の `test/player.js`（0201 の `select_*` と `xiangting`・`tingpai` の `test()` すべて）を移す。加えて `tests/game_flow.rs` に、`cpu::Player<Player0201>` 4人の対局を、種 0〜99 で走らせるテスト。毎回 `State::Finished` になり、`Jieju.defen` の合計と供託の合計が `starting_points × 4` に等しく、同じ種で2回走らせると `delivered` の列が同じこと。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。`cargo fmt --check`・`cargo test --locked`・`cargo clippy --locked --all-targets -- -D warnings`。
- [ ] **Step 5: Commit:** `feat(core): add cpu player 0201`。

### Task 10: CPU（0102）

**Files:**
- Create: `crates/core/src/cpu/player_0102.rs`
- Modify: `crates/core/src/cpu.rs`、`cpu/player_0201.rs`、`lib.rs`、`crates/core/tests/game_flow.rs`

**Interfaces:**
- Produces: `pub struct Player0102`（`Strategy`）。`majiang-ai` commit `8c7b67d` の `legacy/player-0102.js` に倣う。打ち筋を後で選べるように用意するもので、対局の CPU は 0201 のまま。`game.rs` と画面にはつながない。

- [ ] **Step 1: テストを書く:** `majiang-ai` commit `5f42765` の `test/player.js`（この時点の対象が 0102）の `select_*` の `test()` を移す。加えて `tests/game_flow.rs` に、`Player0102` 4人の対局を、種 0〜99 で走らせるテスト。
- [ ] **Step 2:** 失敗を確認 → **Step 3:** 実装 → **Step 4:** 通ること。
- [ ] **Step 5: Commit:** `feat(core): add cpu player 0102`。

## Self-Review

- **設計書との対応:** 「席とプレイヤー」の `Player`・`Board`・メッセージの種類 = Task 4・5・8、「進行」の1手ずつ・待ち状態・種 = Task 2・5、CPU = Task 9、「テスト」の CPU のテストを Rust で書く = Task 9。WASM の公開口・画面は計画3。
- **PR の切れ目:** 1タスク = 1PR。型の設計（Task 1・4）と、電脳麻将のテストとの一致（それ以外）に分けた。`Game` は、返答の流れ（Task 5）・流局（Task 6）・終局（Task 7）で切った。Task 5 の時点で、荒牌平局があるので、対局は流れ続ける。
- **型の整合:** `Discard`・`DiscardKind`（Task 1）を `Dapai`・`Reply`（Task 4）と `choice`（Task 3）が使う。`TilesLeft`（Task 2）を `choice`・`Board` が使う。`Jieju` は、Task 4 では持ち点だけで、Task 7 で順位と順位点を足した。
- **規模:** 設計書107行に対して、この計画は約250行。電脳麻将の `game.js` の1139行を、関数名で指して、本体は書いていない。

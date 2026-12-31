# リーチ中の手牌を型で区別する Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** リーチ中の副露・手出し・別の牌の暗槓と、副露した手のリーチを、公開 API で書けないようにする（issue 61）。

**Architecture:** `Hand` の3状態は変えない。`WaitingZimo`・`AfterZimo` に `state()` を足し、門前・副露あり・リーチ中の型を返す。`fulou`・`dapai`・`gang` は返った型にだけ置く。型は `HandBody` から作るので、`riichi` と型はずれない。

**Tech Stack:** Rust（`crates/core`）

**Spec:** `docs/superpowers/specs/2026-12-31-riichi-hand-type-design.md`

## Global Constraints

- 完了の前に `cargo fmt --check`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings` を通す。
- コミットは Conventional Commits の件名だけ。trailer を付けない。
- コミットの前に `check-names` で名前を確かめる。
- `OpenHand`、`choice.rs` の暗槓の待ちと聴牌の確認は変えない。

## Review Focus

- 暗槓だけの手は門前で、リーチを宣言できる（Task 2 の `ankan_only_hand_is_menqian`）。
- リーチ中に赤5をツモって暗槓する（Task 2 の `riichi_gang_takes_the_red_five`）。
- リーチ中に赤5をツモ切りする通知を、手牌に当てられる（Task 2 の `dapai_after_riichi_discards_the_drawn_red_five`）。
- 型にない操作の通知は、値を捨てて進めず panic する（Task 2 の `operations_missing_from_the_state_panic`）。
- CPU がリーチ中の暗槓を試す（`choice.rs` の `get_gang_mianzi_after_riichi_follows_the_rule` が通る）。

---

### Task 1: リーチ中の副露直後の表記を拒否する

**Files:** Modify・Test: `crates/core/src/hand.rs`

- [ ] **Step 1: テストを足す**

```rust
#[test]
fn riichi_just_after_a_meld_is_rejected() {
    assert_eq!(
        Hand::from_notation("m123p456s789z45*,m1111,"),
        Err(ParseError::InvalidMeld)
    );
}
```

- [ ] **Step 2:** `cargo test --locked -p mahjong-core riichi_just_after` が失敗すること。
- [ ] **Step 3:** `HandBody::from_notation` で、`riichi && drawn_meld` を `InvalidMeld` にする。`Hand::from_notation` の doc コメントの条件にも足す。
- [ ] **Step 4:** 同じコマンドが通ること。
- [ ] **Step 5:** コミット: `fix(core): reject a riichi hand just after a meld`

### Task 2: 操作を状態の型に移す

**Files:**
- Modify: `crates/core/src/hand.rs`、`lib.rs`、`board.rs`、`choice.rs`、`cpu.rs`、`cpu/player_0102.rs`、`cpu/player_0201.rs`、`game/ju.rs`、`game/fulou.rs`、`game/gang.rs`

**Interfaces — Produces（公開。`lib.rs` で export する）:**

```rust
pub enum WaitingZimoState { Menqian(MenqianWaitingZimo), Fulou(FulouWaitingZimo), Riichi(RiichiWaitingZimo) }
pub enum AfterZimoState { Menqian(MenqianAfterZimo), Fulou(FulouAfterZimo), Riichi(RiichiAfterZimo) }

WaitingZimo::state(self) -> WaitingZimoState
AfterZimo::state(self) -> AfterZimoState

MenqianWaitingZimo::fulou(self, Call) -> Hand
FulouWaitingZimo::fulou(self, Call) -> Hand
MenqianAfterZimo::dapai(self, Discard, DiscardKind) -> WaitingZimo
MenqianAfterZimo::gang(self, Ankan) -> WaitingZimo
FulouAfterZimo::dapai(self, Discard) -> WaitingZimo
FulouAfterZimo::gang(self, Kan) -> WaitingZimo
RiichiAfterZimo::dapai(self) -> WaitingZimo      // ツモ切り
RiichiAfterZimo::gang(self) -> WaitingZimo       // ツモ牌の暗槓。4枚なければ panic
AfterFulou::dapai(self, Discard) -> WaitingZimo
```

`RiichiWaitingZimo` に操作はない。`WaitingZimo::fulou`、`AfterZimo::dapai`・`gang` は消す。

**Interfaces — Produces（`hand.rs` の `pub(crate)`）:** 通知や候補の値で手牌を進める分岐を、ここに集める。型にない操作は panic する。

```rust
fn dapai_shoupai(hand: Hand, discard: Discard, kind: DiscardKind) -> WaitingZimo
fn fulou_shoupai(hand: WaitingZimo, call: Call) -> Hand
fn gang_shoupai(hand: AfterZimo, kan: Kan) -> WaitingZimo
```

- [ ] **Step 1: テストを書き換える（`hand.rs`）**
  - `StateOps` の `dapai`・`fulou`・`gang` は、上の3関数を呼ぶ。`mod tests` と `choice.rs` のテストで、消すメソッドを直接呼ぶ所も同じ。
  - `fulou_after_riichi_is_not_checked`、`dapai_after_riichi_may_discard_from_hand` を消す。
  - `ankan_is_allowed_in_riichi` は、`"m111p456s789z4567m1*"` に `gang(kan("m1111"))` をして `"p456s789z4567*,m1111"` にする。
  - 次を足す。

```rust
#[test]
fn state_follows_the_melds_and_riichi() {
    let state = |s| testing::waiting_zimo(s).state();
    assert!(matches!(state("m123p456s789z1122"), WaitingZimoState::Menqian(_)));
    assert!(matches!(state("m123p456s789z1,z222="), WaitingZimoState::Fulou(_)));
    assert!(matches!(state("m123p456s789z1122*"), WaitingZimoState::Riichi(_)));
    let state = |s| testing::after_zimo(s).state();
    assert!(matches!(state("m123p456s789z11223"), AfterZimoState::Menqian(_)));
    assert!(matches!(state("m123p456s789z12,z333="), AfterZimoState::Fulou(_)));
    assert!(matches!(state("m123p456s789z11223*"), AfterZimoState::Riichi(_)));
}

#[test]
fn ankan_only_hand_is_menqian() {
    let state = testing::after_zimo("m123p456s789z12,z3333").state();
    assert!(matches!(state, AfterZimoState::Menqian(_)));
}

#[test]
fn riichi_gang_takes_the_red_five() {
    let AfterZimoState::Riichi(h) = testing::after_zimo("m555p456s789z4455m0*").state() else {
        panic!("リーチ中ではない");
    };
    assert_eq!(Hand::from(h.gang()), hand("p456s789z4455*,m5550"));
}

#[test]
fn dapai_after_riichi_discards_the_drawn_red_five() {
    let h = after("m123p456s789z1122m0*", |h| {
        h.dapai(tsumogiri("m0"), DiscardKind::Normal)
    });
    assert_eq!(h, hand("m123p456s789z1122*"));
}

#[test]
fn operations_missing_from_the_state_panic() {
    let riichi_draw = "m111p456s789z4567m1*";
    assert!(panics("m123p456s789z4567*", |h| h.fulou(call("m1-23"))));
    assert!(panics(riichi_draw, |h| h.dapai(discard("z4"), DiscardKind::Normal)));
    assert!(panics(riichi_draw, |h| h.dapai(tsumogiri("m1"), DiscardKind::Riichi)));
    assert!(panics("m1111p456s789z4567*", |h| h.gang(kan("m1111"))));
    assert!(panics("m123p456s789z12,z333=", |h| h.dapai(discard("z1"), DiscardKind::Riichi)));
}
```

- [ ] **Step 2:** `cargo test --locked -p mahjong-core` がコンパイルに失敗すること。
- [ ] **Step 3:** 型と3関数を実装し、呼び出し元を置き換える。
  - `board.rs` の `dapai_shoupai`・`fulou_shoupai`・`gang_shoupai` と `game/ju.rs` の `dapai_hand` は、状態の確認だけを残して3関数を呼ぶか、3関数で置き換えて消す。
  - `choice.rs`・`cpu.rs`・`cpu/`・`game/`・`board.rs::without_winning_tile` の、消したメソッドの呼び出しは3関数にする。
- [ ] **Step 4:** `cargo fmt --check && cargo test --locked && cargo clippy --locked --all-targets -- -D warnings` が通ること。失敗するテストがリーチ中の手出しに頼っていたら、表記か打牌を直す。
- [ ] **Step 5:** コミット: `refactor(core): split the hand states by riichi and open melds`

### Task 3: 計画の手牌の操作の説明を直す

**Files:** Modify: `docs/superpowers/plans/2026-12-14-game-and-cpu.md`（Task 1 の Interfaces の、手牌の型の項）

- [ ] **Step 1:** 状態を進める操作の説明を、Task 2 の公開の Interfaces に合わせる。
- [ ] **Step 2:** コミット: `docs: update the hand operations in the game plan`

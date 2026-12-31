# 不正な手牌を型で表せないようにする Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** リーチと副露が矛盾する手牌や、あり得ない状態の手牌を、値として表せなくする（issue 61）。

**Architecture:** 型・操作・読み取りの定義は Spec にある。先に `HandBody` を trait にし、次にデータと遷移を分ける。

**Tech Stack:** Rust（`crates/core`、`crates/wasm`）

**Spec:** `docs/superpowers/specs/2026-12-31-riichi-hand-type-design.md`

## Global Constraints

- 完了の前に `cargo fmt --check`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings` を通す。`web/` で `npm test`、`npm run typecheck`、`npm run build` も通す。
- コミットは Conventional Commits の件名だけ。trailer を付けない。
- コミットの前に `check-names` で名前を確かめる。
- PR は2つ。Task 1 が PR 1（設計書とこの計画を含む）。PR 1 がマージされてから、`origin/main` から Task 2・3 の PR 2 を作る。

## Review Focus

- 暗槓だけの手は門前で、リーチを宣言できる（`ankan_only_hand_is_menqian`）。
- 門前から大明槓した手は、リーチできない型になる（`daiminkan_opens_the_hand`）。
- 暗槓のあとにチーした手の表記が、面子の順を保って往復する（`meld_order_survives_opening`）。
- リーチ中の赤5の暗槓とツモ切り（`riichi_gang_takes_the_red_five`、`riichi_discards_the_drawn_red_five`）。
- 型にない操作の通知は、値を捨てて進めず panic する（`operations_missing_from_the_state_panic`）。

---

### Task 1: `HandBody` を読み取りの trait にする

**Files:** Modify: `crates/core/src/hand.rs`、`lib.rs`、`xiangting.rs`、`hule.rs`、`hule/hudi.rs`、`cpu/player_0201.rs`、`suanpai.rs`、`crates/wasm/src/notation.rs`、ほかコンパイラが指す読み取り元

**Interfaces — Produces:** Spec の「読み取り」の trait。このタスクでは共通の構造体を残し、`WaitingZimo`・`AfterZimo`・`AfterFulou`・`Hand` が実装する。

- [ ] **Step 1:** その形にする。振る舞いは変えないので、テストは足さず、期待値も変えない。
- [ ] **Step 2:** Global Constraints の確認がすべて通ること。
- [ ] **Step 3:** コミット: `refactor(core): read hands through a trait`

### Task 2: データと遷移を状態ごとの型に分ける

**Files:** Modify・Test: `crates/core/src/hand.rs`。Modify: `lib.rs`、`board.rs`、`choice.rs`、`cpu.rs`、`cpu/`、`game/`、`message.rs`

**Interfaces:** Task 1 の `HandBody` を使い、Spec の「型」「遷移」を作る。

- [ ] **Step 1: テストを書き換える（`hand.rs`）**
  - `StateOps` の `dapai`・`fulou`・`gang` は3関数を呼ぶ。消すメソッドを直接呼ぶテストも同じ。
  - `fulou_after_riichi_is_not_checked`、`dapai_after_riichi_may_discard_from_hand` を消す。
  - `ankan_is_allowed_in_riichi` は `"m111p456s789z4567m1*"` に `gang(kan("m1111"))` をして `"p456s789z4567*,m1111"` にする。
  - 次を足す。

```rust
#[test]
fn notation_picks_the_state() {
    let state = testing::waiting_zimo;
    assert!(matches!(state("m123p456s789z1122"), WaitingZimo::Menqian(_)));
    assert!(matches!(state("m123p456s789z1,z222="), WaitingZimo::Fulou(_)));
    assert!(matches!(state("m123p456s789z1122*"), WaitingZimo::Riichi(_)));
}

#[test]
fn notation_without_a_state_is_rejected() {
    for s in ["m123p456s789z45*,m1111,", "m123p456s789z45,m1111,"] {
        assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
    }
}

#[test]
fn riichi_declaration_moves_to_riichi() {
    let AfterZimo::Menqian(h) = testing::after_zimo("m123p456s789z11223") else {
        panic!("門前ではない");
    };
    assert!(matches!(
        h.dapai(discard("z3"), DiscardKind::Riichi),
        WaitingZimo::Riichi(_)
    ));
}

#[test]
fn ankan_only_hand_is_menqian() {
    assert!(matches!(testing::after_zimo("m123p456s789z12,z3333"), AfterZimo::Menqian(_)));
}

#[test]
fn daiminkan_opens_the_hand() {
    let h = after("m123p456s789z1112", |h| h.fulou(call("z1111=")));
    assert!(matches!(h, Hand::WaitingZimo(WaitingZimo::Fulou(_))));
}

#[test]
fn meld_order_survives_opening() {
    let h = after("m23p456s789z44,z1111", |h| h.fulou(call("m1-23")));
    assert_eq!(h, hand("p456s789z44,z1111,m1-23,"));
    assert_eq!(h.to_notation(), "p456s789z44,z1111,m1-23,");
}

#[test]
fn riichi_gang_takes_the_red_five() {
    let h = after("m555p456s789z4455m0*", |h| h.gang(kan("m5550")));
    assert_eq!(h, hand("p456s789z4455*,m5550"));
}

#[test]
fn riichi_discards_the_drawn_red_five() {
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
- [ ] **Step 3:** 型と3関数を実装し、呼び出し元を置き換える。`from_notation` の doc コメントの `Err` の条件も直す。
- [ ] **Step 4:** Global Constraints の確認がすべて通ること。
- [ ] **Step 5:** コミット: `refactor(core): give each hand state its own data`

### Task 3: 以前の計画の手牌の説明を直す

**Files:** Modify: `docs/superpowers/plans/2026-12-14-game-and-cpu.md`（Task 1 の Interfaces の、手牌の型の項）

- [ ] **Step 1:** 型と操作の説明を、Task 1・2 の公開の Interfaces に合わせる。
- [ ] **Step 2:** コミット: `docs: update the hand types in the game plan`

# ルール設定の画面 実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 電脳麻将と同じルール設定の画面を追加し、保存したルールで対局できるようにする。

**Architecture:** 画面は、電脳麻将と同じ形の JSON を `localStorage` の `Majiang.rule` に保存する。開始の画面がそれを読んで `new Game(seed, rule)` に渡し、`crates/wasm` の `notation.rs` が `mahjong_core::rule::Rule` に変換する。設定画面は別ページ `rule.html`。

**Tech Stack:** Rust（serde、tsify、wasm-bindgen）、TypeScript、Vite、Vitest（happy-dom）

**Spec:** `docs/superpowers/specs/2026-12-26-rule-settings-design.md`

## Global Constraints

- 1タスク = 1PR。Task 2 は、Task 1 の PR がマージされてから始める。
- コミットは Conventional Commits の件名だけ（trailer も付けない）。
- 名前は電脳麻将に揃える（`set_form`、`get_form`、`repair_point` など）。
- 不正な値は `Err`。
- `i18n` の `Dictionary` はひらがなと数字だけ。漢字は設定画面の文言だけで、`Dictionary` に入れない。
- 完了の前に `cargo fmt --check`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings`。`web/` で `npm test`、`npm run typecheck`、`npm run build`。

## Review Focus

1. 保存されたルールが壊れている（JSON でない、型が違う、`場数: 3`）→ 初期値で対局が始まる（Task 1）。
2. 順位点が `"+30.0"` や `"12.25"` → `+` は受け付ける。小数2桁は、対局へ渡すと `Err`、画面では1桁に補正する（Task 1・2）。
3. 配給原点が空・0・負・数でない・99999を超える → 画面で `25000` に戻る（Task 2）。
4. 一部の項目だけが保存されている → 残りは初期値（Task 1・2）。
5. `localStorage` が使えない → 設定画面は開き、対局は初期値で始まる（Task 1・2）。

---

### Task 1: 保存されたルールで対局する

**Files:**
- Modify: `crates/core/src/rule.rs`, `crates/core/src/game/last.rs`（テスト）
- Modify: `crates/wasm/src/notation.rs`, `crates/wasm/src/game.rs`, `crates/wasm/src/lib.rs`
- Create: `web/src/saved_rule.ts`, `web/tests/saved_rule.test.ts`
- Modify: `web/src/main.ts`

**Interfaces:**
- Produces:
  - `notation::Rule`: 全項目が `Option`。`serde(rename)` で電脳麻将の項目名（`配給原点`、`順位点`、`赤牌` など28項目）。知らない項目は無視する。
  - `notation::rule(&notation::Rule) -> Result<mahjong_core::rule::Rule, notation::RuleError>`（`RuleError` は不正な項目名を持つ）
  - `Table::new(rule: mahjong_core::rule::Rule, seed: Seed)`
  - wasm: `new Game(seed: bigint, rule?: wire.Rule)`。不正なルールは例外。
  - `web/src/saved_rule.ts`: `saved_rule(): wire.Rule | undefined`、`new_game<T>(create: (rule?: wire.Rule) => T): T`

- [ ] **Step 1: 順位点の初期値のテストを直す。** `rule.rs` の `defaults_match_majiang_rule_js` の期待値を `Tenths(200)`・`Tenths(100)`・`Tenths(-100)`・`Tenths(-200)` にする。`cargo test --locked -p mahjong-core` が FAIL することを確かめる。
- [ ] **Step 2: `Rule::default()` を直す。** `last.rs` の、整数の順位点を前提にする3つのテスト（`jieju_rounds_the_points_when_the_rank_points_are_whole`、`jieju_rounds_negative_points_half_up`、`jieju_puts_a_tie_in_favour_of_the_seat_nearer_to_qijia`）は、`Whole(20, 10, -10, -20)` の `Rule` を作るヘルパー `whole_rank_points()` を使う。期待値は変えない。`cargo test --locked` が PASS。
- [ ] **Step 3: コミット** `fix(core): keep the decimal point in the default rank points`
- [ ] **Step 4: 変換のテストを書く**（`notation.rs`）。入力は JSON から `serde_json` で作る。
  - `an_empty_rule_is_the_default`: `{}` → `Rule::default()`
  - `a_rule_reads_every_item`: 28項目すべてを初期値と違う値にした JSON → 対応する全フィールドを比べる
  - `rank_points_accept_a_plus_sign`: `["+30","+10","-10","-30"]` → `Whole`、`["+30.0",…]` → `Tenths(300)` ほか
  - `a_bad_value_is_an_error`: `場数: 3`、`喰い替え許可レベル: 3`、`最大同時和了数: 0`、`連荘方式: 4`、`延長戦方式: 4`、`リーチ後暗槓許可レベル: 3`、`赤牌.m: 5`、`配給原点: 2147483648`、`順位点: ["12.25",…]`、`順位点: ["",…]`、順位点の絶対値が `3000` を超える値 → それぞれ、項目名を持つ `RuleError`
- [ ] **Step 5: `notation::Rule` と `notation::rule` を実装する。** 数値コードは 喰い替え `0,1,2` = `Forbidden, Suji, SujiAndGenbutsu`、場数 `0,1,2,4` = `OneRound, East, EastSouth, Full`、他は `rule.rs` の variant の順（最大同時和了数は `1` から）。テストが PASS。
- [ ] **Step 6: `Table::new` と `Game::new` にルールを渡す。** 既存のテストは `Rule::default()` を渡す。テストを1つ足す: `a_match_follows_the_rule`（`配給原点: 30000` で、最初の配牌の `defen` が `[30000; 4]`）。テストの `play` はルールを引数にし、`every_match_finishes_without_showing_the_other_hands` と `every_offered_reply_is_accepted` を、初期値・Mリーグルール・Classicルールで回す。2つのプリセットは、電脳麻将の `src/js/conf/rule.json` の JSON をそのまま `notation::rule` に通して作る。失敗したら、直す前に依頼者に伝える。
- [ ] **Step 7: コミット** `feat(wasm): take the rule when a match is made`
- [ ] **Step 8: `saved_rule.test.ts` を書く。**

```ts
it('has no rule when nothing is saved', () => expect(saved_rule()).toBeUndefined());
it('reads Majiang.rule', () => {
  localStorage.setItem('Majiang.rule', '{"場数":1}');
  expect(saved_rule()).toEqual({ 場数: 1 });
});
it.each(['{', 'null', '3', '[]'])('ignores the saved %s', (stored) => { /* toBeUndefined */ });
it('has no rule when localStorage throws', () => { /* vi.stubGlobal、toBeUndefined */ });
it('falls back to the default rule when the saved one is refused', () => {
  localStorage.setItem('Majiang.rule', '{"場数":3}');
  const create = vi.fn((rule?: unknown) => {
    if (rule) throw new Error('場数');
    return 'game';
  });
  expect(new_game(create)).toBe('game');
  expect(create).toHaveBeenLastCalledWith(undefined);
});
```

- [ ] **Step 9: `saved_rule.ts` を実装し、`main.ts` の対局の作成を `new_game((rule) => new Game(seed, rule))` にする。** 種は、呼び出しの前に1回だけ作る。`web/` の3コマンドが PASS。
- [ ] **Step 10: 動かして確かめる。** `TILES_DIR` と `SOUNDS_DIR` を指定して `npm run dev` し、開発者ツールから `Majiang.rule` に `{"配給原点":30000}` を入れて「はじめる」。持ち点が 30000 で始まる。
- [ ] **Step 11: コミット** `feat(web): play with the saved rule`

---

### Task 2: ルール設定の画面

**Files:**
- Create: `web/rule.html`, `web/src/rule.ts`（画面の動き）, `web/src/rule_page.ts`（起動）, `web/src/conf/rule.json`, `web/src/i18n/rule_en.ts`, `web/src/style/rule.css`, `web/tests/rule.test.ts`
- Modify: `web/index.html`, `web/src/main.ts`, `web/src/i18n/{index,ja,en}.ts`, `web/vite.config.ts`, `README.md`

**Interfaces:**
- Consumes: `localStorage` の `Majiang.rule`、`wire.Rule`、`loadPai()`
- Produces: `rule.ts` の `set_form(form, rule)`、`get_form(form): wire.Rule`、`round_point(p, round): string`、`repair_point(form)`、`repair_gang(form)`、`repair_damanguan(form)`、`setup(root: HTMLElement): void`

移植元は、電脳麻将の `src/html/inc/rule.pug`、`src/js/rule.js`、`src/js/conf/rule.json`、`src/css/rule.styl`。移したファイルには、他の移植ファイルと同じ著作権の行を付ける。

- [ ] **Step 1: `rule.html` と `conf/rule.json` を移す。** `rule.pug` の `name`・`value`・並びのまま。文言の要素には `data-i18n="<日本語の文言>"` を付ける。赤牌の絵は空の要素にして、起動時に `loadPai()` の `m0`・`p0`・`s0` を入れる。開始の画面へ戻るリンク（`href="/"`）を置く。`viewport` は `width=device-width, initial-scale=1`。
- [ ] **Step 2: `rule.test.ts` を書く。** `rule.html?raw` を読み込む。
  - `shows the default rule`: 保存がないとき、`get_form` が `majiang-core` の `rule.js` の初期値と一致（順位点は `['20.0','10.0','-10.0','-20.0']`）
  - `saves every item as Majiang does`: Mリーグルールを読込んで「変更」→ 保存値が `conf/rule.json` の値と一致
  - `lays a partly saved rule over the defaults`
  - `shows the default rule when the saved one is broken or localStorage throws`
  - `rounds the rank points to one decimal`: `12.25` → 小数1桁、`abc` → `0.0`、絶対値が `1000` を超える値 → `0.0`、1着は他の3つの符号を反転した和（`0.1`・`0.2`・`-0.4` → `+0.1`）
  - `drops the decimals when rounding is checked`: `12.5` にしてチェック → 4つとも小数点がない
  - `restores the starting points`: `''`、`0`、`-1`、`12.5`、`abc`、`100000` → `25000`
  - `resets a red tile count out of range`: `5`、`-1`、`abc` → `0`
  - `disables what depends on another item`: 裏ドラなし → カン裏が無効で「なし」、カンドラなし → 後乗せが無効で外れる、役満の複合なし → ダブル役満が無効で「なし」
  - `offers the custom rule only when one is saved`
  - `has English for every label`: すべての `data-i18n` が `rule_en.ts` にある
  - `asks before leaving with unsaved changes`: 変更後の `beforeunload` は `defaultPrevented`、「変更」の後は違う
- [ ] **Step 3: `rule.ts`、`rule_page.ts`、`rule_en.ts` を実装する。** `rule.js` を jQuery なしで移す。違いは3つ。`round_point` は、四捨五入するときに小数を実際に落とす。配給原点は1〜99999の整数だけを受ける。順位点は小数1桁に丸め（1着の和も）、2〜4着は絶対値 `1000` までにする。`document.documentElement.lang` が `en` なら、`data-i18n` の要素を英語にする。保存せずに離れるときは `beforeunload` で確認する。`localStorage.setItem` が失敗したら、「ルールを変更しました。」を出さない。テストが PASS。
- [ ] **Step 4: コミット** `feat(web): add the rule settings page`
- [ ] **Step 5: 開始の画面のボタンを足す。** `Dictionary` に `rule: string`（ja `るーる`、en `Rules`）。`index.html` の「はじめる」の次に `<button type="button" class="rule">`、押すと `rule.html` へ移る。`vite.config.ts` に `rule.html` をビルドの入口として足す（指定の形は Vite の公式の文書で確かめる）。3コマンドが PASS し、`web/dist/rule.html` がある。
- [ ] **Step 6: ブラウザで確かめる。** `TILES_DIR` と `SOUNDS_DIR` を指定して起動する。赤牌の欄は、`TILES_DIR` ありとなしの両方で見る。「るーる」→ 東風戦にして「変更」→ 戻る → 「はじめる」で東風戦になる。幅 375px でも項目が読める。言語が English なら英語で出る。
- [ ] **Step 7: コミット** `feat(web): open the rule settings from the title`
- [ ] **Step 8: README に「るーる」の画面を書き、コミット** `docs(readme): describe the rule settings`
- [ ] **Step 9: Issue #40 の「ルールの設定画面（計画で「作らない」）」を、`rule.html` があることに合わせて直す。**

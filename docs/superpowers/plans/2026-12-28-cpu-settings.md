# CPU の設定画面 実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** みぎ・まえ・ひだりの席ごとに CPU を選ぶ画面を追加し、次の対局から使う。

**Architecture:** 画面は `localStorage` の `Majiang.cpus` に保存する。開始の画面がそれを読んで `new Game(seed, rule, cpus)` に渡し、`crates/wasm` が席ごとに `cpu::Player` を作る。設定画面は別ページ `cpu.html`。`crates/core` は変えない。

**Tech Stack:** Rust（serde、tsify、wasm-bindgen）、TypeScript、Vite、Vitest（happy-dom）

**Spec:** `docs/superpowers/specs/2026-12-28-cpu-settings-design.md`

## Global Constraints

- 1タスク = 1PR。コミットは Conventional Commits の件名だけ（trailer も付けない）。
- CPU の種類は `enum`。初期値は3席とも `0201`。
- 表示名は `0102` が「かめ」（en: Tortoise）、`0201` が「きつね」（en: Fox）。
- `i18n` の `Dictionary` はひらがなと数字だけ。漢字は設定画面の文言だけで、`Dictionary` に入れない。
- 完了の前に `mise run check`。
- 名前: 電脳麻将には、席ごとの CPU の選択も、その保存キーもない（`Majiang/src/js/index.js` は3席とも `Majiang.AI`）。版は `majiang-ai` の `legacy/player-0102` のように番号で呼ぶので、値は `"0102"`・`"0201"`、variant は `Player0102`・`Player0201`。`Cpu`・`Cpus`・`Majiang.cpus`・`cpu.html` は独自の名前。

## Review Focus

1. 保存した内容が壊れている（JSON でない、オブジェクトでない）→ 例外で止まる。
2. 一部の席がない、知らない CPU の値がある → 例外で止まる。
3. `localStorage` が使えない → 読み取りの例外で止まる。保存に失敗したら「変更しました」を出さない。
4. 英語表示 → プルダウンの名前と説明も英語になる。

---

### Task 1: 席ごとの CPU の選択

**Files:**
- Modify: `crates/wasm/src/notation.rs`, `crates/wasm/src/game.rs`, `crates/wasm/src/lib.rs`
- Create: `web/cpu.html`, `web/src/cpu_page.ts`, `web/src/cpu.ts`, `web/src/saved_cpus.ts`, `web/src/cpus.ts`, `web/src/i18n/cpu_en.ts`
- Modify: `web/src/main.ts`, `web/index.html`, `web/src/i18n/{index,ja,en}.ts`, `web/vite.config.ts`, `README.md`, `docs/superpowers/specs/2026-12-13-mahjong-design.md`
- Test: `crates/wasm/src/game.rs`（`mod tests`）, `web/tests/saved_cpus.test.ts`, `web/tests/cpu.test.ts`

**Interfaces:**
- Produces（`notation.rs`、`Rule` と同じ derive に加えて `Copy`。`Cpus` は `#[serde(default)]`）:
  - `pub enum Cpu { #[serde(rename = "0102")] Player0102, #[default] #[serde(rename = "0201")] Player0201 }`
  - `pub struct Cpus { pub xiajia: Cpu, pub duimian: Cpu, pub shangjia: Cpu }`（`Default`）
- `Table::new(rule: Rule, seed: Seed, cpus: Cpus) -> Table`。席は `[Human, xiajia, duimian, shangjia]` の順。
- `Game::new(seed: u64, rule: Option<Ts<notation::Rule>>, cpus: Option<Ts<notation::Cpus>>)`
- `cpus.ts`: `export const CPUS: Record<wire.Cpu, Record<Lang, { name: string; description: string }>>`。CPU の一覧はここだけに置く。`saved_cpus.ts` はこのキーで値を検査し、`cpu.ts` はここから `option` を作る。
- `saved_cpus.ts`: `saved_cpus(): Required<wire.Cpus>`（保存がなければ初期値。壊れた内容と、読めないときは例外）
- `cpu.ts`: `setup(root: HTMLElement): void`

- [ ] **Step 1: Rust の失敗するテストを書く**

`game.rs` の `mod tests` の `play` に `cpus: Cpus` の引数を足し、既存の呼び出しには `Cpus::default()` を渡す。

```rust
#[test]
fn each_seat_plays_with_its_cpu() {
    let cpus = Cpus { xiajia: Cpu::Player0201, duimian: Cpu::Player0102, shangjia: Cpu::Player0102 };
    let mut callers = std::collections::BTreeSet::new();
    for seed in 0..20 {
        for output in play(&Rule::default(), cpus, seed, |_, replies| pass(replies)) {
            for event in output.events {
                if let Msg::Fulou { l, .. } = event.msg {
                    callers.insert(event.board.player_id[usize::from(l)]);
                }
            }
        }
    }
    // 0102 は鳴かないので、鳴くのは下家だけ
    assert_eq!(callers.into_iter().collect::<Vec<_>>(), [1]);
}
```

- [ ] **Step 2: 失敗を確かめる**

Run: `cargo test --locked -p mahjong-wasm each_seat_plays_with_its_cpu`
Expected: コンパイルエラー（`Cpus` がない）

- [ ] **Step 3: Interfaces のとおりに `Cpu`・`Cpus`・`Table::new`・`Game::new` を実装する**

`cpus` を省けば `Cpus::default()`。

- [ ] **Step 4: 成功を確かめてコミット**

テストの `callers` が空なら、seed の範囲を広げる（期待値は緩めない）。

Run: `cargo test --locked && cargo clippy --locked --all-targets -- -D warnings && cargo fmt --check`
Expected: すべて成功

```bash
git add crates/wasm/src
git commit -m "feat(wasm): choose the CPU of each seat"
```

- [ ] **Step 5: 画面の失敗するテストを書く**

`saved_cpus.test.ts`:

```ts
describe('saved_cpus', () => {
  it('uses 0201 for every seat when nothing is saved', () => {
    expect(saved_cpus()).toEqual({ xiajia: '0201', duimian: '0201', shangjia: '0201' });
  });

  it('reads the saved CPU of each seat', () => {
    localStorage.setItem('Majiang.cpus', '{"xiajia":"0102","duimian":"0201","shangjia":"0102"}');
    expect(saved_cpus()).toEqual({ xiajia: '0102', duimian: '0201', shangjia: '0102' });
  });

  it.each([
    '{',
    'null',
    '3',
    '[]',
    '{"xiajia":"0102","duimian":"0201"}',
    '{"xiajia":"0102","duimian":"9999","shangjia":"0201"}',
    '{"xiajia":"0102","duimian":"0201","shangjia":"toString"}',
  ])('throws on the saved %s', (stored) => {
    localStorage.setItem('Majiang.cpus', stored);
    expect(() => saved_cpus()).toThrow();
  });

  it('throws when localStorage throws', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('denied');
      },
      clear: () => {},
    });
    expect(() => saved_cpus()).toThrow('denied');
  });
});
```

`cpu.test.ts`（`rule.test.ts` と同じく `../cpu.html?raw` を読み込んで `setup` する `open()` を使う）:

```ts
const select = (seat: string) => document.querySelector<HTMLSelectElement>(`select[name="${seat}"]`)!;
const description = (seat: string) => select(seat).parentElement!.querySelector('.description')!.textContent;
const choose = (seat: string, value: string) => {
  select(seat).value = value;
  select(seat).dispatchEvent(new Event('change', { bubbles: true }));
};
const submit = () => document.querySelector<HTMLButtonElement>('button[type="submit"]')!.click();

it('offers the CPUs by name for every seat', () => {
  open();
  for (const seat of ['xiajia', 'duimian', 'shangjia']) {
    expect([...select(seat).options].map((o) => [o.value, o.textContent])).toEqual([['0102', 'かめ'], ['0201', 'きつね']]);
    expect(select(seat).value).toBe('0201');
    expect(description(seat)).toBe('役があるときに鳴き、リーチには守る');
  }
});
it('describes the chosen CPU', () => {
  open();
  choose('duimian', '0102');
  expect(description('duimian')).toBe('鳴かない。リーチには守る');
});
it('saves the choice and shows it next time', () => {
  open();
  choose('xiajia', '0102');
  submit();
  expect(JSON.parse(localStorage.getItem('Majiang.cpus')!)).toEqual({ xiajia: '0102', duimian: '0201', shangjia: '0201' });
  open();
  expect(select('xiajia').value).toBe('0102');
});
it('says nothing was changed when it cannot save', () => {
  vi.stubGlobal('localStorage', { getItem: () => null, setItem: () => { throw new Error('denied'); }, clear: () => {} });
  open();
  submit();
  expect(document.querySelector('.message')!.classList.contains('hide')).toBe(true);
});
it('speaks English', () => {
  document.documentElement.lang = 'en';
  open();
  expect(select('xiajia').options[0].textContent).toBe('Tortoise');
  expect(description('xiajia')).toBe('Calls when it keeps a yaku; defends against riichi');
});
```

- [ ] **Step 6: 失敗を確かめる**

Run: `cd web && npm test`
Expected: `saved_cpus` と `cpu` のテストが、モジュールがなくて失敗

- [ ] **Step 7: 画面を実装する**

- `cpu.html`: `rule.html` と同じ構成（`body.rule`、`form.rule`、`nav` の「もどる」、`.message`、「変更」）。見出しは「CPU の設定」、メッセージは「CPU の設定を変更しました。」。席は「みぎ」「まえ」「ひだり」の `dt` と、`select[name=xiajia|duimian|shangjia]` と `.description`。
- `cpus.ts`: `0102` は「かめ」「鳴かない。リーチには守る」（en: `Tortoise`、`Never calls; defends against riichi`）。`0201` は「きつね」「役があるときに鳴き、リーチには守る」（en: `Fox`、`Calls when it keeps a yaku; defends against riichi`）。
- `cpu.ts`: `option` は `CPUS` から作り、CPU を足すときに HTML を直さずに済むようにする。翻訳・保存・未保存の確認は `rule.ts` の `setup` と同じ形。見出しなど固定の文言の英語は `cpu_en`（`rule_en` と同じく日本語がキー）。
- `cpu_page.ts`: `./i18n` を読み込み、`setup(document.body)` を呼ぶ。
- `vite.config.ts`: `input` に `cpu.html` を足す。
- `index.html` の `.menu` の `.rule` の後ろに `button.cpu`。`Dictionary` に `cpu`（ja: `こんぴゅーたー`、en: `CPU`）。`main.ts` は `label()` と `onclick`（`cpu.html`）を足し、`new_game((rule) => new Game(seed, rule, cpus))` に `saved_cpus()` の値を渡す。`rule` が拒まれた再試行でも同じ `cpus` を使う。
- `2026-12-13-mahjong-design.md`: 「ルール設定の画面だけは…漢字を使う」を、ルール設定と CPU の設定の画面に直す。
- `README.md`: 「ルール設定」の後ろに、CPU の設定の開き方と2つの CPU を書く。

- [ ] **Step 8: 全体を確かめる**

Run: `mise run check`
Expected: すべて成功

Run: `mise run dev` で開き、開始の画面 → こんぴゅーたー → 変更 → もどる → はじめる、を操作する。
Expected: 選択が残り、対局が始まる。キー操作でも開始の画面のボタンを選べる。

- [ ] **Step 9: コミット**

```bash
git add web README.md docs/superpowers/specs/2026-12-13-mahjong-design.md
git commit -m "feat(web): add the CPU settings screen"
```

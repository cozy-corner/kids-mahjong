# WASM の公開口・Web UI・牌画像・日本語/英語 実装計画（計画3）

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 計画2の `Game`・CPU を、5〜6歳の子供がブラウザで1人で遊べるようにする。

**Architecture:** 電脳麻将のネット対戦のクライアント（`Majiang` の `src/js/netplay.js`）の形にする。人間の席は通知を受け、自分の卓（`board::Board`）を持ち、画面はその卓だけを描く。サーバーの位置に、`Game` を包んだ WASM（`crates/wasm`）を置く。画面（`web/`）は `majiang-ui` の `lib/` のモジュールと1対1に作り、受け渡す通知・返答・卓の形も電脳麻将に倣う。

**Tech Stack:** Rust（edition 2024）、`wasm-bindgen`、`tsify` 0.5（`Ts<T>` を使う）、`serde`。TypeScript、Vite 8、vitest（DOM は happy-dom）。jQuery は使わない。

**Spec:** `docs/superpowers/specs/2026-12-13-mahjong-design.md`

**参照する電脳麻将（MIT）:** `~/ghq/github.com/kobalab/` の `majiang-ui/lib/`、`Majiang/src/{js,html/inc,css}/`、`majiang-core/lib/game.js`。各タスクは、対応するファイルを読んでから始める。

## Global Constraints

- 画面は、人間の席に届く通知と、その席の `Board` だけを受け取る。他家の手牌と山は渡さない。
- 画面にルールを持たせない。返せる返答は Rust が決める。ボタン・× などの見せ方と操作は画面が決め、`crates/` には持ち込まない。
- `core` は文字を持たず、依存を増やさず、時間を持たない。`serde`・`tsify` は `crates/wasm` だけに入れる。
- JS から来る値（返答）は、`Tile::parse`・`Meld::parse` など、検査する構築手段を通す。不正なら `Err`。
- 牌画像は、リポジトリ・git 履歴・公開用ビルドに入れない。置き場所は環境変数 `TILES_DIR`。ファイル名は `<牌>.<拡張子>`（裏面は `pai.<拡張子>`）。拡張子は `TILES_DIR` の `m1.*` から検出する。素材の情報（ファイル名・サイズ・枚数）と元の作品名を書かない。
- 表示は、日本語（ひらがなと数字と記号だけ）と英語。文言は `web/src/i18n/` だけに置く。
- `majiang-ui` の JavaScript・`Majiang` の CSS を書き直したファイルには、MIT の著作権表示を残す（`web/LICENSE-majiang`）。JavaScript はそのまま写さない。
- コミットは Conventional Commits の件名だけ。1タスク = 1PR。前のPRがマージされてから、次を始める。
- `crates/` に型・関数・フィールド・variant を足すタスクは、コミット前に `check-names` スキルを通す。
- Rust のタスクの完了は `cargo fmt --check`・`cargo test --locked`・`cargo clippy --locked --all-targets -- -D warnings`。`web/` のタスクの完了は、加えて `npm test`・`npm run typecheck`・`npm run build`。

## 電脳麻将と違う点

| 違い | 理由 |
|---|---|
| `Game` は WASM の中にあり、`step` で返答を受けて次の通知を返す | 設計書「コアの公開口」。`netplay.js` のソケットに当たる |
| 進行の間（`delay`・`dwell`・`speed`）を、`Game` ではなく `web/src/game.ts` が持つ | こちらの `Game` は時間を持たない同期の処理 |
| 発声を、`view.say` の呼び出しではなく `Step` の値で返す | `Game` が画面を持たない |
| `Player` が作る卓は、Rust の側にある。画面へは通知ごとに卓の写しを渡す | ルール判定と卓の組み立ては `core` にある。1回の呼び出しで複数の通知が届くので、通知ごとの卓が要る |
| `UI.Player` の `action_*` の「何ができるか」は Rust、ボタンとタップは `player.ts` | 画面にルールを持たせない |
| jQuery・pug・Stylus・webpack を使わず、TypeScript・HTML・CSS・Vite | 設計書は TypeScript。画面の依存を減らす |
| 返せる返答の一覧は `core` ではなく `crates/wasm` で作る。人間の席の型は `core` に足さない | 一覧は画面に渡すためだけの値。人間の席は、常に `Pending` を返すだけになる |
| ボタンは `tablet.styl`・`desktop.styl` より大きくする（幅800の盤で高さ64px以上） | 設計書「大きなひらがなのボタン」 |
| 牌は、画像が読めなければ仮牌。リポジトリに画像を置かない。本場・供託は、点棒（CSS で描く）と数で出す。アイコンは文字と CSS | 設計書「牌画像」 |
| 音・`timer` は作らない | 音は別の計画（音源のライセンスを決めてから）。持ち時間はネット対戦の機能 |
| 牌譜・解析・成績・エディタの画面、手牌公開の切り替えは作らない（ルール設定の画面は、この計画の後で作る） | 設計書のノンゴールか、子供が使わない |
| 終局の集計表は、画面が受けた通知の列から作る | 牌譜を保存しないが、`summary.js` と同じ表は出す |
| 名前の欄は「じぶん・みぎ・まえ・ひだり」 | ひらがなだけで表示する |
| キー操作に `h`・`j`・`k`・`l` と、スキップの `Esc` を足す | vim のキーでも選べるようにする。スキップは1回のキーで押せるようにする |
| 決定に `Space` を足し、選択は端で反対側へ回る（`selector.js` は `Enter` だけで、端で止まる） | 大きいキーでも決められる。端から反対側へ1回で移れる |
| 和了・流局・終局の画面のキー操作は、タップと同じ時から受ける（`player.js` はキーだけ 800ms 後） | タップとキーで条件を変えない |

## Review Focus

1. 子供が続けて何度もタップする。1つの問い合わせに送る返答は1回だけで、間（`say`・打牌の演出）の間のタップは何も送らない（Task 6）。
2. ダブロンは、両方の「ろん」が出てから、和了の画面が1つずつ出て、それぞれタップで進む（Task 1・7）。
3. 牌画像が一部だけある・裏面だけない。読めない牌だけが仮牌になる（Task 4）。
4. スマホを途中で縦にする・戻す。対局は続き、大きさが合い直る（Task 8）。
5. 言語は開始の画面で選ぶ。`localStorage` が使えなくても起動する（Task 6）。

## ファイル構成

```
crates/core/src/game*.rs                 Task 1（say）
crates/wasm/src/
  lib.rs        WASM に出す型と関数      Task 3
  notation.rs   電脳麻将の表記との変換    Task 2
  board.rs      画面に渡す卓             Task 2
  player.rs     返せる返答（action_*）   Task 3
  game.rs       Game と人間の席          Task 3
web/src/        （右は majiang-ui などの対応）
  i18n/{ja,en,index}.ts                  Task 4
  pai.ts        pai.js、loaddata.pug     Task 4
  shoupai.ts mianzi.ts he.ts shan.ts     Task 5
  board.ts fadein.ts                     Task 5
  player.ts     player.js                Task 6
  game.ts       game.js の進行の間        Task 6
  main.ts       netplay.js・index.js     Task 6
  dialog.ts summary.ts gamectl.ts        Task 7
  selector.ts   selector.js              Task 10
  scale.ts、style/*.css                  Task 5・8
```

## 境界の型（Task 2・3 が作り、Task 4〜7 が使う）

通知・返答・卓の形は、電脳麻将の `majiang-core` に倣う。牌は `m1`・`m0`・`z7`、打牌は `m1_*`（`_` ツモ切り、`*` リーチ）、面子は `m123-`・`z1111`・`m555=0`。席は `l`（門風 0〜3）と `id`（0〜3）。

```ts
type Msg =
  | { kaiju: { id: number; qijia: number } }
  | { qipai: { zhuangfeng: number; jushu: number; changbang: number; lizhibang: number;
               defen: number[]; baopai: string; shoupai: (Shoupai | null)[] } }   // 他席は null
  | { zimo: { l: number; p: string } } | { gangzimo: { l: number; p: string } }  // 他席の p は ''
  | { dapai: { l: number; p: string } }
  | { fulou: { l: number; m: string } } | { gang: { l: number; m: string } }
  | { kaigang: { baopai: string } }
  | { hule: { l: number; shoupai: Shoupai; baojia: number | null; fubaopai: string[] | null;
              fu?: number; fanshu?: number; damanguan?: number; defen: number;
              hupai: { name: YakuName; fanshu?: number; damanguan?: number }[]; fenpei: number[] } }
  | { pingju: { name: PingjuName; shoupai: (Shoupai | null)[]; fenpei: number[] } }
  | { jieju: { defen: number[]; rank: number[]; point: string[] } };

type Shoupai = { bingpai: string[]; zimo: string | null; fulou: string[]; lizhi: boolean }; // 伏せ牌は '_'
type Board = {
  zhuangfeng: number; jushu: number; changbang: number; lizhibang: number;
  defen: number[]; player_id: number[]; lunban: number;           // defen は id、他は l で引く
  shan: { paishu: number; baopai: string[]; fubaopai: string[] | null } | null;
  shoupai: Shoupai[]; he: string[][];                               // he は鳴かれた牌に + = -
};
type Reply = { hule: '-' } | { daopai: '-' } | { gang: string } | { fulou: string }
           | { dapai: string } | Record<string, never>;
type Utterance = { name: 'chi' | 'peng' | 'gang' | 'lizhi' | 'rong' | 'zimo'; l: number };
type StepOutput = { events: { msg: Msg; board: Board }[]; utterances: Utterance[];
                    replies: Reply[]; finished: boolean };   // replies は、返答を待っていなければ空
```

`YakuName`・`PingjuName` は、`crates/wasm` に定義する単位だけの enum（`tsify` で文字列の合併型になる）。`core` の `Yaku`・`PingjuKind` から、網羅する `match` で変換する。値を持つ役（役牌・海底/河底など）は、値ごとに1つの名前にする。

---

### Task 1: `Game` が発声を返す

**Files:**
- Modify: `crates/core/src/game.rs`、`crates/core/src/game/{zimo,dapai,ju}.rs`、`crates/core/src/lib.rs`

**Interfaces:**
- Produces: `pub enum Utterance { Chi, Peng, Gang, Lizhi, Rong, Zimo }`、`Step { delivered, utterances: Vec<(Wind, Utterance)>, state }`。`majiang-core` の `game.js` が `this.say(name, l)` を呼ぶ箇所と同じ条件・順で積む。

- [ ] **Step 1: テストを書く（`game.rs` の `mod tests`、既存の `wall` を使う）:** ツモ和了の `step` は `utterances == [(East, Zimo)]`、同じ `delivered` に `Hule`。リーチ宣言は `[(menfeng, Lizhi)]`。ダブロンは、最初の `Hule` が届く `step` の `utterances` が `Rong` 2件（打牌者から近い順）で、2件目の `Hule` の `step` は空。三家和は `Rong` 3件で、`Pingju`。チー・ポン・大明槓・暗槓・加槓・槍槓。発声のない打牌・ツモは空。
- [ ] **Step 2:** `cargo test --locked` が失敗することを確認する。
- [ ] **Step 3: 実装する。** `Shared` に `utterances` を足し、`delivered` と同じく `step` で取り出す。
- [ ] **Step 4:** Global Constraints の Rust の確認を通す。
- [ ] **Step 5: Commit:** `feat(core): report the calls of each step`

### Task 2: 通知と卓を電脳麻将の形にする

**Files:**
- Create: `crates/wasm/Cargo.toml`、`crates/wasm/src/{lib,notation,board}.rs`
- Modify: `crates/core/src/hand.rs`（`HandBody::concealed_tiles`・`drawn_tile` を `pub` にする）、`crates/core/src/board.rs`（`Board::id`・`is_dealt`・`OpenHand::has_zimo` を足す）、`crates/core/src/meld.rs`（`Relative::symbol` を `pub` にする）、`Cargo.toml`（member）、`AGENTS.md`（「型」の変換の置き場所に、WASM の境界は `crates/wasm/src/notation.rs` を足す）

**Interfaces:**
- Consumes: `mahjong_core` の `Message`・`Reply`・`Board`。
- Produces（crate 名 `mahjong-wasm`、`crate-type = ["cdylib", "rlib"]`。型は「境界の型」の節、Rust の型名は同じ）:
  - `notation::msg(&Message, own: Wind) -> Msg`。`own` は通知を受ける席の門風。
  - `notation::reply(&Reply) -> Result<mahjong_core::Reply, ParseError>`（境界の `Reply` は `notation::Reply` として受ける）
  - `board::board(&mahjong_core::Board) -> board::Board`。他席の `zimo` は、ツモ牌を持つ席（`OpenHand::has_zimo`）だけ `'_'`。配牌の前は `shan: null`、`shoupai`・`he` は空。

- [ ] **Step 1: テストを書く（各ファイルの `mod tests`）:**
  - `reply`: `{dapai:"m0_*"}` が、赤5のツモ切りのリーチ。`{gang:"m5550"}`・`{fulou:"z111="}` が、対応する `Kan`・`Call`。`{}` が `Reply::None`。`{dapai:"z8"}`・`{fulou:"m124-"}`・`{gang:"m123-"}` は `Err`。
  - `msg`: `ZimoAll::view_for` の他席の `p` が `""`。`QipaiAll::view_for` の他席の `shoupai` が `null`。通知の全 variant が変換できる。
  - `board`: 自席の `Shoupai` は、`bingpai` が理牌順（赤5は5の位置）でツモ牌を含まず、ツモ牌は `zimo`。ポンの直後の他席は `zimo: null`、ツモの直後は `"_"`。和了・流局で倒れた手牌が `shoupai` に出る。鳴かれた牌が `he` に向きの記号つきで残る。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。** 変換の関数は `wasm-bindgen` に依存させず、`cargo test` で走らせる。
- [ ] **Step 4:** Rust の確認を通す。
- [ ] **Step 5: Commit:** `feat(wasm): convert messages and boards to majiang notation`

### Task 3: 返せる返答と WASM の公開口

**Files:**
- Create: `crates/wasm/src/{player,game}.rs`、`crates/wasm/README.md`
- Modify: `crates/wasm/src/lib.rs`、`crates/wasm/Cargo.toml`（`tsify`・`wasm-bindgen` を足し、境界の型に derive を足す）、`.gitignore`（`web/src/generated/`）

**Interfaces:**
- Consumes: Task 1 の `Step::utterances`、Task 2 の変換、`player::Player::action`・`get_dapai`・`allow_lizhi`・`get_*_mianzi`・`allow_hule`・`allow_pingju`・`allow_no_daopai`、`cpu::Player<Player0201>`。
- Produces:
  - `player::replies(&mahjong_core::player::Player, &Message) -> Vec<Reply>`。`majiang-ui` の `lib/player.js` の `action_zimo`・`action_dapai`・`action_fulou`・`action_gang` の条件を移し、`core` が受け付ける返答を並べる。リーチは `*` の付いた打牌。`Player::action` の `respond` の中で呼ぶ（フリテンと第一ツモは、返答の後に変わる）。開局・配牌・開槓・和了・流局・終局は `{}` だけ。
  - `game::Table::new(seed: Seed) -> Table`、`Table::step(Option<notation::Reply>) -> Result<StepOutput, TableError>`。席 id 0 が人間（`game::Player` を実装して常に `Response::Pending` を返す型）、残り3席が CPU。`delivered` から id 0 の分だけを取り、`player::Player` に順に適用して `events` を作る。`replies` は、返答を待つ最後の通知の分。
  - `lib.rs`: `#[wasm_bindgen] pub struct Game`、`new(seed: u64)`、`step(reply: Option<Ts<notation::Reply>>) -> Result<Ts<StepOutput>, JsError>`。

- [ ] **Step 1: テストを書く。**
  - `player.rs`（通知を `Message` で組み立てる）: リーチ後のツモで和了も槓もできないとき、ツモ切りだけ。第一ツモの九種九牌で `{daopai:"-"}`。フリテンなら `hule` がない。上家の打牌でだけチーがある。ポンの組が2つなら面子が2件。他家の打牌には `{}` があり、`allow_no_daopai` が真なら `{daopai:"-"}` もある（`player.js` は、残り0枚の聴牌なら常に `daopai` を送るが、こちらの `Game` はノーテン宣言なしのルールとリーチ中の `daopai` を `Err` にする）。自分のチーの直後は、喰い替えの打牌がない。
  - `game.rs`: 種 0〜99 で、`{}` があれば `{}`、なければ最後の打牌を返し続けると `finished` になる。一覧のどれを返しても `Err` にならない。`events` に他席の手牌の牌が現れない。不正な返答は `Err` で、続けて正しい返答が通る。同じ種と返答なら同じ出力。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。** `Option<Ts<T>>` を引数にできること、`u64` が JS の `BigInt` になることは、先に `tsify`（docs.rs）と `wasm-bindgen` の guide で確かめる。`Option<Ts<T>>` が使えなければ、返答なしの `start()` と `step(reply)` に分ける。
- [ ] **Step 4: ビルドする。** `rustup target add wasm32-unknown-unknown`、`Cargo.lock` の `wasm-bindgen` と同じ版の `wasm-bindgen-cli` を入れる。`cargo build -p mahjong-wasm --target wasm32-unknown-unknown --release` の後、`wasm-bindgen --target web --out-dir web/src/generated target/wasm32-unknown-unknown/release/mahjong_wasm.wasm` で、`.wasm` と `.d.ts` ができる。`.d.ts` に `Msg`・`Board`・`Reply`・`YakuName` が型として出ていることを読んで確かめる。手順を `crates/wasm/README.md` に書く。
- [ ] **Step 5:** Rust の確認を通す。
- [ ] **Step 6: Commit:** `feat(wasm): expose the game to javascript`

### Task 4: 画面の土台、言語、牌

**Files:**
- Create: `web/{package.json,tsconfig.json,vite.config.ts,index.html,LICENSE-majiang}`、`web/src/i18n/{ja,en,index}.ts`、`web/src/pai.ts`、`web/src/style/pai.css`、`web/tests/{pai,i18n}.test.ts`
- Modify: `.gitignore`（`web/node_modules/`、`web/dist/`）

**Interfaces:**
- Consumes: Task 3 の生成物の `YakuName`・`PingjuName`。
- Produces:
  - `package.json` の script `wasm`: Task 3 の手順で `web/src/generated/` を作る。`npm test`・`tsc`・`vite build` の前に走らせる。
  - `i18n`: `type Dictionary`（牌の読み、`Record<YakuName, string>`、`Record<PingjuName, string>`、ボタンと発声、風、数の漢字（一〜四）、局・本場・残り枚数・翻・符・点、満貫などの呼び名、席の名前、画面の見出し）。`t(): Dictionary`、`setLang('ja' | 'en')`、`onLangChange(fn)`。選んだ言語は `localStorage` に保存し、使えなければ保存しないで動く。
  - `pai.ts`: `type Pai = (p: string) => HTMLElement`、`loadPai(): Promise<Pai>`。返す要素は `class="pai"`・`data-pai`（`p` の先頭2文字、裏面は `_`）・`alt` か `aria-label` に読み。画像が読めた牌は `<img>`、ほかは仮牌（数牌は数字と種類、字牌はひらがなか英字、赤は赤い枠）。
  - `vite.config.ts`: `configureServer` と `configurePreviewServer` で、`/tiles/ext`（検出した拡張子。なければ 404）と `/tiles/<ファイル>` を `TILES_DIR` から配信する。`TILES_DIR` の外は読ませない。`vite build` の出力には入れない。

- [ ] **Step 1: テストを書く:**
  - `pai`: 全牌種（`m0`〜`z7` と `_`）で、画像が全部 404 なら仮牌、`data-pai` が引数と同じ。`m1` だけ読めるなら `m1` だけ `<img>`。裏面の URL は `pai.<ext>`。
  - `i18n`: `localStorage` が例外を投げても `setLang` が通る。
- [ ] **Step 2:** `npm test` が失敗することを確認する。
- [ ] **Step 3: 実装する。** Vite の wasm の読み込みと開発サーバーの設定は、公式ドキュメント（vite.dev、wasm-bindgen の guide）で確かめてから書く。
- [ ] **Step 4:** `web/` の確認を通す。`TILES_DIR=../secret npm run dev` で `/tiles/ext` が 404、`/tiles/../` が読めないことを確かめる。
- [ ] **Step 5: Commit:** `feat(web): add tiles with placeholders and texts`

### Task 5: 卓を描く

**Files:**
- Create: `web/src/{shoupai,mianzi,he,shan,board,fadein,scale}.ts`、`web/src/style/{base,board,shoupai,he}.css`、`web/tests/board.test.ts`、`web/tests/fixtures/boards.ts`
- Modify: `web/index.html`

**Interfaces:**
- Consumes: `Board`・`Msg`・`Utterance` の型、`Pai`、`t()`。
- Produces（DOM とクラス名は `Majiang` の `src/html/inc/{board,score,player}.pug`、配置は `src/css/{board,desktop,shoupai,he,pai}.styl` に倣う）:
  - `new Shoupai(root, pai, shoupai).redraw().adjust()`・`.dapai(p)`
  - `new He(root, pai, he).redraw()`・`.dapai(p)`
  - `new Shan(root, pai, shan).redraw()`・`.update()`
  - `mianzi(pai): (m: string) => HTMLElement`
  - `class Board`（`board.js`。生成した型は名前空間で import して `wire.Board` と書き、区別する）: `redraw(board)`、`update(board, msg)`、`say(name, l)`。自席は画面の手前。`hule`・`pingju` の手牌を倒す。和了の表示の前の 400ms は `board.js` と同じ。

- [ ] **Step 1: テストを書く:** 固定の `Board` から、手牌が理牌順でツモ牌が離れる。他席は伏せ牌。チー・ポン（向き3通り）・加槓・暗槓の牌の並びと横向きが `mianzi.js` と同じ。河の6枚ごとの折り返し、リーチ牌の横向き、鳴かれた牌が消える。`dapai` が打った牌に `deleted` を付ける。`say` の文字が次の手番で消える。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。**
- [ ] **Step 4:** `web/` の確認を通す。fixtures を描いた画面を、実ブラウザ（800×680）で目で確かめる。
- [ ] **Step 5: Commit:** `feat(web): draw the board`

### Task 6: 人間の操作と進行

**Files:**
- Create: `web/src/{player,game,main}.ts`、`web/tests/{player,game}.test.ts`
- Modify: `web/index.html`（`.player-button`・`.select-mianzi` は `button.pug` に倣う）、`web/src/style/board.css`

**Interfaces:**
- Consumes: WASM の `Game`、`Board`、`Reply`。
- Produces:
  - `class Player`: `action(msg: Msg, replies: Reply[]): Promise<Reply>`。`player.js` の `set_button`・`show_button`・`select_mianzi`・`select_dapai`・`callback`。ボタンは `replies` にあるものだけ出す。`hule` は自分のツモならツモ、他家の打牌・槓ならロン。`fulou` は面子の表記でチー・ポン・カンに分ける。`daopai` は自分のツモなら九種九牌、打牌なら `{}` と並ぶときに `{}` をノーテン宣言のボタンにし、× で `daopai` を送る。ボタンが出ているときは、盤のどこをタップしても × と同じ。× は、ノーテン宣言の場面を除き、`{}` があれば `{}` を返し、なければボタンを消して打牌を選ぶ。**返答が `{}` だけなら、× も出さず、すぐに返す。打牌が1つで、ほかに返答がなければ、そのまま返す。**候補が2つ以上なら面子を選ぶ。リーチは `*` の打牌の牌だけが選べる。1つの呼び出しは1回だけ返し、返した後はタップを受けない。和了・流局・終局は、表示のタップを待つ。
  - 速さの操作は Task 7 で足す。ここでは固定の 3。
  - `game.ts`: `run(game, board, player, {speed}): Promise<void>`。`game.js` の間を移す。`dwell = speed * 200`。返答を待つ通知の後は、返答と `dwell`（和了・流局・終局・開局は 0）の両方を待って `step`。`utterances` があれば、発声してから `max(500, dwell)` 待って、通知を反映する。
  - `main.ts`: 開始の画面（「はじめる」と言語の切り替え）。種は `crypto.getRandomValues` で作る64ビット。終局のタップで開始の画面に戻る。

- [ ] **Step 1: テストを書く（`vi.useFakeTimers`）:**
  - `player`: ボタンを2回タップしても解決は1回。返答が `{}` だけの打牌の通知は、ボタンを出さずに解決する。ボタンが出ているときの盤の余白のタップは、× と同じ結果になる。`lizhi` を選ぶと、ほかの牌をタップしても返らない。`{}` がないときの × はボタンが消えるだけで、続く打牌のタップで返る。解決した後の牌のタップは何も起こさない。候補が2つの `chi` で面子の選択が出る。
  - `game`: 偽の `Game` で、`utterances` のある出力は、発声の 600ms 後まで卓が変わらない。返答が先でも `dwell` まで `step` しない。`finished` で解決する。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。**
- [ ] **Step 4:** `web/` の確認を通す。Task 3 の手順で WASM を作り、実ブラウザで開始から終局まで遊ぶ。和了・流局は、この時点では文字なしでタップで進めばよい。チー・ポン・リーチ・ロンのボタンが出る局を通す。
- [ ] **Step 5: Commit:** `feat(web): play a game with the human controls`

### Task 7: 和了・流局・終局の画面と操作パネル

**Files:**
- Create: `web/src/{dialog,summary,gamectl}.ts`、`web/tests/{dialog,summary}.test.ts`
- Modify: `web/index.html`（`dialog.pug`・`summary.pug`・`controller.pug` に倣う）、`web/src/{board,main,game}.ts`、`web/src/style/board.css`

**Interfaces:**
- Produces:
  - `class HuleDialog`: `hule(msg.hule, board)`・`pingju(msg.pingju, board)`・`hide()`。満貫などの呼び名は `dialog.js` の式（`defen / (l == 0 ? 6 : 4) / 2000`）。役・符・翻・点・本場・供託・各席の増減を出す。
  - `summary(root, paipu: Msg[], viewpoint)`: `summary.js` の表（局ごとの和了・流局・放銃・リーチと増減、最後に持ち点・順位点）。`paipu` は `main.ts` が受けた通知をためたもの。
  - `class GameCtl`: 速さ（1〜5、初期値3、`localStorage`）。

- [ ] **Step 1: テストを書く:** `dialog`: 親の 12000 が満貫、子の 8000 が満貫、子の 12000 が跳満、役満 32000 が役満。`hupai` の全行が出る。`summary`: 2局分の固定の `log`（ロンとリーチ、流局）で、行の内容と増減の符号。ダブロンの2つの `hule` は、それぞれタップで進む。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。**
- [ ] **Step 4:** `web/` の確認を通す。実ブラウザで、日本語と英語の両方で終局まで進め、和了・流局・集計の画面を確かめる。
- [ ] **Step 5: Commit:** `feat(web): show hands, draws and the final summary`

### Task 8: スマホ・タブレットと LAN

**Files:**
- Create: `web/src/style/tablet.css`
- Modify: `web/index.html`、`web/src/scale.ts`、`web/src/main.ts`、`README.md`

**Interfaces:**
- Produces: `Majiang` と同じ方式。`viewport` は `width=800`。盤は幅 800、高さ 680、`max-height: 450px` では `tablet.styl` に倣う高さ 450 の配置。`scale.js` の `scale()` で高さに合わせて縮める。高さ 450 の配置では、盤の外も卓の色にする。縦横比が 41/20 以上の画面では、左右の席を盤の外の余白に出し、手牌を `tablet.styl` より大きくする。同じ画面では、ドラ表示牌・本場・供託を左上に出し、中央の枠は局・残りの数・点数だけにして（点数と風は各席に向け、風は席の左手の隅に置く。点数はどの画面でも桁を区切らない）、河を大きくする（1段6枚は変えない）。`.player-button` と `.select-mianzi` の高さは、どちらの配置でも 64px 以上（盤の座標）。縦向きでも対局は止めない。

- [ ] **Step 1: 確かめる画面を決める:** 844×390、667×375、390×844、1024×768、1280×800。
- [ ] **Step 2: 実装する。**
- [ ] **Step 3:** 上の画面で、手牌14枚・副露4つ・ボタン全部の fixtures がはみ出さないことを、実ブラウザで確かめる。牌とボタンの CSS px の大きさを測って、ユーザーに報告する。回転しても局が続くことを確かめる。
- [ ] **Step 4:** `vite --host` と `TILES_DIR` の起動の手順を README に書き、同じネットワークの別の端末から開けることを確かめる。
- [ ] **Step 5: Commit:** `feat(web): lay out for phones and tablets`

### Task 9: CI・README

**Files:**
- Modify: `.github/workflows/ci.yml`、`README.md`、`AGENTS.md`（`web/` の確認コマンド）

**Interfaces:**
- Produces: CI は、`cargo` の3つ、wasm のビルド、`npm ci --ignore-scripts`、`npm test`、`npm run typecheck`、`npm run build` を実行する。

- [ ] **Step 1: 実装する。** README の「状態」を、遊べることと起動の手順に直す。
- [ ] **Step 2:** CI と同じコマンドをローカルで通す。
- [ ] **Step 3: Commit:** `ci: build the web app`

### Task 10: キー操作

**Files:**
- Create: `web/src/selector.ts`、`web/tests/selector.test.ts`
- Modify: `web/src/{player,main,gamectl}.ts`、`web/src/style/{base,board,pai}.css`、`web/tests/{player,gamectl}.test.ts`、`README.md`（キーの割り当てを書く）

**Interfaces:**
- Produces（`majiang-ui` の `lib/selector.js` と、`lib/player.js` の `setSelector` の呼び出しに倣う。CSS の選択中の見た目は `Majiang` の `src/css/` に倣う）:
  - `setSelector(list, namespace, {focus})`・`clearSelector(namespace)`。`←`・`h`・`j` で前、`→`・`l`・`k` で次（端から先へ進むと、反対側の端へ移る）。`Enter`・`Space` で選んでいるものをクリックする（`keyup`）。以下の `Enter` の決まりは `Space` も同じ。マウスを乗せたものも選ばれる。`selector.js` のタッチの処理は移さない（タップは今のまま、1回で決まる）。
  - 使う場面と最初に選ぶもの: ボタン（最後のもの）、面子の選択（なし）、打牌（最後の牌）、和了・流局・終局の画面（タップで進むのと同じ。受け始める時もタップと同じ）、開始の画面（「はじめる」と言語の切り替え。最初は「はじめる」）。
  - スキップ: `Esc` は、× が出ているときの × と同じ。出ていなければ何もしない。押したとき（`keydown`）に受ける。
  - 速さ: `-`・`+` で変える（`majiang-ui` の `lib/gamectl.js`）。音の `a` は作らない。盤が出ている間だけ、押したとき（`keydown`）に受ける。
  - 1回の `Enter` で進むのは1つだけ。「りーち」や × を `Enter` で押しても、続けて打牌しない（ネイティブの `<button>` は `keydown` でもクリックになるので、`Enter` の `keydown` は `preventDefault` する）。押しっぱなしでも1つだけ。
  - `Ctrl`・`Cmd`・`Alt` を押しているキーは何もしない（ブラウザの操作に残す）。

- [ ] **Step 1: テストを書く:** `gamectl`: `-`・`+` で速さが変わり、1〜5 で止まる。`selector`: 6つのキーで選択が動き、端から反対側の端へ移る。`Enter` でクリックが1回。`Enter` の `keydown` は `preventDefault` される。マウスを乗せたものが選ばれる。`Ctrl`・`Cmd`・`Alt` つきのキーは何もしない。`clearSelector` の後は、どのキーも何もしない。`player`: `Esc` が × と同じ返答になる。× がないときの `Esc` は何も返さない。`Enter` を2回押しても解決は1回。最初に選ばれているのは、ボタンなら最後、打牌なら最後の牌、面子の選択ならなし。結果の画面は、タップと同じ時から `Enter` を受ける。
- [ ] **Step 2:** 失敗を確認する。
- [ ] **Step 3: 実装する。**
- [ ] **Step 4:** `web/` の確認を通す。実ブラウザで、キーだけで開始から終局まで遊ぶ。「りーち」と × を `Enter` で1回押して、打牌されないことを確かめる。開始の画面と速さのボタンでも、`Enter` の1回と押しっぱなしで1つだけ進むことを確かめる。
- [ ] **Step 5: Commit:** `feat(web): play with the keyboard`

## Self-Review

- **設計書との対応:** 人間の席・進行・公開口 = Task 2・3・6。表示（ひらがなの大きなボタン、横向き）= Task 4・6・8。牌画像 = Task 4・9。日本語・英語 = Task 4・6。音は別の計画。
- **型の整合:** 「境界の型」の節を Task 2・3 が作り、Task 4〜7 が同じ名前で使う。

# kids-mahjong

5〜6歳向けの日本式リーチ麻雀。コアは Rust（`crates/core`、のちに WASM）、画面は TypeScript。ルールの移植元は電脳麻将（kobalab/Majiang、MIT）。

作業の前に、設計書 `docs/superpowers/specs/2026-12-13-mahjong-design.md` と、実行中の計画 `docs/superpowers/plans/` を読む。

## 型

範囲が決まる値・意味の違う値・数値コードで選ぶ項目は、`enum` か範囲を検査する型にする。公開の構築手段で不正な値を作れない形にする。電脳麻将のデータ（文字列・数値）の変換は、テスト側の `tests/common/mod.rs` の1か所にまとめる。画面との境界の変換は、`crates/wasm` の `notation.rs`（通知・返答・牌の表記）と `board.rs`（卓）にまとめる。

## エラー

外から来る値（文字列・数値の解析など）は、不正なら `Err` にする。呼び出し側のコードの誤りでしか起きないこと（論理的にありえない状態）は、まず型で起きなくできないか考える。型で消せないものだけ、`Err` で返さず、`assert!` や `panic!` で止める。受け止める先がない `Err` は、呼び出しごとの `?` や `expect` を増やすだけだから。

## 名前

型・関数・モジュール・フィールドの名前は、電脳麻将に対応する名前があれば、それを使う。対応する名前がないものだけ、独自に付ける。名前を付ける前に、電脳麻将の該当箇所を読んで確かめる。

コメントに「電脳麻将の〜に当たる」と書かない。対応は名前で表す。対応するのに名前が違うなら、名前を直す。

## テスト

- 単体テストは、対象と同じファイルの `#[cfg(test)] mod tests`。`tests/` は、公開 API だけを使う結合テスト（電脳麻将のデータとの全件一致 `oracle_*.rs` など）。
- 完了の前に `cargo fmt --check`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings` を通す。CI（`.github/workflows/ci.yml`）も同じ。
- `web/` は、完了の前に、`web/` で `npm test`、`npm run typecheck`、`npm run build`、`scripts/` で `python3 -m unittest`、ルートで `python3 scripts/check_dist.py web/dist` を通す。CI も同じ。

## 素材

牌画像は著作物で、著作権のため、リポジトリの外に置く。理由は著作権で、他の環境で読めるかどうかの話ではない。リポジトリ（コード・コメント・識別子・文書・コミット・履歴）には、牌画像、牌絵の元になった作品の名前、素材の情報（ファイル名・サイズ・枚数）を書かない。牌のファイル名の規約は電脳麻将のもの（`m1`〜`z7`、赤は `m0` など）に従う。

## 進め方

- 1つのPRは1つのタスク。レビューする人が一度に読んで判断できる成果にする。前のPRがマージされてから、次のPRを始める。
- コミットは Conventional Commits の件名だけ（本文も、`Co-Authored-By` などの trailer も付けない）。1項目につき1コミット。

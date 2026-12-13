# kids-mahjong

5〜6歳の子供が、CPU 相手に1人で遊べる日本式（リーチ）麻雀。PC・タブレット・スマホのブラウザで、同じネットワーク内から遊ぶ。表示は日本語（ひらがなと数字だけ）と英語。

牌の絵は、著作権の都合でこのリポジトリに含めない。ゲーム本体は牌の絵なしで動き、絵は利用者が手元のディレクトリから差し替える。

## 状態

開発中。ルール判定のコア（Rust）を作っている段階で、遊べるゲームはまだない。

| 部分 | 状態 |
|---|---|
| 牌・手牌の表記、ルール設定 | できた |
| シャンテン数、和了判定（役・符・点数） | これから |
| 局の進行、CPU | これから |
| WASM の公開口、Web UI、牌画像の差し替え、日本語・英語 | これから |

設計は [`docs/superpowers/specs/2026-12-13-mahjong-design.md`](docs/superpowers/specs/2026-12-13-mahjong-design.md)、実装の計画は [`docs/superpowers/plans/`](docs/superpowers/plans/) にある。

## 開発

Rust 1.88 以上が必要。

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

貢献するエージェントと人が守る決まりは [`AGENTS.md`](AGENTS.md)。

## ライセンス

MIT。[`LICENSE`](LICENSE) を参照。

ルール判定は、[電脳麻将](https://github.com/kobalab/Majiang)（Satoshi Kobayashi、MIT）の `majiang-core` に倣って、Rust で書き直している。テストには、`majiang-core` が公開しているテストデータを使う。

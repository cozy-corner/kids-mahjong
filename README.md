# kids-mahjong

5〜6歳の子供が、CPU 相手に1人で遊べる日本式（リーチ）麻雀。PC・タブレット・スマホのブラウザで、同じネットワーク内から遊ぶ。表示は日本語（ひらがなと数字だけ）と英語。

牌の絵は、著作権の都合でこのリポジトリに含めない。ゲーム本体は牌の絵なしで動き、絵は利用者が手元のディレクトリから差し替える。

## 状態

開発中。起動して CPU 3人と対局できる。

設計は [`docs/superpowers/specs/2026-12-13-mahjong-design.md`](docs/superpowers/specs/2026-12-13-mahjong-design.md)、実装の計画は [`docs/superpowers/plans/`](docs/superpowers/plans/) にある。

## 起動

[mise](https://mise.jdx.dev/) と Rust（`rustup`）を使う。

```sh
mise run dev     # 起動（初回の準備と依存の更新も行う）
mise run check   # コミット前の確認
```

牌の絵と音声の場所は、ルートの `mise.local.toml`（コミットしない）に書く。相対パスは `web/` が基準になる。

```toml
[env]
TILES_DIR = "/path/to/tiles"
SOUNDS_DIR = "/path/to/sounds"
```

- `TILES_DIR` は、牌の絵（`<牌>.<拡張子>`、裏面は `pai.<拡張子>`）を置いたディレクトリ。指定しなければ、文字の牌で遊べる。
- `SOUNDS_DIR` は、音声を置いたディレクトリ。指定しなければ、音なしで遊べる。拡張子は `wav`・`mp3`・`m4a`。一部だけ置けば、ある音だけ鳴る。

  ```
  0/ 1/ 2/ 3/   席ごとの声（0 じぶん、1 みぎ、2 まえ、3 ひだり）
    chi peng gang lizhi rong zimo
  dapai         打牌音
  gong          役満の和了
  credits.txt   開始の画面に出すクレジット
  ```

- 起動すると表示される `Network:` の URL を、同じネットワークのスマホやタブレットのブラウザで開く。

## ルール設定

開始の画面の「るーる」で、電脳麻将と同じルール設定の画面を開く。「変更」で保存すると、次に始める対局から使う。保存先はブラウザごと。

## CPU の設定

開始の画面の「こんぴゅーたー」で、みぎ・まえ・ひだりの CPU を選ぶ。「変更」で保存すると、次に始める対局から使う。保存先はブラウザごと。

- 0102: 鳴かない。リーチには守る。
- 0201（初期値）: 役があるときに鳴き、リーチには守る。

## キー操作

- `←`・`h`・`j` で前、`→`・`l`・`k` で次を選び、`Enter`・`Space` で決める。端から先へ進むと、反対側の端へ移る。
- `Esc` でスキップ（× と同じ）。
- `-`・`+` で速さを変える。

## 開発

開発の決まりと、コミット前に通すコマンドは [`AGENTS.md`](AGENTS.md)。

## ライセンス

MIT。[`LICENSE`](LICENSE) を参照。

ルール判定は、[電脳麻将](https://github.com/kobalab/Majiang)（Satoshi Kobayashi、MIT）の `majiang-core` に倣って、Rust で書き直している。

# scripts

## check_dist.py

公開用のビルドに、画像（拡張子か先頭のバイトで判断）か `tiles/` 以下のファイルがあれば、終了コード1。調べるファイルがないときも1。CI が `web/dist` に対して実行する。

```
python3 scripts/check_dist.py web/dist
```

テストは、下の「テスト」と同じコマンドで動く。

## fixture_glyphs.py

テストデータ（`crates/core/tests/fixtures/*.json`）の手牌を、牌文字のコメントを付けた YAML にして `target/fixtures-glyphs/` に書く。JSON は変えない。`target/` は git に入らない。

```
python3 scripts/fixture_glyphs.py
```

出力の例。

```
"shoupai": "p22s45667s5,m4-56,p4-56",  # 🀚 🀚 🀓 🀔 🀕 🀕 🀖 🀔 , 🀊 ← 🀋 🀌 , 🀜 ← 🀝 🀞
```

### 読み方

- 牌は空白で区切る。`,` の右は副露で、手の内の右に並べる。
- 矢印は、鳴いた牌の直後に付く。`←` は上家、`↑` は対面、`→` は下家から鳴いたことを表す。チーでは、矢印の直前の牌が鳴いた牌。
- 赤五は、五の牌文字の直後に `0` を付ける（`🀋0`）。
- 手牌の末尾の `*` はリーチ。
- 中（`🀄`）だけは全角で2マスあるので、直後に空白を入れない。

### 表示

牌文字は1マスに収まらず、隣と重なって見える。`fonts/` のフォントを入れ、端末の設定で牌文字の範囲（U+1F000〜U+1F02B）だけに使う。メインのフォントにすると、他の文字が表示できなくなる。

Ghostty の例（`~/.config/ghostty/config`）。

```
font-codepoint-map = U+1F000-U+1F02B=GL-MahjongTile
```

### テスト

```
cd scripts && python3 -m unittest
```

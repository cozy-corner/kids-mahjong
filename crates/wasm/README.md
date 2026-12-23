# mahjong-wasm

`mahjong-core` の対局を、画面（`web/`）から呼べるようにする。

## ビルド

準備は1回だけ。`wasm-bindgen-cli` の版は、`Cargo.lock` の `wasm-bindgen` と同じにする。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version "$(cargo pkgid wasm-bindgen | sed 's/.*[#@]//')"
```

リポジトリのルートで実行する。`web/src/generated/` に `.wasm`・`.js`・`.d.ts` ができる。

```sh
cargo build -p mahjong-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir web/src/generated target/wasm32-unknown-unknown/release/mahjong_wasm.wasm
```

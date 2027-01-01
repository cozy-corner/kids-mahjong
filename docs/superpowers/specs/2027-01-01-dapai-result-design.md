# 確かめた打牌を型で区別する（issue 68）

## 目的

`Discard` は打牌の内容（牌と、手出し・ツモ切り）を書ける値で、ある手牌で実行できることは示さない。返答として受け取った未検査の値と、打牌候補に照らして確かめた値が同じ型なので、照合を通ったことが型に残らない。確かめた打牌を別の型にし、局の進行はその型だけを受ける（AGENTS.md「型」）。

## 案

| 案 | 形 | 代償 |
|---|---|---|
| A（採用） | 照合と打牌を1つの関数にして、結果を持つ `DapaiResult` を返す | 照合が受付と進行の2回走る |
| B | A の値を、返答の受付時に保存する | 返答の保存の仕組みを作り替える |
| C | 返答の型を置き換える | 返答は未検査の値なので、型を締められない |

## 型

```rust
// choice/dapai.rs。このモジュールに置くのは、DapaiResult と try_dapai だけ
pub(crate) struct DapaiResult {
    discard: Discard,
    kind: DiscardKind,
    shoupai: WaitingZimo, // 打った後の手牌
}

impl DapaiResult {
    pub(crate) fn into_parts(self) -> (Discard, DiscardKind, WaitingZimo)
}

pub(crate) fn try_dapai(
    rule: &Rule,
    shoupai: &Shoupai,
    discard: Discard,
    kind: DiscardKind,
    paishu: TilesLeft,
    defen: i32,
) -> Option<DapaiResult>
```

`DapaiResult` のフィールドは非公開なので、`choice/dapai.rs` の外では `try_dapai` でしか作れない。`choice.rs` と `game/` からも、直接は組み立てられない。`choice.rs` は `pub(crate) use dapai::{DapaiResult, try_dapai};` で公開する。

`try_dapai` は、次のどちらかなら `None` を返す。

- `discard` が打牌候補（`get_dapai`）にない。手牌と合わない手出し・ツモ切り、食い替え、リーチ中の手出しはここで落ちる。
- `kind` が `Lizhi` で、リーチを宣言できない。

## 局の進行

- `game/zimo.rs`・`game/fulou.rs` の `is_valid` は、`try_dapai(..).is_some()` で打牌の返答を判定する。副露直後の返答は、今のとおり `DiscardKind::Normal` だけを受ける。
- `next` は、保存された返答に `try_dapai` を呼び直し、結果を `dapai::enter` に渡す。`None` は、`expect` で止める。受付から進行までの間、打牌する席の手牌と判定の条件は変わらない。
- `dapai::enter` は `DapaiResult` を受け取る。手牌は進めず、持っている打牌後の手牌を置く。

```rust
pub(super) fn enter(ju: Ju, lunban: Wind, dapai: DapaiResult, shared: &mut Shared) -> Phase
```

## 手牌の操作

- `ZimoDapai { Shouqie(Tile), Moqie }` を、ツモ後の打牌の型にする。crate 内だけで使う。
- 引数を取る打牌の操作（`ZimoShoupai<MenqianShoupai>::dapai`、`ZimoShoupai<FulouShoupai>::dapai`、`AfterFulou::dapai`）は `pub(crate)` にする。crate の外から、未検査の値で手牌を進められなくなる。
- ツモ牌を切るだけの試算と和了牌の取り出し（`choice.rs`、`board.rs`）は、`Discard` を組み立てず、引数のない操作を使う。

```rust
impl AfterZimo {
    pub(crate) fn moqie(self) -> WaitingZimo
}
```

## 変えないもの

- `Discard`、`Reply`、打牌候補、CPU
- `wasm` の表記と画面

## 型で表せずに残るもの

| 停止 | 守るもの |
|---|---|
| `dapai_shoupai` の `assert!` と panic | 呼び出し元の `try_dapai`、リーチの可否を調べる試算（`choice.rs`）、CPU の試算（`cpu.rs`）、通知の値で手牌を進める `board.rs` が、手牌に合う打牌を渡すこと。`try_dapai` では、先に打牌候補と照合するので届かないが、これは処理の順で、型の保証ではない |
| `next` の `expect` | 保存した返答が、受付時と同じ判定になること |
| `allow_lizhi_with` の panic | CPU が打牌候補を渡すこと |

- crate 内からは、`dapai_shoupai` を直接呼べる。
- `DapaiResult` は打牌後の手牌を持つが、どの席のものかは型に出ない。

## テスト

- `try_dapai`: ツモ牌と違う牌のツモ切り、1枚だけのツモ牌の手出し、副露直後のツモ切り、食い替え、条件を満たさないリーチが `None` になること。通る打牌は、打った後の手牌が合うこと。
- `game.rs`: 手牌と合わない返答が `StepError::InvalidReply` になること。

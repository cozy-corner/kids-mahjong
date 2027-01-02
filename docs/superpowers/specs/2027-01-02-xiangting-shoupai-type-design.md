# 向聴数の計算を手牌の状態の型で受ける（issue 79）

## 目的

向聴数の計算は、手牌の状態を `bool` で受けている。間違った値を渡してもコンパイルが通る。状態を表す型はあるので、その型で受ける。型の設計の問題で、動作のバグではない。

向聴数で扱いが違う状態は、副露直後（`AfterFulou`）だけ。和了の形を聴牌にする。

## 満たす条件

1. 向聴数の計算は、副露直後かどうかを手牌の型そのもので区別する。
2. 向聴数の経路に、その区別の写し（`bool`・`enum`・フィールドへの保存・値を聞き返すメソッド）がない。
3. 手牌の型と違う扱いを指定する書き方は、コンパイルが通らない。
4. 動作は変えない（#86 は直さない）。

## 型

### 副露直後の扱い（`shoupai.rs`）

非公開の `Sealed` に、数えた向聴数をその手牌の向聴数にするメソッドを足す。名前は仮。

```rust
fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting;
```

- `AfterFulou` は、和了の形（-1）を聴牌（0）にする。
- `Shoupai` は、`match` で各型の実装へ渡す。
- 他の型は、そのまま返す。
- 既定の実装は置かない。型を足すと、扱いを書くまでコンパイルが通らない。

`is_after_fulou()` は消す。

### 枚数と手牌（`xiangting.rs`）

```rust
pub(crate) struct XiangtingShape<'a, S> { counts: PaiCounts, shoupai: &'a S }

impl<'a, S: ShoupaiView> XiangtingShape<'a, S> {
    fn of(shoupai: &'a S) -> Self;
    fn counts(&self) -> &PaiCounts;
    fn with(&self, edit: impl FnOnce(&mut PaiCounts)) -> Self;  // 手牌は同じ
    fn yiban(&self) -> Xiangting;
    fn guoshi(&self) -> Option<Xiangting>;
    fn qidui(&self) -> Option<Xiangting>;
    fn xiangting(&self) -> Xiangting;                           // 3つの形の最小
}
```

- フィールドは非公開。作る方法は `of` だけで、書き換えられるのは枚数だけ。
- 状態を知らない計算は、この型と一緒に非公開の子モジュールに入れる。子モジュールの外から向聴数を得るには、手牌の `adjust_xiangting` を通る。
- `xiangting()`・`xiangting_yiban()`・`xiangting_guoshi()`・`xiangting_qidui()`・`tingpai()` は、中でこの型を使う。公開の形は変えない。
- `xiangting_counts()` は消す。

### CPU 0201（`cpu/player_0201.rs`）

`Shape<'a, S>` は、`XiangtingShape<'a, S>` と副露の一覧を持つ。`after_fulou`・`n_fulou` と、`tingpai` の `after_fulou: false` の上書きは消える。

## `&Shoupai` を受ける形にしない理由

`tingpai(&WaitingZimo)` などが `Shoupai` に包み直すことになり、副露直後でないと型で分かっていた情報を捨てる。

## 動作が変わらない理由

- 副露直後の手牌には必ず副露があるので、国士無双と七対子は最小値に入らない。`xiangting()` は、最小値に扱いを適用しても結果が同じ。
- CPU 0201 は、今と同じく、書き換えた形の向聴数を求めるたびに適用する。役牌の対子の経路は、適用した後で 1 を足す。対々和の経路は、適用しない。

## テスト

副露直後の和了の形が `xiangting()` と CPU 0201 を通るテストを、変更前のコードに先に足し、別のコミットにする。

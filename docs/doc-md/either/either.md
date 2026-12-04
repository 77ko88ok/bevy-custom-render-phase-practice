**either > Either**

# Module: Either

## Contents

**Functions**

- [`either`](#either) - Apply one of two functions depending on contents, unifying their result. If the value is
- [`factor_into_iter`](#factor_into_iter) - Converts an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- [`factor_iter`](#factor_iter) - Borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- [`factor_iter_mut`](#factor_iter_mut) - Mutably borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- [`into_iter`](#into_iter) - Convert the inner value to an iterator.
- [`iter`](#iter) - Borrow the inner value as an iterator.
- [`iter_mut`](#iter_mut) - Mutably borrow the inner value as an iterator.
- [`left_and_then`](#left_and_then) - Apply the function `f` on the value in the `Left` variant if it is present.
- [`left_or_else`](#left_or_else) - Returns left value or computes it from a closure
- [`map_either`](#map_either) - Apply the functions `f` and `g` to the `Left` and `Right` variants
- [`right_and_then`](#right_and_then) - Apply the function `f` on the value in the `Right` variant if it is present.
- [`right_or_else`](#right_or_else) - Returns right value or computes it from a closure

---

## either::Either::either

*Function*

Apply one of two functions depending on contents, unifying their result. If the value is
`Left(L)` then the first function `f` is applied; if it is `Right(R)` then the second
function `g` is applied.

```
use either::*;

fn square(n: u32) -> i32 { (n * n) as i32 }
fn negate(n: i32) -> i32 { -n }

let left: Either<u32, i32> = Left(4);
assert_eq!(left.either(square, negate), 16);

let right: Either<u32, i32> = Right(-4);
assert_eq!(right.either(square, negate), 4);
```

```rust
fn either<F, G, T>(self: Self, f: F, g: G) -> T
```



## either::Either::factor_into_iter

*Function*

Converts an `Either` of `Iterator`s to be an `Iterator` of `Either`s

Unlike [`into_iter`][Either::into_iter], this does not require the
`Left` and `Right` iterators to have the same item type.

```
use either::*;
let left: Either<_, Vec<u8>> = Left(&["hello"]);
assert_eq!(left.factor_into_iter().next(), Some(Left(&"hello")));

let right: Either<&[&str], _> = Right(vec![0, 1]);
assert_eq!(right.factor_into_iter().collect::<Vec<_>>(), vec![Right(0), Right(1)]);

```

```rust
fn factor_into_iter(self: Self) -> IterEither<<L as >::IntoIter, <R as >::IntoIter>
```



## either::Either::factor_iter

*Function*

Borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s

Unlike [`iter`][Either::iter], this does not require the
`Left` and `Right` iterators to have the same item type.

```
use either::*;
let left: Either<_, Vec<u8>> = Left(["hello"]);
assert_eq!(left.factor_iter().next(), Some(Left(&"hello")));

let right: Either<[&str; 2], _> = Right(vec![0, 1]);
assert_eq!(right.factor_iter().collect::<Vec<_>>(), vec![Right(&0), Right(&1)]);

```

```rust
fn factor_iter(self: &Self) -> IterEither<<&L as IntoIterator>::IntoIter, <&R as IntoIterator>::IntoIter>
```



## either::Either::factor_iter_mut

*Function*

Mutably borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s

Unlike [`iter_mut`][Either::iter_mut], this does not require the
`Left` and `Right` iterators to have the same item type.

```
use either::*;
let mut left: Either<_, Vec<u8>> = Left(["hello"]);
left.factor_iter_mut().for_each(|x| *x.unwrap_left() = "goodbye");
assert_eq!(left, Left(["goodbye"]));

let mut right: Either<[&str; 2], _> = Right(vec![0, 1, 2]);
right.factor_iter_mut().for_each(|x| if let Right(r) = x { *r = -*r; });
assert_eq!(right, Right(vec![0, -1, -2]));

```

```rust
fn factor_iter_mut(self: & mut Self) -> IterEither<<& mut L as IntoIterator>::IntoIter, <& mut R as IntoIterator>::IntoIter>
```



## either::Either::into_iter

*Function*

Convert the inner value to an iterator.

This requires the `Left` and `Right` iterators to have the same item type.
See [`factor_into_iter`][Either::factor_into_iter] to iterate different types.

```
use either::*;

let left: Either<_, Vec<u32>> = Left(vec![1, 2, 3, 4, 5]);
let mut right: Either<Vec<u32>, _> = Right(vec![]);
right.extend(left.into_iter());
assert_eq!(right, Right(vec![1, 2, 3, 4, 5]));
```

```rust
fn into_iter(self: Self) -> Either<<L as >::IntoIter, <R as >::IntoIter>
```



## either::Either::iter

*Function*

Borrow the inner value as an iterator.

This requires the `Left` and `Right` iterators to have the same item type.
See [`factor_iter`][Either::factor_iter] to iterate different types.

```
use either::*;

let left: Either<_, &[u32]> = Left(vec![2, 3]);
let mut right: Either<Vec<u32>, _> = Right(&[4, 5][..]);
let mut all = vec![1];
all.extend(left.iter());
all.extend(right.iter());
assert_eq!(all, vec![1, 2, 3, 4, 5]);
```

```rust
fn iter(self: &Self) -> Either<<&L as IntoIterator>::IntoIter, <&R as IntoIterator>::IntoIter>
```



## either::Either::iter_mut

*Function*

Mutably borrow the inner value as an iterator.

This requires the `Left` and `Right` iterators to have the same item type.
See [`factor_iter_mut`][Either::factor_iter_mut] to iterate different types.

```
use either::*;

let mut left: Either<_, &mut [u32]> = Left(vec![2, 3]);
for l in left.iter_mut() {
    *l *= *l
}
assert_eq!(left, Left(vec![4, 9]));

let mut inner = [4, 5];
let mut right: Either<Vec<u32>, _> = Right(&mut inner[..]);
for r in right.iter_mut() {
    *r *= *r
}
assert_eq!(inner, [16, 25]);
```

```rust
fn iter_mut(self: & mut Self) -> Either<<& mut L as IntoIterator>::IntoIter, <& mut R as IntoIterator>::IntoIter>
```



## either::Either::left_and_then

*Function*

Apply the function `f` on the value in the `Left` variant if it is present.

```
use either::*;

let left: Either<_, u32> = Left(123);
assert_eq!(left.left_and_then::<_,()>(|x| Right(x * 2)), Right(246));

let right: Either<u32, _> = Right(123);
assert_eq!(right.left_and_then(|x| Right::<(), _>(x * 2)), Right(123));
```

```rust
fn left_and_then<F, S>(self: Self, f: F) -> Either<S, R>
```



## either::Either::left_or_else

*Function*

Returns left value or computes it from a closure

# Examples

```
# use either::*;
let left: Either<String, u32> = Left("3".to_string());
assert_eq!(left.left_or_else(|_| unreachable!()), "3");

let right: Either<String, u32> = Right(3);
assert_eq!(right.left_or_else(|x| x.to_string()), "3");
```

```rust
fn left_or_else<F>(self: Self, f: F) -> L
```



## either::Either::map_either

*Function*

Apply the functions `f` and `g` to the `Left` and `Right` variants
respectively. This is equivalent to
[bimap](https://hackage.haskell.org/package/bifunctors-5/docs/Data-Bifunctor.html)
in functional programming.

```
use either::*;

let f = |s: String| s.len();
let g = |u: u8| u.to_string();

let left: Either<String, u8> = Left("loopy".into());
assert_eq!(left.map_either(f, g), Left(5));

let right: Either<String, u8> = Right(42);
assert_eq!(right.map_either(f, g), Right("42".into()));
```

```rust
fn map_either<F, G, M, S>(self: Self, f: F, g: G) -> Either<M, S>
```



## either::Either::right_and_then

*Function*

Apply the function `f` on the value in the `Right` variant if it is present.

```
use either::*;

let left: Either<_, u32> = Left(123);
assert_eq!(left.right_and_then(|x| Right(x * 2)), Left(123));

let right: Either<u32, _> = Right(123);
assert_eq!(right.right_and_then(|x| Right(x * 2)), Right(246));
```

```rust
fn right_and_then<F, S>(self: Self, f: F) -> Either<L, S>
```



## either::Either::right_or_else

*Function*

Returns right value or computes it from a closure

# Examples

```
# use either::*;
let left: Either<String, u32> = Left("3".to_string());
assert_eq!(left.right_or_else(|x| x.parse().unwrap()), 3);

let right: Either<String, u32> = Right(3);
assert_eq!(right.right_or_else(|_| unreachable!()), 3);
```

```rust
fn right_or_else<F>(self: Self, f: F) -> R
```




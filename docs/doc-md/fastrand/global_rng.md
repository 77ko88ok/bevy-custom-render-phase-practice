**fastrand > global_rng**

# Module: global_rng

## Contents

**Functions**

- [`alphabetic`](#alphabetic) - Generates a random `char` in range a-z and A-Z.
- [`alphanumeric`](#alphanumeric) - Generates a random `char` in range a-z, A-Z and 0-9.
- [`bool`](#bool) - Generates a random `bool`.
- [`char`](#char) - Generates a random `char` in the given range.
- [`choice`](#choice) - Choose an item from an iterator at random.
- [`choose_multiple`](#choose_multiple) - Collects `amount` values at random from the iterable into a vector.
- [`digit`](#digit) - Generates a random digit in the given `base`.
- [`f32`](#f32) - Generates a random `f32` in range `0..1`.
- [`f32_inclusive`](#f32_inclusive) - Generates a random `f32` in range `0..=1`.
- [`f64`](#f64) - Generates a random `f64` in range `0..1`.
- [`f64_inclusive`](#f64_inclusive) - Generates a random `f64` in range `0..=1`.
- [`fill`](#fill) - Fill a byte slice with random data.
- [`get_seed`](#get_seed) - Gives back **current** seed that is being held by the thread-local generator.
- [`i128`](#i128) - Generates a random `i128` in the given range.
- [`i16`](#i16) - Generates a random `i16` in the given range.
- [`i32`](#i32) - Generates a random `i32` in the given range.
- [`i64`](#i64) - Generates a random `i64` in the given range.
- [`i8`](#i8) - Generates a random `i8` in the given range.
- [`isize`](#isize) - Generates a random `isize` in the given range.
- [`lowercase`](#lowercase) - Generates a random `char` in range a-z.
- [`seed`](#seed) - Initializes the thread-local generator with the given seed.
- [`shuffle`](#shuffle) - Shuffles a slice randomly.
- [`u128`](#u128) - Generates a random `u128` in the given range.
- [`u16`](#u16) - Generates a random `u16` in the given range.
- [`u32`](#u32) - Generates a random `u32` in the given range.
- [`u64`](#u64) - Generates a random `u64` in the given range.
- [`u8`](#u8) - Generates a random `u8` in the given range.
- [`uppercase`](#uppercase) - Generates a random `char` in range A-Z.
- [`usize`](#usize) - Generates a random `usize` in the given range.

---

## fastrand::global_rng::alphabetic

*Function*

Generates a random `char` in range a-z and A-Z.

```rust
fn alphabetic() -> char
```



## fastrand::global_rng::alphanumeric

*Function*

Generates a random `char` in range a-z, A-Z and 0-9.

```rust
fn alphanumeric() -> char
```



## fastrand::global_rng::bool

*Function*

Generates a random `bool`.

```rust
fn bool() -> bool
```



## fastrand::global_rng::char

*Function*

Generates a random `char` in the given range.

Panics if the range is empty.

```rust
fn char<impl RangeBounds<char>>(range: impl Trait) -> char
```



## fastrand::global_rng::choice

*Function*

Choose an item from an iterator at random.

This function may have an unexpected result if the `len()` property of the
iterator does not match the actual number of items in the iterator. If
the iterator is empty, this returns `None`.

```rust
fn choice<I>(iter: I) -> Option<<I as >::Item>
```



## fastrand::global_rng::choose_multiple

*Function*

Collects `amount` values at random from the iterable into a vector.

```rust
fn choose_multiple<I>(source: I, amount: usize) -> std::vec::Vec<<I as >::Item>
```



## fastrand::global_rng::digit

*Function*

Generates a random digit in the given `base`.

Digits are represented by `char`s in range 0-9 and a-z.

Panics if the base is zero or greater than 36.

```rust
fn digit(base: u32) -> char
```



## fastrand::global_rng::f32

*Function*

Generates a random `f32` in range `0..1`.

```rust
fn f32() -> f32
```



## fastrand::global_rng::f32_inclusive

*Function*

Generates a random `f32` in range `0..=1`.

```rust
fn f32_inclusive() -> f32
```



## fastrand::global_rng::f64

*Function*

Generates a random `f64` in range `0..1`.

```rust
fn f64() -> f64
```



## fastrand::global_rng::f64_inclusive

*Function*

Generates a random `f64` in range `0..=1`.

```rust
fn f64_inclusive() -> f64
```



## fastrand::global_rng::fill

*Function*

Fill a byte slice with random data.

```rust
fn fill(slice: & mut [u8])
```



## fastrand::global_rng::get_seed

*Function*

Gives back **current** seed that is being held by the thread-local generator.

```rust
fn get_seed() -> u64
```



## fastrand::global_rng::i128

*Function*

Generates a random `i128` in the given range.

Panics if the range is empty.

```rust
fn i128<impl RangeBounds<i128>>(range: impl Trait) -> i128
```



## fastrand::global_rng::i16

*Function*

Generates a random `i16` in the given range.

Panics if the range is empty.

```rust
fn i16<impl RangeBounds<i16>>(range: impl Trait) -> i16
```



## fastrand::global_rng::i32

*Function*

Generates a random `i32` in the given range.

Panics if the range is empty.

```rust
fn i32<impl RangeBounds<i32>>(range: impl Trait) -> i32
```



## fastrand::global_rng::i64

*Function*

Generates a random `i64` in the given range.

Panics if the range is empty.

```rust
fn i64<impl RangeBounds<i64>>(range: impl Trait) -> i64
```



## fastrand::global_rng::i8

*Function*

Generates a random `i8` in the given range.

Panics if the range is empty.

```rust
fn i8<impl RangeBounds<i8>>(range: impl Trait) -> i8
```



## fastrand::global_rng::isize

*Function*

Generates a random `isize` in the given range.

Panics if the range is empty.

```rust
fn isize<impl RangeBounds<isize>>(range: impl Trait) -> isize
```



## fastrand::global_rng::lowercase

*Function*

Generates a random `char` in range a-z.

```rust
fn lowercase() -> char
```



## fastrand::global_rng::seed

*Function*

Initializes the thread-local generator with the given seed.

```rust
fn seed(seed: u64)
```



## fastrand::global_rng::shuffle

*Function*

Shuffles a slice randomly.

```rust
fn shuffle<T>(slice: & mut [T])
```



## fastrand::global_rng::u128

*Function*

Generates a random `u128` in the given range.

Panics if the range is empty.

```rust
fn u128<impl RangeBounds<u128>>(range: impl Trait) -> u128
```



## fastrand::global_rng::u16

*Function*

Generates a random `u16` in the given range.

Panics if the range is empty.

```rust
fn u16<impl RangeBounds<u16>>(range: impl Trait) -> u16
```



## fastrand::global_rng::u32

*Function*

Generates a random `u32` in the given range.

Panics if the range is empty.

```rust
fn u32<impl RangeBounds<u32>>(range: impl Trait) -> u32
```



## fastrand::global_rng::u64

*Function*

Generates a random `u64` in the given range.

Panics if the range is empty.

```rust
fn u64<impl RangeBounds<u64>>(range: impl Trait) -> u64
```



## fastrand::global_rng::u8

*Function*

Generates a random `u8` in the given range.

Panics if the range is empty.

```rust
fn u8<impl RangeBounds<u8>>(range: impl Trait) -> u8
```



## fastrand::global_rng::uppercase

*Function*

Generates a random `char` in range A-Z.

```rust
fn uppercase() -> char
```



## fastrand::global_rng::usize

*Function*

Generates a random `usize` in the given range.

Panics if the range is empty.

```rust
fn usize<impl RangeBounds<usize>>(range: impl Trait) -> usize
```




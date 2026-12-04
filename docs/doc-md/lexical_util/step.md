**lexical_util > step**

# Module: step

## Contents

**Functions**

- [`max_step`](#max_step) - Get the maximum number of digits that can be processed without overflowing.
- [`min_step`](#min_step) - Get the number of digits that can be always processed without overflowing.
- [`u64_step`](#u64_step) - Calculate the number of digits that can be processed without overflowing a

---

## lexical_util::step::max_step

*Function*

Get the maximum number of digits that can be processed without overflowing.

Calculate the number of digits that can be processed without overflowing for
a given type, that is, it can process at least `radix^N`. This does not
necessarily mean it can process every value in the range `[0, radix^(N+1))`.

For example, with [`u8`] with radix `10`, we have a maximum value of `255`,
so we have a max step of `3`: that is, it can process up to 3 digits (`[100,
256)`), even if it **cannot** process every 3 digit value (`[256, 1000)`).

```rust
fn max_step(radix: u32, bits: usize, is_signed: bool) -> usize
```



## lexical_util::step::min_step

*Function*

Get the number of digits that can be always processed without overflowing.

Calculate the number of digits that can always be processed without
overflowing for a given type, that is, it can process every (positive) value
in the range `[0, radix^N)` where `N` is the number of digits.

For example, with [`u8`] with radix `10`, we have a maximum value of `255`,
so we have a min step of `2`: that is, we can always process values from
`[0, 10^2)` (or `[0, 100)`).

```rust
fn min_step(radix: u32, bits: usize, is_signed: bool) -> usize
```



## lexical_util::step::u64_step

*Function*

Calculate the number of digits that can be processed without overflowing a
[`u64`]. Helper function since this is used for 128-bit division.

This is an alias for [`min_step`] with `bits == 64` and `is_signed ==
false`.

```rust
fn u64_step(radix: u32) -> usize
```




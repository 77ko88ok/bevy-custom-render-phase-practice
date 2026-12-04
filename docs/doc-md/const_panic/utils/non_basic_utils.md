**const_panic > utils > non_basic_utils**

# Module: utils::non_basic_utils

## Contents

**Functions**

- [`flatten_panicvals`](#flatten_panicvals) - Flattens a `&[&[PanicVal<'a>]]` into a `[PanicVal<'a>; LEN]`.
- [`panicvals_id`](#panicvals_id) - For coercing a `&[PanicVal<'_>; LEN]` into a `&[PanicVal<'_>]`.
- [`slice_max_usize`](#slice_max_usize) - Gets the maximum value in `slice`, returns `0` if the slice is empty.

---

## const_panic::utils::non_basic_utils::flatten_panicvals

*Function*

Flattens a `&[&[PanicVal<'a>]]` into a `[PanicVal<'a>; LEN]`.

If `LEN` is greater than the amount of `PanicVal`s in the slices,
this fills the remaining array with [`PanicVal::EMPTY`].

# Panics

Panics if the amount of `PanicVal`s in the slices is greater than `LEN`.


```rust
fn flatten_panicvals<'a, const LEN>(input: &[&[crate::PanicVal<'a>]]) -> [crate::PanicVal<'a>; LEN]
```



## const_panic::utils::non_basic_utils::panicvals_id

*Function*

For coercing a `&[PanicVal<'_>; LEN]` into a `&[PanicVal<'_>]`.

```rust
fn panicvals_id<'a, 'b, const LEN>(array: &'b [crate::PanicVal<'a>; LEN]) -> &'b [crate::PanicVal<'a>]
```



## const_panic::utils::non_basic_utils::slice_max_usize

*Function*

Gets the maximum value in `slice`, returns `0` if the slice is empty.

# Example

```rust
use const_panic::utils::slice_max_usize;

assert_eq!(slice_max_usize(&[]), 0);
assert_eq!(slice_max_usize(&[3]), 3);
assert_eq!(slice_max_usize(&[5, 3]), 5);
assert_eq!(slice_max_usize(&[5, 8, 3]), 8);
assert_eq!(slice_max_usize(&[5, 13, 8, 3]), 13);

```

```rust
fn slice_max_usize(slice: &[usize]) -> usize
```




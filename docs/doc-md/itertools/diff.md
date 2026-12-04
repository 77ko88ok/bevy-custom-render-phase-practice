**itertools > diff**

# Module: diff

## Contents

**Enums**

- [`Diff`](#diff) - A type returned by the [`diff_with`] function.

**Functions**

- [`diff_with`](#diff_with) - Compares every element yielded by both `i` and `j` with the given function in lock-step and

---

## itertools::diff::Diff

*Enum*

A type returned by the [`diff_with`] function.

`Diff` represents the way in which the elements yielded by the iterator `I` differ to some
iterator `J`.

**Generic Parameters:**
- I
- J

**Variants:**
- `FirstMismatch(usize, crate::structs::PutBack<I>, crate::structs::PutBack<J>)` - The index of the first non-matching element along with both iterator's remaining elements
- `Shorter(usize, crate::structs::PutBack<I>)` - The total number of elements that were in `J` along with the remaining elements of `I`.
- `Longer(usize, crate::structs::PutBack<J>)` - The total number of elements that were in `I` along with the remaining elements of `J`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## itertools::diff::diff_with

*Function*

Compares every element yielded by both `i` and `j` with the given function in lock-step and
returns a [`Diff`] which describes how `j` differs from `i`.

If the number of elements yielded by `j` is less than the number of elements yielded by `i`,
the number of `j` elements yielded will be returned along with `i`'s remaining elements as
`Diff::Shorter`.

If the two elements of a step differ, the index of those elements along with the remaining
elements of both `i` and `j` are returned as `Diff::FirstMismatch`.

If `i` becomes exhausted before `j` becomes exhausted, the number of elements in `i` along with
the remaining `j` elements will be returned as `Diff::Longer`.

```rust
fn diff_with<I, J, F>(i: I, j: J, is_equal: F) -> Option<Diff<<I as >::IntoIter, <J as >::IntoIter>>
```




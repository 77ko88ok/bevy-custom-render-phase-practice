**itertools > zip_eq_impl**

# Module: zip_eq_impl

## Contents

**Structs**

- [`ZipEq`](#zipeq) - An iterator which iterates two other iterators simultaneously

**Functions**

- [`zip_eq`](#zip_eq) - Zips two iterators but **panics** if they are not of the same length.

---

## itertools::zip_eq_impl::ZipEq

*Struct*

An iterator which iterates two other iterators simultaneously
and panic if they have different lengths.

See [`.zip_eq()`](crate::Itertools::zip_eq) for more information.

**Generic Parameters:**
- I
- J

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::zip_eq_impl::zip_eq

*Function*

Zips two iterators but **panics** if they are not of the same length.

[`IntoIterator`] enabled version of [`Itertools::zip_eq`](crate::Itertools::zip_eq).

```
use itertools::zip_eq;

let data = [1, 2, 3, 4, 5];
for (a, b) in zip_eq(&data[..data.len() - 1], &data[1..]) {
    /* loop body */
    # let _ = (a, b);
}
```

```rust
fn zip_eq<I, J>(i: I, j: J) -> ZipEq<<I as >::IntoIter, <J as >::IntoIter>
```




**itertools > ziptuple**

# Module: ziptuple

## Contents

**Structs**

- [`Zip`](#zip) - See [`multizip`] for more information.

**Functions**

- [`multizip`](#multizip) - An iterator that generalizes `.zip()` and allows running multiple iterators in lockstep.

---

## itertools::ziptuple::Zip

*Struct*

See [`multizip`] for more information.

**Generic Parameters:**
- T

**Traits:** ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G, H, I, J, K)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G, H)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D, E)) -> Self`
- **From**
  - `fn from(t: (A, B)) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G, H, I, J, K, L)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G, H, I)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D, E, F)) -> Self`
- **From**
  - `fn from(t: (A, B, C)) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G, H, I, J)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D, E, F, G)) -> Self`
- **From**
  - `fn from(t: (A, B, C, D)) -> Self`
- **From**
  - `fn from(t: (A)) -> Self`



## itertools::ziptuple::multizip

*Function*

An iterator that generalizes `.zip()` and allows running multiple iterators in lockstep.

The iterator `Zip<(I, J, ..., M)>` is formed from a tuple of iterators (or values that
implement [`IntoIterator`]) and yields elements
until any of the subiterators yields `None`.

The iterator element type is a tuple like like `(A, B, ..., E)` where `A` to `E` are the
element types of the subiterator.

**Note:** The result of this function is a value of a named type (`Zip<(I, J,
..)>` of each component iterator `I, J, ...`) if each component iterator is
nameable.

Prefer [`izip!()`](crate::izip) over `multizip` for the performance benefits of using the
standard library `.zip()`. Prefer `multizip` if a nameable type is needed.

```
use itertools::multizip;

// iterate over three sequences side-by-side
let mut results = [0, 0, 0, 0];
let inputs = [3, 7, 9, 6];

for (r, index, input) in multizip((&mut results, 0..10, &inputs)) {
    *r = index * 10 + input;
}

assert_eq!(results, [0 + 3, 10 + 7, 29, 36]);
```

```rust
fn multizip<T, U>(t: U) -> Zip<T>
```




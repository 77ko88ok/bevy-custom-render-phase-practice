**itertools > process_results_impl**

# Module: process_results_impl

## Contents

**Structs**

- [`ProcessResults`](#processresults) - An iterator that produces only the `T` values as long as the

**Functions**

- [`process_results`](#process_results) - “Lift” a function of the values of an iterator so that it can process

---

## itertools::process_results_impl::ProcessResults

*Struct*

An iterator that produces only the `T` values as long as the
inner iterator produces `Ok(T)`.

Used by [`process_results`](crate::process_results), see its docs
for more information.

**Generic Parameters:**
- 'a
- I
- E

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::process_results_impl::process_results

*Function*

“Lift” a function of the values of an iterator so that it can process
an iterator of `Result` values instead.

[`IntoIterator`] enabled version of [`Itertools::process_results`].

```rust
fn process_results<I, F, T, E, R>(iterable: I, processor: F) -> Result<R, E>
```




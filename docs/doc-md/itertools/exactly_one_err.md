**itertools > exactly_one_err**

# Module: exactly_one_err

## Contents

**Structs**

- [`ExactlyOneError`](#exactlyoneerror) - Iterator returned for the error case of `Itertools::exactly_one()`

---

## itertools::exactly_one_err::ExactlyOneError

*Struct*

Iterator returned for the error case of `Itertools::exactly_one()`
This iterator yields exactly the same elements as the input iterator.

During the execution of `exactly_one` the iterator must be mutated.  This wrapper
effectively "restores" the state of the input iterator when it's handed back.

This is very similar to `PutBackN` except this iterator only supports 0-2 elements and does not
use a `Vec`.

**Generic Parameters:**
- I

**Traits:** Error, ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> FmtResult`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> FmtResult`
- **Clone**
  - `fn clone(self: &Self) -> Self`




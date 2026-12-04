**wyz > bidi**

# Module: bidi

## Contents

**Structs**

- [`Bidi`](#bidi) -  An iterator that conditionally reverses itself upon creation.

**Traits**

- [`BidiIterator`](#bidiiterator) - Extension trait that provides `.bidi()` for all double-ended iterators.

---

## wyz::bidi::Bidi

*Struct*

 An iterator that conditionally reverses itself upon creation.

This acts as a conditional `.rev()` adapter: it reverses the direction of
iteration, swapping `.next()` and `.next_back()`, but only if the provided
condition is true. If the condition is false, then iteration proceeds normally.

The condition is only evaluated when the adapter is constructed, and all calls
to drive the iterator are branchless.

## Usage

This can be constructed directly with `Bidi::new(some_iterator)`, but it is more
conveniently accessed as an extension method on double-ended iterators. Import
`wyz::BidiIterator` or `wyz::bidi::*;` and then call `.bidi()` in your iterator
adapter sequence.

## Examples

This can be used to hand-roll a `memmove` implementation that correctly handles
the case where the destination begins in the source region:

```rust
use wyz::bidi::*;

unsafe fn memmove<T>(from: *const T, to: *mut T, count: usize) {
 let src = from .. from.add(count);
 let rev = src.contains(&(to as *const T));
 for idx in (0 .. count).bidi(rev) {
  to.add(idx).write(from.add(idx).read());
 }
}
```

This example detects if `to` is between `from` and `from.add(count)` and uses
that to determine whether to iterate forward from `0` to `count - 1` or backward
from `count - 1` to `0`.

**Generic Parameters:**
- I

**Methods:**

- `fn new<II>(iter: II, cond: bool) -> Self` - Applies the `Bidi` adapter to a double-ended iterator and selects the

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## wyz::bidi::BidiIterator

*Trait*

Extension trait that provides `.bidi()` for all double-ended iterators.

**Methods:**

- `bidi`: Conditionally reverses the direction of iteration.




**itertools > tuple_impl**

# Module: tuple_impl

## Contents

**Structs**

- [`CircularTupleWindows`](#circulartuplewindows) - An iterator over all windows, wrapping back to the first elements when the
- [`TupleBuffer`](#tuplebuffer) - An iterator over a incomplete tuple.
- [`TupleWindows`](#tuplewindows) - An iterator over all contiguous windows that produces tuples of a specific size.
- [`Tuples`](#tuples) - An iterator that groups the items in tuples of a specific size.

**Traits**

- [`HomogeneousTuple`](#homogeneoustuple) - Implemented for homogeneous tuples of size up to 12.
- [`TupleCollect`](#tuplecollect)

---

## itertools::tuple_impl::CircularTupleWindows

*Struct*

An iterator over all windows, wrapping back to the first elements when the
window would otherwise exceed the length of the iterator, producing tuples
of a specific size.

See [`.circular_tuple_windows()`](crate::Itertools::circular_tuple_windows) for more
information.

**Generic Parameters:**
- I
- T

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## itertools::tuple_impl::HomogeneousTuple

*Trait*

Implemented for homogeneous tuples of size up to 12.



## itertools::tuple_impl::TupleBuffer

*Struct*

An iterator over a incomplete tuple.

See [`.tuples()`](crate::Itertools::tuples) and
[`Tuples::into_buffer()`].

**Generic Parameters:**
- T

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::tuple_impl::TupleCollect

*Trait*

**Methods:**

- `Item`
- `Buffer`
- `buffer_len`
- `collect_from_iter`
- `collect_from_iter_no_buf`
- `num_items`
- `left_shift_push`



## itertools::tuple_impl::TupleWindows

*Struct*

An iterator over all contiguous windows that produces tuples of a specific size.

See [`.tuple_windows()`](crate::Itertools::tuple_windows) for more
information.

**Generic Parameters:**
- I
- T

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::tuple_impl::Tuples

*Struct*

An iterator that groups the items in tuples of a specific size.

See [`.tuples()`](crate::Itertools::tuples) for more information.

**Generic Parameters:**
- I
- T

**Methods:**

- `fn into_buffer(self: Self) -> TupleBuffer<T>` - Return a buffer with the produced items that was not enough to be grouped in a tuple.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`




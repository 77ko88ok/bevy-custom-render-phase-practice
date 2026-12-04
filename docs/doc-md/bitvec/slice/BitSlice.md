**bitvec > slice > BitSlice**

# Module: slice::BitSlice

## Contents

**Functions**

- [`as_bitptr_range`](#as_bitptr_range) - Views the bit-slice as a half-open range of bit-pointers, to its first
- [`as_mut_bitptr`](#as_mut_bitptr) - Gets a raw, write-capable pointer to the zeroth bit of the bit-slice.
- [`as_mut_bitptr_range`](#as_mut_bitptr_range) - Views the bit-slice as a half-open range of write-capable bit-pointers,
- [`as_ptr_range`](#as_ptr_range) - Produces a range of bit-pointers to each bit in the bit-slice.
- [`bit_domain_mut`](#bit_domain_mut) - Partitions a mutable bit-slice into maybe-contended and
- [`chunks`](#chunks) - Iterates over non-overlapping subslices of a bit-slice.
- [`chunks_exact`](#chunks_exact) - Iterates over non-overlapping subslices of a bit-slice.
- [`chunks_exact_mut`](#chunks_exact_mut) - Iterates over non-overlapping mutable subslices of a bit-slice.
- [`chunks_mut`](#chunks_mut) - Iterates over non-overlapping mutable subslices of a bit-slice.
- [`copy_from_bitslice`](#copy_from_bitslice) - Copies all bits from `src` into `self`, using batched acceleration when
- [`domain`](#domain) - Views the underlying memory of a bit-slice, removing alias protections
- [`fill`](#fill) - Fills the bit-slice with a given bit.
- [`from_element`](#from_element) - Constructs a shared `&BitSlice` reference over a shared element.
- [`from_element_mut`](#from_element_mut) - Constructs an exclusive `&mut BitSlice` reference over an element.
- [`from_slice`](#from_slice) - Constructs a shared `&BitSlice` reference over a slice of elements.
- [`from_slice_mut`](#from_slice_mut) - Constructs an exclusive `&mut BitSlice` reference over a slice of
- [`get`](#get) - Gets a reference to a single bit or a subsection of the bit-slice,
- [`get_mut`](#get_mut) - Gets a mutable reference to a single bit or a subsection of the
- [`iter`](#iter) - Produces an iterator over each bit in the bit-slice.
- [`iter_mut`](#iter_mut) - Produces a mutable iterator over each bit in the bit-slice.
- [`iter_ones`](#iter_ones) - Enumerates the index of each bit in a bit-slice set to `1`.
- [`iter_zeros`](#iter_zeros) - Enumerates the index of each bit in a bit-slice cleared to `0`.
- [`rchunks`](#rchunks) - Iterates over non-overlapping subslices of a bit-slice, from the back
- [`rchunks_exact`](#rchunks_exact) - Iterates over non-overlapping subslices of a bit-slice, from the back
- [`rchunks_exact_mut`](#rchunks_exact_mut) - Iterates over non-overlapping mutable subslices of a bit-slice, from the
- [`rchunks_mut`](#rchunks_mut) - Iterates over non-overlapping mutable subslices of a bit-slice, from the
- [`replace`](#replace) - Writes a new value into a bit, and returns its previous value.
- [`rsplit`](#rsplit) - Iterates over subslices separated by bits that match a predicate, from
- [`rsplit_mut`](#rsplit_mut) - Iterates over mutable subslices separated by bits that match a
- [`rsplitn`](#rsplitn) - Iterates over mutable subslices separated by bits that match a
- [`rsplitn_mut`](#rsplitn_mut) - Iterates over mutable subslices separated by bits that match a
- [`set`](#set) - Writes a new value into a single bit.
- [`set_unchecked`](#set_unchecked) - Writes a new value into a single bit, without bounds checking.
- [`split`](#split) - Iterates over subslices separated by bits that match a predicate. The
- [`split_at`](#split_at) - Splits a bit-slice in two parts at an index.
- [`split_at_mut`](#split_at_mut) - Splits a mutable bit-slice in two parts at an index.
- [`split_inclusive`](#split_inclusive) - Iterates over subslices separated by bits that match a predicate. Unlike
- [`split_inclusive_mut`](#split_inclusive_mut) - Iterates over mutable subslices separated by bits that match a
- [`split_mut`](#split_mut) - Iterates over mutable subslices separated by bits that match a
- [`splitn`](#splitn) - Iterates over subslices separated by bits that match a predicate, giving
- [`splitn_mut`](#splitn_mut) - Iterates over mutable subslices separated by bits that match a
- [`starts_with`](#starts_with) - Tests if the bit-slice begins with the given sequence.
- [`swap`](#swap) - Exchanges the bit values at two indices.
- [`try_from_slice`](#try_from_slice) - Attempts to construct a shared `&BitSlice` reference over a slice of
- [`try_from_slice_mut`](#try_from_slice_mut) - Attempts to construct an exclusive `&mut BitSlice` reference over a
- [`windows`](#windows) - Iterates over consecutive windowing subslices in a bit-slice.

---

## bitvec::slice::BitSlice::as_bitptr_range

*Function*

Views the bit-slice as a half-open range of bit-pointers, to its first
bit *in* the bit-slice and first bit *beyond* it.

## Original

[`slice::as_ptr_range`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_ptr_range)

## API Differences

This is renamed to indicate that it returns a `bitvec` structure, rather
than an ordinary `Range`.

## Notes

`BitSlice` does define a [`.as_ptr_range()`], which returns a
`Range<BitPtr>`. `BitPtrRange` has additional capabilities that
`Range<*const T>` and `Range<BitPtr>` do not.

[`.as_ptr_range()`]: Self::as_ptr_range

```rust
fn as_bitptr_range(self: &Self) -> BitPtrRange<Const, T, O>
```



## bitvec::slice::BitSlice::as_mut_bitptr

*Function*

Gets a raw, write-capable pointer to the zeroth bit of the bit-slice.

## Original

[`slice::as_mut_ptr`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_mut_ptr)

## API Differences

This is renamed in order to indicate that it is returning a `bitvec`
structure, not a raw pointer.

```rust
fn as_mut_bitptr(self: & mut Self) -> BitPtr<Mut, T, O>
```



## bitvec::slice::BitSlice::as_mut_bitptr_range

*Function*

Views the bit-slice as a half-open range of write-capable bit-pointers,
to its first bit *in* the bit-slice and the first bit *beyond* it.

## Original

[`slice::as_mut_ptr_range`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_mut_ptr_range)

## API Differences

This is renamed to indicate that it returns a `bitvec` structure, rather
than an ordinary `Range`.

## Notes

`BitSlice` does define a [`.as_mut_ptr_range()`], which returns a
`Range<BitPtr>`. `BitPtrRange` has additional capabilities that
`Range<*mut T>` and `Range<BitPtr>` do not.

```rust
fn as_mut_bitptr_range(self: & mut Self) -> BitPtrRange<Mut, T, O>
```



## bitvec::slice::BitSlice::as_ptr_range

*Function*

Produces a range of bit-pointers to each bit in the bit-slice.

This is a standard-library range, which has no real functionality for
pointer types. You should prefer [`.as_bitptr_range()`] instead, as it
produces a custom structure that provides expected ranging
functionality.

## Original

[`slice::as_ptr_range`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_ptr_range)

[`.as_bitptr_range()`]: Self::as_bitptr_range

```rust
fn as_ptr_range(self: &Self) -> Range<BitPtr<Const, T, O>>
```



## bitvec::slice::BitSlice::bit_domain_mut

*Function*

Partitions a mutable bit-slice into maybe-contended and
known-uncontended parts.

The documentation of `BitDomain` goes into this in more detail. In
short, this produces a `&mut BitSlice` that is as large as possible
without requiring alias protection, as well as any bits that were not
able to be included in the unaliased bit-slice.

```rust
fn bit_domain_mut(self: & mut Self) -> BitDomain<Mut, T, O>
```



## bitvec::slice::BitSlice::chunks

*Function*

Iterates over non-overlapping subslices of a bit-slice.

Unlike `.windows()`, the subslices this yields do not overlap with each
other. If `self.len()` is not an even multiple of `chunk_size`, then the
last chunk yielded will be shorter.

## Original

[`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks)

## Sibling Methods

- [`.chunks_mut()`] has the same division logic, but each yielded
  bit-slice is mutable.
- [`.chunks_exact()`] does not yield the final chunk if it is shorter
  than `chunk_size`.
- [`.rchunks()`] iterates from the back of the bit-slice to the front,
  with the final, possibly-shorter, segment at the front edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let mut iter = bits.chunks(2);

assert_eq!(iter.next(), Some(bits![0, 1]));
assert_eq!(iter.next(), Some(bits![0, 0]));
assert_eq!(iter.next(), Some(bits![1]));
assert!(iter.next().is_none());
```

[`.chunks_exact()`]: Self::chunks_exact
[`.chunks_mut()`]: Self::chunks_mut
[`.rchunks()`]: Self::rchunks

```rust
fn chunks(self: &Self, chunk_size: usize) -> Chunks<T, O>
```



## bitvec::slice::BitSlice::chunks_exact

*Function*

Iterates over non-overlapping subslices of a bit-slice.

If `self.len()` is not an even multiple of `chunk_size`, then the last
few bits are not yielded by the iterator at all. They can be accessed
with the [`.remainder()`] method if the iterator is bound to a name.

## Original

[`slice::chunks_exact`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_exact)

## Sibling Methods

- [`.chunks()`] yields any leftover bits at the end as a shorter chunk
  during iteration.
- [`.chunks_exact_mut()`] has the same division logic, but each yielded
  bit-slice is mutable.
- [`.rchunks_exact()`] iterates from the back of the bit-slice to the
  front, with the unyielded remainder segment at the front edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let mut iter = bits.chunks_exact(2);

assert_eq!(iter.next(), Some(bits![0, 1]));
assert_eq!(iter.next(), Some(bits![0, 0]));
assert!(iter.next().is_none());
assert_eq!(iter.remainder(), bits![1]);
```

[`.chunks()`]: Self::chunks
[`.chunks_exact_mut()`]: Self::chunks_exact_mut
[`.rchunks_exact()`]: Self::rchunks_exact
[`.remainder()`]: crate::slice::ChunksExact::remainder

```rust
fn chunks_exact(self: &Self, chunk_size: usize) -> ChunksExact<T, O>
```



## bitvec::slice::BitSlice::chunks_exact_mut

*Function*

Iterates over non-overlapping mutable subslices of a bit-slice.

If `self.len()` is not an even multiple of `chunk_size`, then the last
few bits are not yielded by the iterator at all. They can be accessed
with the [`.into_remainder()`] method if the iterator is bound to a
name.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::chunks_exact_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_exact_mut)

## Sibling Methods

- [`.chunks_mut()`] yields any leftover bits at the end as a shorter
  chunk during iteration.
- [`.chunks_exact()`] has the same division logic, but each yielded
  bit-slice is immutable.
- [`.rchunks_exact_mut()`] iterates from the back of the bit-slice
  forwards, with the unyielded remainder segment at the front edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut u8, Msb0; 0; 5];
let mut iter = bits.chunks_exact_mut(2);

for (idx, chunk) in iter.by_ref().enumerate() {
  chunk.store(idx + 1);
}
iter.into_remainder().store(1u8);

assert_eq!(bits, bits![0, 1, 1, 0, 1]);
//                       remainder ^
```

[`.chunks_exact()`]: Self::chunks_exact
[`.chunks_mut()`]: Self::chunks_mut
[`.into_remainder()`]: crate::slice::ChunksExactMut::into_remainder
[`.rchunks_exact_mut()`]: Self::rchunks_exact_mut
[`.remove_alias()`]: crate::slice::ChunksExactMut::remove_alias

```rust
fn chunks_exact_mut(self: & mut Self, chunk_size: usize) -> ChunksExactMut<T, O>
```



## bitvec::slice::BitSlice::chunks_mut

*Function*

Iterates over non-overlapping mutable subslices of a bit-slice.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::chunks_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_mut)

## Sibling Methods

- [`.chunks()`] has the same division logic, but each yielded bit-slice
  is immutable.
- [`.chunks_exact_mut()`] does not yield the final chunk if it is
  shorter than `chunk_size`.
- [`.rchunks_mut()`] iterates from the back of the bit-slice to the
  front, with the final, possibly-shorter, segment at the front edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut u8, Msb0; 0; 5];

for (idx, chunk) in unsafe {
  bits.chunks_mut(2).remove_alias()
}.enumerate() {
  chunk.store(idx + 1);
}
assert_eq!(bits, bits![0, 1, 1, 0, 1]);
//                     ^^^^  ^^^^  ^
```

[`.chunks()`]: Self::chunks
[`.chunks_exact_mut()`]: Self::chunks_exact_mut
[`.rchunks_mut()`]: Self::rchunks_mut
[`.remove_alias()`]: crate::slice::ChunksMut::remove_alias

```rust
fn chunks_mut(self: & mut Self, chunk_size: usize) -> ChunksMut<T, O>
```



## bitvec::slice::BitSlice::copy_from_bitslice

*Function*

Copies all bits from `src` into `self`, using batched acceleration when
possible.

`self` and `src` must have the same length.

## Original

[`slice::copy_from_slice`](https://doc.rust-lang.org/std/primitive.slice.html#method.copy_from_slice)

## Panics

This panics if the two bit-slices have different lengths.

## Examples

```rust
use bitvec::prelude::*;
```

```rust
fn copy_from_bitslice(self: & mut Self, src: &Self)
```



## bitvec::slice::BitSlice::domain

*Function*

Views the underlying memory of a bit-slice, removing alias protections
where possible.

The documentation of `Domain` goes into this in more detail. In short,
this produces a `&[T]` slice with alias protections removed, covering
all elements that `self` completely fills. Partially-used elements on
either the front or back edge of the slice are returned separately.

```rust
fn domain(self: &Self) -> Domain<Const, T, O>
```



## bitvec::slice::BitSlice::fill

*Function*

Fills the bit-slice with a given bit.

This is a recent stabilization in the standard library. `bitvec`
previously offered this behavior as the novel API `.set_all()`. That
method name is now removed in favor of this standard-library analogue.

## Original

[`slice::fill`](https://doc.rust-lang.org/std/primitive.slice.html#method.fill)

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0; 5];
bits.fill(true);
assert_eq!(bits, bits![1; 5]);
```

```rust
fn fill(self: & mut Self, value: bool)
```



## bitvec::slice::BitSlice::from_element

*Function*

Constructs a shared `&BitSlice` reference over a shared element.

The [`BitView`] trait, implemented on all [`BitStore`] implementors,
provides a [`.view_bits::<O>()`] method which delegates to this function
and may be more convenient for you to write.

## Parameters

- `elem`: A shared reference to a memory element.

## Returns

A shared `&BitSlice` over `elem`.

## Examples

```rust
use bitvec::prelude::*;

let elem = 0u8;
let bits = BitSlice::<_, Lsb0>::from_element(&elem);
assert_eq!(bits.len(), 8);

let bits = elem.view_bits::<Lsb0>();
```

[`BitStore`]: crate::store::BitStore
[`BitView`]: crate::view::BitView
[`.view_bits::<O>()`]: crate::view::BitView::view_bits

```rust
fn from_element(elem: &T) -> &Self
```



## bitvec::slice::BitSlice::from_element_mut

*Function*

Constructs an exclusive `&mut BitSlice` reference over an element.

The [`BitView`] trait, implemented on all [`BitStore`] implementors,
provides a [`.view_bits_mut::<O>()`] method which delegates to this
function and may be more convenient for you to write.

## Parameters

- `elem`: An exclusive reference to a memory element.

## Returns

An exclusive `&mut BitSlice` over `elem`.

Note that the original `elem` reference will be inaccessible for the
duration of the returned bit-slice handle’s lifetime.

## Examples

```rust
use bitvec::prelude::*;

let mut elem = 0u8;
let bits = BitSlice::<_, Lsb0>::from_element_mut(&mut elem);
bits.set(1, true);
assert!(bits[1]);
assert_eq!(elem, 2);

let bits = elem.view_bits_mut::<Lsb0>();
```

[`BitStore`]: crate::store::BitStore
[`BitView`]: crate::view::BitView
[`.view_bits_mut::<O>()`]: crate::view::BitView::view_bits_mut

```rust
fn from_element_mut(elem: & mut T) -> & mut Self
```



## bitvec::slice::BitSlice::from_slice

*Function*

Constructs a shared `&BitSlice` reference over a slice of elements.

The [`BitView`] trait, implemented on all `[T]` slices, provides a
[`.view_bits::<O>()`] method which delegates to this function and may be
more convenient for you to write.

## Parameters

- `slice`: A shared reference to a slice of memory elements.

## Returns

A shared `BitSlice` reference over all of `slice`.

## Panics

This will panic if `slice` is too long to encode as a bit-slice view.

## Examples

```rust
use bitvec::prelude::*;

let data = [0u16, 1];
let bits = BitSlice::<_, Lsb0>::from_slice(&data);
assert!(bits[16]);

let bits = data.view_bits::<Lsb0>();
```

[`BitView`]: crate::view::BitView
[`.view_bits::<O>()`]: crate::view::BitView::view_bits

```rust
fn from_slice(slice: &[T]) -> &Self
```



## bitvec::slice::BitSlice::from_slice_mut

*Function*

Constructs an exclusive `&mut BitSlice` reference over a slice of
elements.

The [`BitView`] trait, implemented on all `[T]` slices, provides a
[`.view_bits_mut::<O>()`] method which delegates to this function and
may be more convenient for you to write.

## Parameters

- `slice`: An exclusive reference to a slice of memory elements.

## Returns

An exclusive `&mut BitSlice` over all of `slice`.

## Panics

This panics if `slice` is too long to encode as a bit-slice view.

## Examples

```rust
use bitvec::prelude::*;

let mut data = [0u16; 2];
let bits = BitSlice::<_, Lsb0>::from_slice_mut(&mut data);
bits.set(0, true);
bits.set(17, true);
assert_eq!(data, [1, 2]);

let bits = data.view_bits_mut::<Lsb0>();
```

[`BitView`]: crate::view::BitView
[`.view_bits_mut::<O>()`]: crate::view::BitView::view_bits_mut

```rust
fn from_slice_mut(slice: & mut [T]) -> & mut Self
```



## bitvec::slice::BitSlice::get

*Function*

Gets a reference to a single bit or a subsection of the bit-slice,
depending on the type of `index`.

- If given a `usize`, this produces a reference structure to the `bool`
  at the position.
- If given any form of range, this produces a smaller bit-slice.

This returns `None` if the `index` departs the bounds of `self`.

## Original

[`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)

## API Differences

`BitSliceIndex` uses discrete types for immutable and mutable
references, rather than a single referent type.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0];
assert_eq!(bits.get(1).as_deref(), Some(&true));
assert_eq!(bits.get(0 .. 2), Some(bits![0, 1]));
assert!(bits.get(3).is_none());
assert!(bits.get(0 .. 4).is_none());
```

```rust
fn get<'a, I>(self: &'a Self, index: I) -> Option<<I as >::Immut>
```



## bitvec::slice::BitSlice::get_mut

*Function*

Gets a mutable reference to a single bit or a subsection of the
bit-slice, depending on the type of `index`.

- If given a `usize`, this produces a reference structure to the `bool`
  at the position.
- If given any form of range, this produces a smaller bit-slice.

This returns `None` if the `index` departs the bounds of `self`.

## Original

[`slice::get_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_mut)

## API Differences

`BitSliceIndex` uses discrete types for immutable and mutable
references, rather than a single referent type.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0; 3];

*bits.get_mut(0).unwrap() = true;
bits.get_mut(1 ..).unwrap().fill(true);
assert_eq!(bits, bits![1; 3]);
```

```rust
fn get_mut<'a, I>(self: &'a  mut Self, index: I) -> Option<<I as >::Mut>
```



## bitvec::slice::BitSlice::iter

*Function*

Produces an iterator over each bit in the bit-slice.

## Original

[`slice::iter`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter)

## API Differences

This iterator yields proxy-reference structures, not `&bool`. It can be
adapted to yield `&bool` with the [`.by_refs()`] method, or `bool` with
[`.by_vals()`].

This iterator, and its adapters, are fast. Do not try to be more clever
than them by abusing `.as_bitptr_range()`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 1];
let mut iter = bits.iter();

assert!(!iter.next().unwrap());
assert!( iter.next().unwrap());
assert!( iter.next_back().unwrap());
assert!(!iter.next_back().unwrap());
assert!( iter.next().is_none());
```

[`.by_refs()`]: crate::slice::Iter::by_refs
[`.by_vals()`]: crate::slice::Iter::by_vals

```rust
fn iter(self: &Self) -> Iter<T, O>
```



## bitvec::slice::BitSlice::iter_mut

*Function*

Produces a mutable iterator over each bit in the bit-slice.

## Original

[`slice::iter_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut)

## API Differences

This iterator yields proxy-reference structures, not `&mut bool`. In
addition, it marks each proxy as alias-tainted.

If you are using this in an ordinary loop and **not** keeping multiple
yielded proxy-references alive at the same scope, you may use the
[`.remove_alias()`] adapter to undo the alias marking.

This iterator is fast. Do not try to be more clever than it by abusing
`.as_mut_bitptr_range()`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0; 4];
let mut iter = bits.iter_mut();

iter.nth(1).unwrap().commit(true); // index 1
iter.next_back().unwrap().commit(true); // index 3

assert!(iter.next().is_some()); // index 2
assert!(iter.next().is_none()); // complete
assert_eq!(bits, bits![0, 1, 0, 1]);
```

[`.remove_alias()`]: crate::slice::IterMut::remove_alias

```rust
fn iter_mut(self: & mut Self) -> IterMut<T, O>
```



## bitvec::slice::BitSlice::iter_ones

*Function*

Enumerates the index of each bit in a bit-slice set to `1`.

This is a shorthand for a `.enumerate().filter_map()` iterator that
selects the index of each `true` bit; however, its implementation is
eligible for optimizations that the individual-bit iterator is not.

Specializations for the `Lsb0` and `Msb0` orderings allow processors
with instructions that seek particular bits within an element to operate
on whole elements, rather than on each bit individually.

## Examples

This example uses `.iter_ones()`, a `.filter_map()` that finds the index
of each set bit, and the known indices, in order to show that they have
equivalent behavior.

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1, 0, 0, 0, 1];

let iter_ones = bits.iter_ones();
let known_indices = [1, 4, 8].iter().copied();
let filter = bits.iter()
  .by_vals()
  .enumerate()
  .filter_map(|(idx, bit)| if bit { Some(idx) } else { None });
let all = iter_ones.zip(known_indices).zip(filter);

for ((iter_one, known), filtered) in all {
  assert_eq!(iter_one, known);
  assert_eq!(known, filtered);
}
```

```rust
fn iter_ones(self: &Self) -> IterOnes<T, O>
```



## bitvec::slice::BitSlice::iter_zeros

*Function*

Enumerates the index of each bit in a bit-slice cleared to `0`.

This is a shorthand for a `.enumerate().filter_map()` iterator that
selects the index of each `false` bit; however, its implementation is
eligible for optimizations that the individual-bit iterator is not.

Specializations for the `Lsb0` and `Msb0` orderings allow processors
with instructions that seek particular bits within an element to operate
on whole elements, rather than on each bit individually.

## Examples

This example uses `.iter_zeros()`, a `.filter_map()` that finds the
index of each cleared bit, and the known indices, in order to show that
they have equivalent behavior.

```rust
use bitvec::prelude::*;

let bits = bits![1, 0, 1, 1, 0, 1, 1, 1, 0];

let iter_zeros = bits.iter_zeros();
let known_indices = [1, 4, 8].iter().copied();
let filter = bits.iter()
  .by_vals()
  .enumerate()
  .filter_map(|(idx, bit)| if !bit { Some(idx) } else { None });
let all = iter_zeros.zip(known_indices).zip(filter);

for ((iter_zero, known), filtered) in all {
  assert_eq!(iter_zero, known);
  assert_eq!(known, filtered);
}
```

```rust
fn iter_zeros(self: &Self) -> IterZeros<T, O>
```



## bitvec::slice::BitSlice::rchunks

*Function*

Iterates over non-overlapping subslices of a bit-slice, from the back
edge.

Unlike `.chunks()`, this aligns its chunks to the back edge of `self`.
If `self.len()` is not an even multiple of `chunk_size`, then the
leftover partial chunk is `self[0 .. len % chunk_size]`.

## Original

[`slice::rchunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.rchunks)

## Sibling Methods

- [`.rchunks_mut()`] has the same division logic, but each yielded
  bit-slice is mutable.
- [`.rchunks_exact()`] does not yield the final chunk if it is shorter
  than `chunk_size`.
- [`.chunks()`] iterates from the front of the bit-slice to the back,
  with the final, possibly-shorter, segment at the back edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let mut iter = bits.rchunks(2);

assert_eq!(iter.next(), Some(bits![0, 1]));
assert_eq!(iter.next(), Some(bits![1, 0]));
assert_eq!(iter.next(), Some(bits![0]));
assert!(iter.next().is_none());
```

[`.chunks()`]: Self::chunks
[`.rchunks_exact()`]: Self::rchunks_exact
[`.rchunks_mut()`]: Self::rchunks_mut

```rust
fn rchunks(self: &Self, chunk_size: usize) -> RChunks<T, O>
```



## bitvec::slice::BitSlice::rchunks_exact

*Function*

Iterates over non-overlapping subslices of a bit-slice, from the back
edge.

If `self.len()` is not an even multiple of `chunk_size`, then the first
few bits are not yielded by the iterator at all. They can be accessed
with the [`.remainder()`] method if the iterator is bound to a name.

## Original

[`slice::rchunks_exact`](https://doc.rust-lang.org/std/primitive.slice.html#method.rchunks_exact)

## Sibling Methods

- [`.rchunks()`] yields any leftover bits at the front as a shorter
  chunk during iteration.
- [`.rchunks_exact_mut()`] has the same division logic, but each yielded
  bit-slice is mutable.
- [`.chunks_exact()`] iterates from the front of the bit-slice to the
  back, with the unyielded remainder segment at the back edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let mut iter = bits.rchunks_exact(2);

assert_eq!(iter.next(), Some(bits![0, 1]));
assert_eq!(iter.next(), Some(bits![1, 0]));
assert!(iter.next().is_none());
assert_eq!(iter.remainder(), bits![0]);
```

[`.chunks_exact()`]: Self::chunks_exact
[`.rchunks()`]: Self::rchunks
[`.rchunks_exact_mut()`]: Self::rchunks_exact_mut
[`.remainder()`]: crate::slice::RChunksExact::remainder

```rust
fn rchunks_exact(self: &Self, chunk_size: usize) -> RChunksExact<T, O>
```



## bitvec::slice::BitSlice::rchunks_exact_mut

*Function*

Iterates over non-overlapping mutable subslices of a bit-slice, from the
back edge.

If `self.len()` is not an even multiple of `chunk_size`, then the first
few bits are not yielded by the iterator at all. They can be accessed
with the [`.into_remainder()`] method if the iterator is bound to a
name.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Sibling Methods

- [`.rchunks_mut()`] yields any leftover bits at the front as a shorter
  chunk during iteration.
- [`.rchunks_exact()`] has the same division logic, but each yielded
  bit-slice is immutable.
- [`.chunks_exact_mut()`] iterates from the front of the bit-slice
  backwards, with the unyielded remainder segment at the back edge.

## Panics

This panics if `chunk_size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut u8, Msb0; 0; 5];
let mut iter = bits.rchunks_exact_mut(2);

for (idx, chunk) in iter.by_ref().enumerate() {
  chunk.store(idx + 1);
}
iter.into_remainder().store(1u8);

assert_eq!(bits, bits![1, 1, 0, 0, 1]);
//           remainder ^
```

[`.chunks_exact_mut()`]: Self::chunks_exact_mut
[`.into_remainder()`]: crate::slice::RChunksExactMut::into_remainder
[`.rchunks_exact()`]: Self::rchunks_exact
[`.rchunks_mut()`]: Self::rchunks_mut
[`.remove_alias()`]: crate::slice::RChunksExactMut::remove_alias

```rust
fn rchunks_exact_mut(self: & mut Self, chunk_size: usize) -> RChunksExactMut<T, O>
```



## bitvec::slice::BitSlice::rchunks_mut

*Function*

Iterates over non-overlapping mutable subslices of a bit-slice, from the
back edge.

Unlike `.chunks_mut()`, this aligns its chunks to the back edge of
`self`. If `self.len()` is not an even multiple of `chunk_size`, then
the leftover partial chunk is `self[0 .. len % chunk_size]`.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded values for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::rchunks_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.rchunks_mut)

## Sibling Methods

- [`.rchunks()`] has the same division logic, but each yielded bit-slice
  is immutable.
- [`.rchunks_exact_mut()`] does not yield the final chunk if it is
  shorter than `chunk_size`.
- [`.chunks_mut()`] iterates from the front of the bit-slice to the
  back, with the final, possibly-shorter, segment at the back edge.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut u8, Msb0; 0; 5];
for (idx, chunk) in unsafe {
  bits.rchunks_mut(2).remove_alias()
}.enumerate() {
  chunk.store(idx + 1);
}
assert_eq!(bits, bits![1, 1, 0, 0, 1]);
//           remainder ^  ^^^^  ^^^^
```

[`.chunks_mut()`]: Self::chunks_mut
[`.rchunks()`]: Self::rchunks
[`.rchunks_exact_mut()`]: Self::rchunks_exact_mut
[`.remove_alias()`]: crate::slice::RChunksMut::remove_alias

```rust
fn rchunks_mut(self: & mut Self, chunk_size: usize) -> RChunksMut<T, O>
```



## bitvec::slice::BitSlice::replace

*Function*

Writes a new value into a bit, and returns its previous value.

## Panics

This panics if `index` is not less than `self.len()`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0];
assert!(!bits.replace(0, true));
assert!(bits[0]);
```

```rust
fn replace(self: & mut Self, index: usize, value: bool) -> bool
```



## bitvec::slice::BitSlice::rsplit

*Function*

Iterates over subslices separated by bits that match a predicate, from
the back edge. The matched bit is *not* contained in the yielded
bit-slices.

## Original

[`slice::rsplit`](https://doc.rust-lang.org/std/primitive.slice.html#method.rsplit)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.rsplit_mut()`] has the same splitting logic, but each yielded
  bit-slice is mutable.
- [`.split()`] iterates from the front of the bit-slice instead of the
  back.
- [`.rsplitn()`] times out after `n` yields.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 1, 0];
//                     ^
let mut iter = bits.rsplit(|pos, _bit| pos % 3 == 2);

assert_eq!(iter.next().unwrap(), bits![0]);
assert_eq!(iter.next().unwrap(), bits![0, 1]);
assert!(iter.next().is_none());
```

If the last bit is matched, then an empty bit-slice will be the first
item yielded by the iterator. Similarly, if the first bit in the
bit-slice matches, then an empty bit-slice will be the last item
yielded.

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 1];
//                     ^
let mut iter = bits.rsplit(|_pos, bit| *bit);

assert!(iter.next().unwrap().is_empty());
assert_eq!(iter.next().unwrap(), bits![0; 2]);
assert!(iter.next().is_none());
```

If two yielded bits are directly adjacent, then an empty bit-slice will
be yielded between them:

```rust
use bitvec::prelude::*;

let bits = bits![1, 0, 0, 1];
//                  ^  ^
let mut iter = bits.split(|_pos, bit| !*bit);

assert_eq!(iter.next().unwrap(), bits![1]);
assert!(iter.next().unwrap().is_empty());
assert_eq!(iter.next().unwrap(), bits![1]);
assert!(iter.next().is_none());
```

[`.rsplitn()`]: Self::rsplitn
[`.rsplit_mut()`]: Self::rsplit_mut
[`.split()`]: Self::split

```rust
fn rsplit<F>(self: &Self, pred: F) -> RSplit<T, O, F>
```



## bitvec::slice::BitSlice::rsplit_mut

*Function*

Iterates over mutable subslices separated by bits that match a
predicate, from the back. The matched bit is *not* contained in the
yielded bit-slices.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::rsplit_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.rsplit_mut)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.rsplit()`] has the same splitting logic, but each yielded bit-slice
  is immutable.
- [`.split_mut()`] iterates from the front of the bit-slice to the back.
- [`.rsplitn_mut()`] iterates from the front of the bit-slice to the
  back.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 0, 1, 0, 1, 0];
//                         ^     ^
for group in bits.rsplit_mut(|_pos, bit| *bit) {
  group.set(0, true);
}
assert_eq!(bits, bits![1, 0, 1, 1, 1, 1]);
```

[`.remove_alias()`]: crate::slice::RSplitMut::remove_alias
[`.rsplit()`]: Self::rsplit
[`.rsplitn_mut()`]: Self::rsplitn_mut
[`.split_mut()`]: Self::split_mut

```rust
fn rsplit_mut<F>(self: & mut Self, pred: F) -> RSplitMut<T, O, F>
```



## bitvec::slice::BitSlice::rsplitn

*Function*

Iterates over mutable subslices separated by bits that match a
predicate from the back edge, giving up after yielding `n` times. The
`n`th yield contains the rest of the bit-slice. As with `.split_mut()`,
the yielded bit-slices do not contain the matched bit.

## Original

[`slice::rsplitn`](https://doc.rust-lang.org/std/primitive.slice.html#method.rsplitn)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.rsplitn_mut()`] has the same splitting logic, but each yielded
  bit-slice is mutable.
- [`.splitn()`]: iterates from the front of the bit-slice instead of the
  back.
- [`.rsplit()`] has the same splitting logic, but never times out.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 1, 1, 0];
//                        ^
let mut iter = bits.rsplitn(2, |_pos, bit| *bit);

assert_eq!(iter.next().unwrap(), bits![0]);
assert_eq!(iter.next().unwrap(), bits![0, 0, 1]);
assert!(iter.next().is_none());
```

[`.rsplit()`]: Self::rsplit
[`.rsplitn_mut()`]: Self::rsplitn_mut
[`.splitn()`]: Self::splitn

```rust
fn rsplitn<F>(self: &Self, n: usize, pred: F) -> RSplitN<T, O, F>
```



## bitvec::slice::BitSlice::rsplitn_mut

*Function*

Iterates over mutable subslices separated by bits that match a
predicate from the back edge, giving up after yielding `n` times. The
`n`th yield contains the rest of the bit-slice. As with `.split_mut()`,
the yielded bit-slices do not contain the matched bit.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::rsplitn_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.rsplitn_mut)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.rsplitn()`] has the same splitting logic, but each yielded
  bit-slice is immutable.
- [`.splitn_mut()`] iterates from the front of the bit-slice instead of
  the back.
- [`.rsplit_mut()`] has the same splitting logic, but never times out.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 0, 1, 0, 0, 1, 0, 0, 0];
for group in bits.rsplitn_mut(2, |_idx, bit| *bit) {
  group.set(0, true);
}
assert_eq!(bits, bits![1, 0, 1, 0, 0, 1, 1, 0, 0]);
//                     ^ group 2         ^ group 1
```

[`.remove_alias()`]: crate::slice::RSplitNMut::remove_alias
[`.rsplitn()`]: Self::rsplitn
[`.rsplit_mut()`]: Self::rsplit_mut
[`.splitn_mut()`]: Self::splitn_mut

```rust
fn rsplitn_mut<F>(self: & mut Self, n: usize, pred: F) -> RSplitNMut<T, O, F>
```



## bitvec::slice::BitSlice::set

*Function*

Writes a new value into a single bit.

This is the replacement for `*slice[index] = value;`, as `bitvec` is not
able to express that under the current `IndexMut` API signature.

## Parameters

- `&mut self`
- `index`: The bit-index to set. It must be in `0 .. self.len()`.
- `value`: The new bit-value to write into the bit at `index`.

## Panics

This panics if `index` is out of bounds.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 1];
bits.set(0, true);
bits.set(1, false);

assert_eq!(bits, bits![1, 0]);
```

```rust
fn set(self: & mut Self, index: usize, value: bool)
```



## bitvec::slice::BitSlice::set_unchecked

*Function*

Writes a new value into a single bit, without bounds checking.

## Parameters

- `&mut self`
- `index`: The bit-index to set. It must be in `0 .. self.len()`.
- `value`: The new bit-value to write into the bit at `index`.

## Safety

You must ensure that `index` is in the range `0 .. self.len()`.

This performs bit-pointer offset arithmetic without doing any bounds
checks. If `index` is out of bounds, then this will issue an
out-of-bounds access and will trigger memory unsafety.

## Examples

```rust
use bitvec::prelude::*;

let mut data = 0u8;
let bits = &mut data.view_bits_mut::<Lsb0>()[.. 2];
assert_eq!(bits.len(), 2);
unsafe {
  bits.set_unchecked(3, true);
}
assert_eq!(data, 8);
```

```rust
fn set_unchecked(self: & mut Self, index: usize, value: bool)
```



## bitvec::slice::BitSlice::split

*Function*

Iterates over subslices separated by bits that match a predicate. The
matched bit is *not* contained in the yielded bit-slices.

## Original

[`slice::split`](https://doc.rust-lang.org/std/primitive.slice.html#method.split)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.split_mut()`] has the same splitting logic, but each yielded
  bit-slice is mutable.
- [`.split_inclusive()`] includes the matched bit in the yielded
  bit-slice.
- [`.rsplit()`] iterates from the back of the bit-slice instead of the
  front.
- [`.splitn()`] times out after `n` yields.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 1, 0];
//                     ^
let mut iter = bits.split(|pos, _bit| pos % 3 == 2);

assert_eq!(iter.next().unwrap(), bits![0, 1]);
assert_eq!(iter.next().unwrap(), bits![0]);
assert!(iter.next().is_none());
```

If the first bit is matched, then an empty bit-slice will be the first
item yielded by the iterator. Similarly, if the last bit in the
bit-slice matches, then an empty bit-slice will be the last item
yielded.

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 1];
//                     ^
let mut iter = bits.split(|_pos, bit| *bit);

assert_eq!(iter.next().unwrap(), bits![0; 2]);
assert!(iter.next().unwrap().is_empty());
assert!(iter.next().is_none());
```

If two matched bits are directly adjacent, then an empty bit-slice will
be yielded between them:

```rust
use bitvec::prelude::*;

let bits = bits![1, 0, 0, 1];
//                  ^  ^
let mut iter = bits.split(|_pos, bit| !*bit);

assert_eq!(iter.next().unwrap(), bits![1]);
assert!(iter.next().unwrap().is_empty());
assert_eq!(iter.next().unwrap(), bits![1]);
assert!(iter.next().is_none());
```

[`.rsplit()`]: Self::rsplit
[`.splitn()`]: Self::splitn
[`.split_inclusive()`]: Self::split_inclusive
[`.split_mut()`]: Self::split_mut

```rust
fn split<F>(self: &Self, pred: F) -> Split<T, O, F>
```



## bitvec::slice::BitSlice::split_at

*Function*

Splits a bit-slice in two parts at an index.

The returned bit-slices are `self[.. mid]` and `self[mid ..]`. `mid` is
included in the right bit-slice, not the left.

If `mid` is `0` then the left bit-slice is empty; if it is `self.len()`
then the right bit-slice is empty.

This method guarantees that even when either partition is empty, the
encoded bit-pointer values of the bit-slice references is `&self[0]` and
`&self[mid]`.

## Original

[`slice::split_at`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at)

## Panics

This panics if `mid` is greater than `self.len()`. It is allowed to be
equal to the length, in which case the right bit-slice is simply empty.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 0, 1, 1, 1];
let base = bits.as_bitptr();

let (a, b) = bits.split_at(0);
assert_eq!(unsafe { a.as_bitptr().offset_from(base) }, 0);
assert_eq!(unsafe { b.as_bitptr().offset_from(base) }, 0);

let (a, b) = bits.split_at(6);
assert_eq!(unsafe { b.as_bitptr().offset_from(base) }, 6);

let (a, b) = bits.split_at(3);
assert_eq!(a, bits![0; 3]);
assert_eq!(b, bits![1; 3]);
```

```rust
fn split_at(self: &Self, mid: usize) -> (&Self, &Self)
```



## bitvec::slice::BitSlice::split_at_mut

*Function*

Splits a mutable bit-slice in two parts at an index.

The returned bit-slices are `self[.. mid]` and `self[mid ..]`. `mid` is
included in the right bit-slice, not the left.

If `mid` is `0` then the left bit-slice is empty; if it is `self.len()`
then the right bit-slice is empty.

This method guarantees that even when either partition is empty, the
encoded bit-pointer values of the bit-slice references is `&self[0]` and
`&self[mid]`.

## Original

[`slice::split_at_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut)

## API Differences

The end bits of the left half and the start bits of the right half might
be stored in the same memory element. In order to avoid breaking
`bitvec`’s memory-safety guarantees, both bit-slices are marked as
`T::Alias`. This marking allows them to be used without interfering with
each other when they interact with memory.

## Panics

This panics if `mid` is greater than `self.len()`. It is allowed to be
equal to the length, in which case the right bit-slice is simply empty.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut u8, Msb0; 0; 6];
let base = bits.as_mut_bitptr();

let (a, b) = bits.split_at_mut(0);
assert_eq!(unsafe { a.as_mut_bitptr().offset_from(base) }, 0);
assert_eq!(unsafe { b.as_mut_bitptr().offset_from(base) }, 0);

let (a, b) = bits.split_at_mut(6);
assert_eq!(unsafe { b.as_mut_bitptr().offset_from(base) }, 6);

let (a, b) = bits.split_at_mut(3);
a.store(3);
b.store(5);

assert_eq!(bits, bits![0, 1, 1, 1, 0, 1]);
```

```rust
fn split_at_mut(self: & mut Self, mid: usize) -> (& mut BitSlice<<T as >::Alias, O>, & mut BitSlice<<T as >::Alias, O>)
```



## bitvec::slice::BitSlice::split_inclusive

*Function*

Iterates over subslices separated by bits that match a predicate. Unlike
`.split()`, this *does* include the matching bit as the last bit in the
yielded bit-slice.

## Original

[`slice::split_inclusive`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_inclusive)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.split_inclusive_mut()`] has the same splitting logic, but each
  yielded bit-slice is mutable.
- [`.split()`] does not include the matched bit in the yielded
  bit-slice.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 1, 0, 1];
//                     ^     ^
let mut iter = bits.split_inclusive(|_pos, bit| *bit);

assert_eq!(iter.next().unwrap(), bits![0, 0, 1]);
assert_eq!(iter.next().unwrap(), bits![0, 1]);
assert!(iter.next().is_none());
```

[`.split()`]: Self::split
[`.split_inclusive_mut()`]: Self::split_inclusive_mut

```rust
fn split_inclusive<F>(self: &Self, pred: F) -> SplitInclusive<T, O, F>
```



## bitvec::slice::BitSlice::split_inclusive_mut

*Function*

Iterates over mutable subslices separated by bits that match a
predicate. Unlike `.split_mut()`, this *does* include the matching bit
as the last bit in the bit-slice.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::split_inclusive_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_inclusive_mut)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.split_inclusive()`] has the same splitting logic, but each yielded
  bit-slice is immutable.
- [`.split_mut()`] does not include the matched bit in the yielded
  bit-slice.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 0, 0, 0, 0];
//                         ^
for group in bits.split_inclusive_mut(|pos, _bit| pos % 3 == 2) {
  group.set(0, true);
}
assert_eq!(bits, bits![1, 0, 0, 1, 0]);
```

[`.remove_alias()`]: crate::slice::SplitInclusiveMut::remove_alias
[`.split_inclusive()`]: Self::split_inclusive
[`.split_mut()`]: Self::split_mut

```rust
fn split_inclusive_mut<F>(self: & mut Self, pred: F) -> SplitInclusiveMut<T, O, F>
```



## bitvec::slice::BitSlice::split_mut

*Function*

Iterates over mutable subslices separated by bits that match a
predicate. The matched bit is *not* contained in the yielded bit-slices.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::split_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_mut)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.split()`] has the same splitting logic, but each yielded bit-slice
  is immutable.
- [`.split_inclusive_mut()`] includes the matched bit in the yielded
  bit-slice.
- [`.rsplit_mut()`] iterates from the back of the bit-slice instead of
  the front.
- [`.splitn_mut()`] times out after `n` yields.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 0, 1, 0, 1, 0];
//                         ^     ^
for group in bits.split_mut(|_pos, bit| *bit) {
  group.set(0, true);
}
assert_eq!(bits, bits![1, 0, 1, 1, 1, 1]);
```

[`.remove_alias()`]: crate::slice::SplitMut::remove_alias
[`.rsplit_mut()`]: Self::rsplit_mut
[`.split()`]: Self::split
[`.split_inclusive_mut()`]: Self::split_inclusive_mut
[`.splitn_mut()`]: Self::splitn_mut

```rust
fn split_mut<F>(self: & mut Self, pred: F) -> SplitMut<T, O, F>
```



## bitvec::slice::BitSlice::splitn

*Function*

Iterates over subslices separated by bits that match a predicate, giving
up after yielding `n` times. The `n`th yield contains the rest of the
bit-slice. As with `.split()`, the yielded bit-slices do not contain the
matched bit.

## Original

[`slice::splitn`](https://doc.rust-lang.org/std/primitive.slice.html#method.splitn)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.splitn_mut()`] has the same splitting logic, but each yielded
  bit-slice is mutable.
- [`.rsplitn()`] iterates from the back of the bit-slice instead of the
  front.
- [`.split()`] has the same splitting logic, but never times out.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 0, 1, 0, 1, 0];
let mut iter = bits.splitn(2, |_pos, bit| *bit);

assert_eq!(iter.next().unwrap(), bits![0, 0]);
assert_eq!(iter.next().unwrap(), bits![0, 1, 0]);
assert!(iter.next().is_none());
```

[`.rsplitn()`]: Self::rsplitn
[`.split()`]: Self::split
[`.splitn_mut()`]: Self::splitn_mut

```rust
fn splitn<F>(self: &Self, n: usize, pred: F) -> SplitN<T, O, F>
```



## bitvec::slice::BitSlice::splitn_mut

*Function*

Iterates over mutable subslices separated by bits that match a
predicate, giving up after yielding `n` times. The `n`th yield contains
the rest of the bit-slice. As with `.split_mut()`, the yielded
bit-slices do not contain the matched bit.

Iterators do not require that each yielded item is destroyed before the
next is produced. This means that each bit-slice yielded must be marked
as aliased. If you are using this in a loop that does not collect
multiple yielded subslices for the same scope, then you can remove the
alias marking by calling the (`unsafe`) method [`.remove_alias()`] on
the iterator.

## Original

[`slice::splitn_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.splitn_mut)

## API Differences

The predicate function receives the index being tested as well as the
bit value at that index. This allows the predicate to have more than one
bit of information about the bit-slice being traversed.

## Sibling Methods

- [`.splitn()`] has the same splitting logic, but each yielded bit-slice
  is immutable.
- [`.rsplitn_mut()`] iterates from the back of the bit-slice instead of
  the front.
- [`.split_mut()`] has the same splitting logic, but never times out.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 0, 1, 0, 1, 0];
for group in bits.splitn_mut(2, |_pos, bit| *bit) {
  group.set(0, true);
}
assert_eq!(bits, bits![1, 0, 1, 1, 1, 0]);
```

[`.remove_alias()`]: crate::slice::SplitNMut::remove_alias
[`.rsplitn_mut()`]: Self::rsplitn_mut
[`.split_mut()`]: Self::split_mut
[`.splitn()`]: Self::splitn

```rust
fn splitn_mut<F>(self: & mut Self, n: usize, pred: F) -> SplitNMut<T, O, F>
```



## bitvec::slice::BitSlice::starts_with

*Function*

Tests if the bit-slice begins with the given sequence.

The search key does not need to share type parameters with the bit-slice
being tested, as the comparison is bit-wise. However, sharing type
parameters will accelerate the comparison.

## Original

[`slice::starts_with`](https://doc.rust-lang.org/std/primitive.slice.html#method.starts_with)

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 1, 0];
assert!( bits.starts_with(bits![0, 1]));
assert!(!bits.starts_with(bits![1, 0]));
```

This always returns `true` if the needle is empty:

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0];
let empty = bits![];
assert!(bits.starts_with(empty));
assert!(empty.starts_with(empty));
```

```rust
fn starts_with<T2, O2>(self: &Self, needle: &BitSlice<T2, O2>) -> bool
```



## bitvec::slice::BitSlice::swap

*Function*

Exchanges the bit values at two indices.

## Original

[`slice::swap`](https://doc.rust-lang.org/std/primitive.slice.html#method.swap)

## Panics

This panics if either `a` or `b` are out of bounds.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0, 1];
bits.swap(0, 1);
assert_eq!(bits, bits![1, 0]);
```

```rust
fn swap(self: & mut Self, a: usize, b: usize)
```



## bitvec::slice::BitSlice::try_from_slice

*Function*

Attempts to construct a shared `&BitSlice` reference over a slice of
elements.

The [`BitView`], implemented on all `[T]` slices, provides a
[`.try_view_bits::<O>()`] method which delegates to this function and
may be more convenient for you to write.

This is *very hard*, if not impossible, to cause to fail. Rust will not
create excessive arrays on 64-bit architectures.

## Parameters

- `slice`: A shared reference to a slice of memory elements.

## Returns

A shared `&BitSlice` over `slice`. If `slice` is longer than can be
encoded into a `&BitSlice` (see [`MAX_ELTS`]), this will fail and return
the original `slice` as an error.

## Examples

```rust
use bitvec::prelude::*;

let data = [0u8, 1];
let bits = BitSlice::<_, Msb0>::try_from_slice(&data).unwrap();
assert!(bits[15]);

let bits = data.try_view_bits::<Msb0>().unwrap();
```

[`BitView`]: crate::view::BitView
[`MAX_ELTS`]: Self::MAX_ELTS
[`.try_view_bits::<O>()`]: crate::view::BitView::try_view_bits

```rust
fn try_from_slice(slice: &[T]) -> Result<&Self, BitSpanError<T>>
```



## bitvec::slice::BitSlice::try_from_slice_mut

*Function*

Attempts to construct an exclusive `&mut BitSlice` reference over a
slice of elements.

The [`BitView`] trait, implemented on all `[T]` slices, provides a
[`.try_view_bits_mut::<O>()`] method which delegates to this function
and may be more convenient for you to write.

## Parameters

- `slice`: An exclusive reference to a slice of memory elements.

## Returns

An exclusive `&mut BitSlice` over `slice`. If `slice` is longer than can
be encoded into a `&mut BitSlice` (see [`MAX_ELTS`]), this will fail and
return the original `slice` as an error.

## Examples

```rust
use bitvec::prelude::*;

let mut data = [0u8; 2];
let bits = BitSlice::<_, Msb0>::try_from_slice_mut(&mut data).unwrap();
bits.set(7, true);
bits.set(15, true);
assert_eq!(data, [1; 2]);

let bits = data.try_view_bits_mut::<Msb0>().unwrap();
```

[`BitView`]: crate::view::BitView
[`MAX_ELTS`]: Self::MAX_ELTS
[`.try_view_bits_mut::<O>()`]: crate::view::BitView::try_view_bits_mut

```rust
fn try_from_slice_mut(slice: & mut [T]) -> Result<& mut Self, BitSpanError<T>>
```



## bitvec::slice::BitSlice::windows

*Function*

Iterates over consecutive windowing subslices in a bit-slice.

Windows are overlapping views of the bit-slice. Each window advances one
bit from the previous, so in a bit-slice `[A, B, C, D, E]`, calling
`.windows(3)` will yield `[A, B, C]`, `[B, C, D]`, and `[C, D, E]`.

## Original

[`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows)

## Panics

This panics if `size` is `0`.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let mut iter = bits.windows(3);

assert_eq!(iter.next(), Some(bits![0, 1, 0]));
assert_eq!(iter.next(), Some(bits![1, 0, 0]));
assert_eq!(iter.next(), Some(bits![0, 0, 1]));
assert!(iter.next().is_none());
```

```rust
fn windows(self: &Self, size: usize) -> Windows<T, O>
```




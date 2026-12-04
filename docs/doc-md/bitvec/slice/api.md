**bitvec > slice > api**

# Module: slice::api

## Contents

**Functions**

- [`from_mut`](#from_mut)
- [`from_raw_parts`](#from_raw_parts) - # Raw Bit-Slice Construction
- [`from_raw_parts_mut`](#from_raw_parts_mut) - # Raw Bit-Slice Construction
- [`from_ref`](#from_ref)

**Traits**

- [`BitSliceIndex`](#bitsliceindex) - # Bit-Slice Indexing

---

## bitvec::slice::api::BitSliceIndex

*Trait*

# Bit-Slice Indexing

This trait, like its mirror in `core`, unifies various types that can be used to
index within a bit-slice. Individual `usize` indices can refer to exactly one
bit within a bit-slice, and `R: RangeBounds<usize>` ranges can refer to
subslices of any length within a bit-slice.

The three operations (get, get unchecked, and index) reflect the three theories
of lookup within a collection: fallible, pre-checked, and crashing on failure.

You will likely not use this trait directly; its methods all have corresponding
methods on [`BitSlice`] that delegate to particular implementations of it.

## Original

[`slice::SliceIndex`](core::slice::SliceIndex)

## API Differences

The [`SliceIndex::Output`] type is not usable here, because `bitvec` cannot
manifest a `&mut bool` reference. Work to unify referential values in the trait
system is ongoing, and in the future this functionality *may* be approximated.

Instead, this uses two output types, [`Immut`] and [`Mut`], that are the
referential structures produced by indexing immutably or mutably, respectively.
This allows the range implementations to produce `&/mut BitSlice` as expected,
while `usize` produces the proxy structure.

[`Immut`]: Self::Immut
[`Mut`]: Self::Mut
[`SliceIndex::Output`]: core::slice::SliceIndex::Output

**Methods:**

- `Immut`: The output type of immutable access.
- `Mut`: The output type of mutable access.
- `get`: Immutably indexes into a bit-slice, returning `None` if `self` is out of
- `get_mut`: Mutably indexes into a bit-slice, returning `None` if `self` is out of
- `get_unchecked`: Immutably indexes into a bit-slice without doing any bounds checking.
- `get_unchecked_mut`: Mutably indexes into a bit-slice without doing any bounds checking.
- `index`: Immutably indexes into a bit-slice, panicking if `self` is out of
- `index_mut`: Mutably indexes into a bit-slice, panicking if `self` is out of bounds.



## bitvec::slice::api::from_mut

*Function*

```rust
fn from_mut<T, O>(elem: & mut T) -> & mut super::BitSlice<T, O>
```



## bitvec::slice::api::from_raw_parts

*Function*

# Raw Bit-Slice Construction

This produces an `&BitSlice<T, O>` reference handle from a `BitPtr<Const, T, O>`
bit-pointer and a length.

## Parameters

1. `data`: a bit-pointer to the starting bit of the produced bit-slice. This
   should generally have been produced by `BitSlice::as_ptr`, but you are able
   to construct these pointers directly if you wish.
1. `len`: the number of bits, beginning at `data`, that the produced bit-slice
   includes. This value cannot depart an allocation area, or exceed `BitSlice`’s
   encoding limitations.

## Returns

This returns a `Result`, because it can detect and gracefully fail if `len`
is too large, or if `data` is ill-formed. This fails if it has an error while
encoding the `&BitSlice`, and succeeds if it is able to produce a correctly
encoded value.

Note that this is not able to detect semantic violations of the memory model.
You are responsible for upholding memory safety.

## Original

[`slice::from_raw_parts`](core::slice::from_raw_parts)

## API Differences

This takes a [`BitPtr<Const, T, O>`] instead of a hypothetical `*const Bit`,
because `bitvec` is not able to express raw Rust pointers to individual bits.

Additionally, it returns a `Result` rather than a direct bit-slice, because the
given `len` argument may be invalid to encode into a `&BitSlice` reference.

## Safety

This has the same memory safety requirements as the standard-library function:

- `data` must be valid for reads and writes of at least `len` bits,
- The bits that the produced bit-slice refers to must be wholly unreachable by
  any other part of the program for the duration of the lifetime `'a`,

and additionally imposes some of its own:

- `len` cannot exceed [`BitSlice::MAX_BITS`].

## Examples

```rust
use bitvec::{
  prelude::*,
  index::BitIdx,
  ptr::Const,
  slice as bv_slice,
};

let elem = 6u16;
let addr = (&elem).into();
let head = BitIdx::new(1).unwrap();

let data: BitPtr<Const, u16> = BitPtr::new(addr, head).unwrap();
let bits = unsafe { bv_slice::from_raw_parts(data, 3) };
assert_eq!(bits.unwrap(), bits![1, 1, 0]);
```

[`BitSlice::MAX_BITS`]: crate::slice::BitSlice::MAX_BITS

```rust
fn from_raw_parts<'a, T, O>(data: crate::BitPtr<wyz::Const, T, O>, len: usize) -> Result<&'a super::BitSlice<T, O>, crate::BitSpanError<T>>
```



## bitvec::slice::api::from_raw_parts_mut

*Function*

# Raw Bit-Slice Construction

This produces an `&mut BitSlice<T, O>` reference handle from a
`BitPtr<Mut, T, O>` bit-pointer and a length.

## Parameters

1. `data`: a bit-pointer to the starting bit of the produced bit-slice. This
   should generally have been produced by `BitSlice::as_mut_ptr`, but you are
   able to construct these pointers directly if you wish.
1. `len`: the number of bits, beginning at `data`, that the produced bit-slice
   includes. This value cannot depart an allocation area, or exceed `BitSlice`’s
   encoding limitations.

## Returns

This returns a `Result`, because it can detect and gracefully fail if `len`
is too large, or if `data` is ill-formed. This fails if it has an error while
encoding the `&mut BitSlice`, and succeeds if it is able to produce a correctly
encoded value.

Note that this is not able to detect semantic violations of the memory model.
You are responsible for upholding memory safety.

## Original

[`slice::from_raw_parts_mut`](core::slice::from_raw_parts_mut)

## API Differences

This takes a [`BitPtr<Mut, T, O>`] instead of a hypothetical `*mut Bit`, because
`bitvec` is not able to express raw Rust pointers to individual bits.

Additionally, it returns a `Result` rather than a direct bit-slice, because the
given `len` argument may be invalid to encode into a `&mut BitSlice` reference.

## Safety

This has the same memory safety requirements as the standard-library function:

- `data` must be valid for reads and writes of at least `len` bits,
- The bits that the produced bit-slice refers to must be wholly unreachable by
  any other part of the program for the duration of the lifetime `'a`,

and additionally imposes some of its own:

- `len` cannot exceed [`BitSlice::MAX_BITS`].

## Examples

```rust
use bitvec::{
  prelude::*,
  index::BitIdx,
  ptr::Mut,
  slice as bv_slice,
};

let mut elem = 0u16;
let addr = (&mut elem).into();
let head = BitIdx::new(1).unwrap();

let data: BitPtr<Mut, u16> = BitPtr::new(addr, head).unwrap();
let bits = unsafe { bv_slice::from_raw_parts_mut(data, 3) };
bits.unwrap()[1 ..].fill(true);

assert_eq!(elem, 12);
```

[`BitSlice::MAX_BITS`]: crate::slice::BitSlice::MAX_BITS

```rust
fn from_raw_parts_mut<'a, T, O>(data: crate::BitPtr<wyz::Mut, T, O>, len: usize) -> Result<&'a  mut super::BitSlice<T, O>, crate::BitSpanError<T>>
```



## bitvec::slice::api::from_ref

*Function*

```rust
fn from_ref<T, O>(elem: &T) -> &super::BitSlice<T, O>
```




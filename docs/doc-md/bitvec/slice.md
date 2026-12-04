**bitvec > slice**

# Module: slice

## Contents

**Structs**

- [`BitSlice`](#bitslice) - # Bit-Addressable Memory

**Functions**

- [`from_raw_parts_unchecked`](#from_raw_parts_unchecked) - # Raw Bit-Slice Construction
- [`from_raw_parts_unchecked_mut`](#from_raw_parts_unchecked_mut) - # Raw Bit-Slice Construction

---

## bitvec::slice::BitSlice

*Struct*

# Bit-Addressable Memory

A slice of individual bits, anywhere in memory.

`BitSlice<T, O>` is an unsized region type; you interact with it through
`&BitSlice<T, O>` and `&mut BitSlice<T, O>` references, which work exactly like
all other Rust references. As with the standard slice’s relationship to arrays
and vectors, this is `bitvec`’s primary working type, but you will probably
hold it through one of the provided [`BitArray`], [`BitBox`], or [`BitVec`]
containers.

`BitSlice` is conceptually a `[bool]` slice, and provides a nearly complete
mirror of `[bool]`’s API.

Every bit-vector crate can give you an opaque type that hides shift/mask
calculations from you. `BitSlice` does far more than this: it offers you the
full Rust guarantees about reference behavior, including lifetime tracking,
mutability and aliasing awareness, and explicit memory control, *as well as* the
full set of tools and APIs available to the standard `[bool]` slice type.
`BitSlice` can arbitrarily split and subslice, just like `[bool]`. You can write
a linear consuming function and keep the patterns you already know.

For example, to trim all the bits off either edge that match a condition, you
could write

```rust
use bitvec::prelude::*;

fn trim<T: BitStore, O: BitOrder>(
  bits: &BitSlice<T, O>,
  to_trim: bool,
) -> &BitSlice<T, O> {
  let stop = |b: bool| b != to_trim;
  let front = bits.iter()
    .by_vals()
    .position(stop)
    .unwrap_or(0);
  let back = bits.iter()
    .by_vals()
    .rposition(stop)
    .map_or(0, |p| p + 1);
  &bits[front .. back]
}
# assert_eq!(trim(bits![0, 0, 1, 1, 0, 1, 0], false), bits![1, 1, 0, 1]);
```

to get behavior something like
`trim(&BitSlice[0, 0, 1, 1, 0, 1, 0], false) == &BitSlice[1, 1, 0, 1]`.

## Documentation

All APIs that mirror something in the standard library will have an `Original`
section linking to the corresponding item. All APIs that have a different
signature or behavior than the original will have an `API Differences` section
explaining what has changed, and how to adapt your existing code to the change.

These sections look like this:

## Original

[`[bool]`](https://doc.rust-lang.org/stable/std/primitive.slice.html)

## API Differences

The slice type `[bool]` has no type parameters. `BitSlice<T, O>` has two: one
for the integer type used as backing storage, and one for the order of bits
within that integer type.

`&BitSlice<T, O>` is capable of producing `&bool` references to read bits out
of its memory, but is not capable of producing `&mut bool` references to write
bits *into* its memory. Any `[bool]` API that would produce a `&mut bool` will
instead produce a [`BitRef<Mut, T, O>`] proxy reference.

## Behavior

`BitSlice` is a wrapper over `[T]`. It describes a region of memory, and must be
handled indirectly. This is most commonly done through the reference types
`&BitSlice` and `&mut BitSlice`, which borrow memory owned by some other value
in the program. These buffers can be directly owned by the sibling types
[`BitBox`], which behaves like [`Box<[T]>`](alloc::boxed::Box), and [`BitVec`],
which behaves like [`Vec<T>`]. It cannot be used as the type parameter to a
pointer type such as `Box`, `Rc`, `Arc`, or any other indirection.

The `BitSlice` region provides access to each individual bit in the region, as
if each bit had a memory address that you could use to dereference it. It packs
each logical bit into exactly one bit of storage memory, just like
[`std::bitset`] and [`std::vector<bool>`] in C++.

## Type Parameters

`BitSlice` has two type parameters which propagate through nearly every public
API in the crate. These are very important to its operation, and your choice
of type arguments informs nearly every part of this library’s behavior.

### `T: BitStore`

[`BitStore`] is the simpler of the two parameters. It refers to the integer type
used to hold bits. It must be one of the Rust unsigned integer fundamentals:
`u8`, `u16`, `u32`, `usize`, and on 64-bit systems only, `u64`. In addition, it
can also be an alias-safe wrapper over them (see the [`access`] module) in
order to permit bit-slices to share underlying memory without interfering with
each other.

`BitSlice` references can only be constructed over the integers, not over their
aliasing wrappers. `BitSlice` will only use aliasing types in its `T` slots when
you invoke APIs that produce them, such as [`.split_at_mut()`].

The default type argument is `usize`.

The argument you choose is used as the basis of a `[T]` slice, over which the
`BitSlice` view is produced. `BitSlice<T, _>` is subject to all of the rules
about alignment that `[T]` is. If you are working with in-memory representation
formats, chances are that you already have a `T` type with which you’ve been
working, and should use it here.

If you are only using this crate to discard the seven wasted bits per `bool`
in a collection of `bool`s, and are not too concerned about the in-memory
representation, then you should use the default type argument of `usize`. This
is because most processors work best when moving an entire `usize` between
memory and the processor itself, and using a smaller type may cause it to slow
down. Additionally, processor instructions are typically optimized for the whole
register, and the processor might need to do additional clearing work for
narrower types.

### `O: BitOrder`

[`BitOrder`] is the more complex parameter. It has a default argument which,
like `usize`, is a good baseline choice when you do not explicitly need to
control the representation of bits in memory.

This parameter determines how `bitvec` indexes the bits within a single `T`
memory element. Computers all agree that in a slice of `T` elements, the element
with the lower index has a lower memory address than the element with the higher
index. But the individual bits within an element do not have addresses, and so
there is no uniform standard of which bit is the zeroth, which is the first,
which is the penultimate, and which is the last.

To make matters even more confusing, there are two predominant ideas of
in-element ordering that often *correlate* with the in-element *byte* ordering
of integer types, but are in fact wholly unrelated! `bitvec` provides these two
main orderings as types for you, and if you need a different one, it also
provides the tools you need to write your own.

#### Least Significant Bit Comes First

This ordering, named the [`Lsb0`] type, indexes bits within an element by
placing the `0` index at the least significant bit (numeric value `1`) and the
final index at the most significant bit (numeric value [`T::MIN`][minval] for
signed integers on most machines).

For example, this is the ordering used by most C compilers to lay out bit-field
struct members on little-endian **byte**-ordered machines.

#### Most Significant Bit Comes First

This ordering, named the [`Msb0`] type, indexes bits within an element by
placing the `0` index at the most significant bit (numeric value
[`T::MIN`][minval] for most signed integers) and the final index at the least
significant bit (numeric value `1`).

For example, this is the ordering used by the [TCP wire format][tcp], and by
most C compilers to lay out bit-field struct members on big-endian
**byte**-ordered machines.

#### Default Ordering

The default ordering is [`Lsb0`], as it typically produces shorter object code
than [`Msb0`] does. If you are implementing a collection, then `Lsb0` will
likely give you better performance; if you are implementing a buffer protocol,
then your choice of ordering is dictated by the protocol definition.

## Safety

`BitSlice` is designed to never introduce new memory unsafety that you did not
provide yourself, either before or during the use of this crate. However, safety
bugs have been identified before, and you are welcome to submit any discovered
flaws as a defect report.

The `&BitSlice` reference type uses a private encoding scheme to hold all of the
information needed in its stack value. This encoding is **not** part of the
public API of the library, and is not binary-compatible with `&[T]`.
Furthermore, in order to satisfy Rust’s requirements about alias conditions,
`BitSlice` performs type transformations on the `T` parameter to ensure that it
never creates the potential for undefined behavior or data races.

You must never attempt to type-cast a reference to `BitSlice` in any way. You
must not use [`mem::transmute`] with `BitSlice` anywhere in its type arguments.
You must not use `as`-casting to convert between `*BitSlice` and any other type.
You must not attempt to modify the binary representation of a `&BitSlice`
reference value. These actions will all lead to runtime memory unsafety, are
(hopefully) likely to induce a program crash, and may possibly cause undefined
behavior at compile-time.

Everything in the `BitSlice` public API, even the `unsafe` parts, are guaranteed
to have no more unsafety than their equivalent items in the standard library.
All `unsafe` APIs will have documentation explicitly detailing what the API
requires you to uphold in order for it to function safely and correctly. All
safe APIs will do so themselves.

## Performance

Like the standard library’s `[T]` slice, `BitSlice` is designed to be very easy
to use safely, while supporting `unsafe` usage when necessary. Rust has a
powerful optimizing engine, and `BitSlice` will frequently be compiled to have
zero runtime cost. Where it is slower, it will not be significantly slower than
a manual replacement.

As the machine instructions operate on registers rather than bits, your choice
of [`T: BitStore`] type parameter can influence your bits-slice’s performance.
Using larger register types means that bit-slices can gallop over
completely-used interior elements faster, while narrower register types permit
more graceful handling of subslicing and aliased splits.

## Construction

`BitSlice` views of memory can be constructed over borrowed data in a number of
ways. As this is a reference-only type, it can only ever be built by borrowing
an existing memory buffer and taking temporary control of your program’s view of
the region.

### Macro Constructor

`BitSlice` buffers can be constructed at compile-time through the [`bits!`]
macro. This macro accepts a superset of the [`vec!`] arguments, and creates an
appropriate buffer in the local scope. The macro expands to a borrowed
[`BitArray`] temporary, which will live for the duration of the bound name.

```rust
use bitvec::prelude::*;

let immut = bits![u8, Lsb0; 0, 1, 0, 0, 1, 0, 0, 1];
let mutable: &mut BitSlice<_, _> = bits![mut u8, Msb0; 0; 8];

assert_ne!(immut, mutable);
mutable.clone_from_bitslice(immut);
assert_eq!(immut, mutable);
```

### Borrowing Constructors

You may borrow existing elements or slices with the following functions:

- [`from_element`] and [`from_element_mut`],
- [`from_slice`] and [`from_slice_mut`],
- [`try_from_slice`] and [`try_from_slice_mut`]

These take references to existing memory and construct `BitSlice` references
from them. These are the most basic ways to borrow memory and view it as bits;
however, you should prefer the [`BitView`] trait methods instead.

```rust
use bitvec::prelude::*;

let data = [0u16; 3];
let local_borrow = BitSlice::<_, Lsb0>::from_slice(&data);

let mut data = [0u8; 5];
let local_mut = BitSlice::<_, Lsb0>::from_slice_mut(&mut data);
```

### Trait Method Constructors

The [`BitView`] trait implements [`.view_bits::<O>()`] and
[`.view_bits_mut::<O>()`] methods on elements, arrays, and slices. This trait,
imported in the crate prelude, is *probably* the easiest way for you to borrow
memory as bits.

```rust
use bitvec::prelude::*;

let data = [0u32; 5];
let trait_view = data.view_bits::<Lsb0>();

let mut data = 0usize;
let trait_mut = data.view_bits_mut::<Msb0>();
```

### Owned Bit Slices

If you wish to take ownership of a memory region and enforce that it is always
viewed as a `BitSlice` by default, you can use one of the [`BitArray`],
[`BitBox`], or [`BitVec`] types, rather than pairing ordinary buffer types with
the borrowing constructors.

```rust
use bitvec::prelude::*;

let slice = bits![0; 27];
let array = bitarr![u8, LocalBits; 0; 10];
# #[cfg(feature = "alloc")] fn allocates() {
let boxed = bitbox![0; 10];
let vec = bitvec![0; 20];
# } #[cfg(feature = "alloc")] allocates();

// arrays always round up
assert_eq!(array.as_bitslice(), slice[.. 16]);
# #[cfg(feature = "alloc")] fn allocates2() {
# let slice = bits![0; 27];
# let boxed = bitbox![0; 10];
# let vec = bitvec![0; 20];
assert_eq!(boxed.as_bitslice(), slice[.. 10]);
assert_eq!(vec.as_bitslice(), slice[.. 20]);
# } #[cfg(feature = "alloc")] allocates2();
```

## Usage

`BitSlice` implements the full standard-library `[bool]` API. The documentation
for these API surfaces is intentionally sparse, and forwards to the standard
library rather than try to replicate it.

`BitSlice` also has a great deal of novel API surfaces. These are broken into
separate `impl` blocks below. A short summary:

- Since there is no `BitSlice` literal, the constructor functions `::empty()`,
  `::from_element()`, `::from_slice()`, and `::try_from_slice()`, and their
  `_mut` counterparts, create bit-slices as needed.
- Since `bits[idx] = value` does not exist, you can use `.set()` or `.replace()`
  (as well as their `_unchecked` and `_aliased` counterparts) to write into a
  bit-slice.
- Raw memory can be inspected with `.domain()` and `.domain_mut()`, and a
  bit-slice can be split on aliasing lines with `.bit_domain()` and
  `.bit_domain_mut()`.
- The population can be queried for which indices have `0` or `1` bits by
  iterating across all such indices, counting them, or counting leading or
  trailing blocks. Additionally, `.any()`, `.all()`, `.not_any()`, `.not_all()`,
  and `.some()` test whether bit-slices satisfy aggregate Boolean qualities.
- Buffer contents can be relocated internally by shifting or rotating to the
  left or right.

## Trait Implementations

`BitSlice` adds trait implementations that `[bool]` and `[T]` do not necessarily
have, including numeric formatting and Boolean arithmetic operators.
Additionally, the [`BitField`] trait allows bit-slices to act as a buffer for
wide-value storage.

[minval]: https://doc.rust-lang.org/stable/std/primitive.usize.html#associatedconstant.MIN
[tcp]: https://en.wikipedia.org/wiki/Transmission_Control_Protocol#TCP_segment_structure

[`BitArray`]: crate::array::BitArray
[`BitBox`]: crate::boxed::BitBox
[`BitField`]: crate::field::BitField
[`BitRef<Mut, T, O>`]: crate::ptr::BitRef
[`BitOrder`]: crate::order::BitOrder
[`BitStore`]: crate::store::BitStore
[`BitVec`]: crate::vec::BitVec
[`BitView`]: crate::view::BitView
[`Cell<T>`]: core::cell::Cell
[`Lsb0`]: crate::order::Lsb0
[`Msb0`]: crate::order::Msb0
[`T: BitStore`]: crate::store::BitStore
[`Vec<T>`]: alloc::vec::Vec

[`access`]: crate::access
[`bits!`]: macro@crate::bits
[`bitvec::prelude::LocalBits`]: crate::order::LocalBits
[`from_element`]: Self::from_element
[`from_element_mut`]: Self::from_element_mut
[`from_slice`]: Self::from_slice
[`from_slice_mut`]: Self::from_slice_mut
[`mem::transmute`]: core::mem::transmute
[`std::bitset`]: https://en.cppreference.com/w/cpp/utility/bitset
[`std::vector<bool>`]: https://en.cppreference.com/w/cpp/container/vector_bool
[`try_from_slice`]: Self::try_from_slice
[`try_from_slice_mut`]: Self::try_from_slice_mut
[`vec!`]: macro@alloc::vec

[`.split_at_mut()`]: Self::split_at_mut
[`.view_bits::<O>()`]: crate::view::BitView::view_bits
[`.view_bits_mut::<O>()`]: crate::view::BitView::view_bits_mut

**Generic Parameters:**
- T
- O

**Methods:**

- `fn as_bitptr(self: &Self) -> BitPtr<Const, T, O>` - Gets a raw pointer to the zeroth bit of the bit-slice.
- `fn as_mut_bitptr(self: & mut Self) -> BitPtr<Mut, T, O>` - Gets a raw, write-capable pointer to the zeroth bit of the bit-slice.
- `fn as_bitptr_range(self: &Self) -> BitPtrRange<Const, T, O>` - Views the bit-slice as a half-open range of bit-pointers, to its first
- `fn as_mut_bitptr_range(self: & mut Self) -> BitPtrRange<Mut, T, O>` - Views the bit-slice as a half-open range of write-capable bit-pointers,
- `fn clone_from_bitslice<T2, O2>(self: & mut Self, src: &BitSlice<T2, O2>)` - Copies the bits from `src` into `self`.
- `fn copy_from_bitslice(self: & mut Self, src: &Self)` - Copies all bits from `src` into `self`, using batched acceleration when
- `fn swap_with_bitslice<T2, O2>(self: & mut Self, other: & mut BitSlice<T2, O2>)` - Swaps the contents of two bit-slices.
- `fn set(self: & mut Self, index: usize, value: bool)` - Writes a new value into a single bit.
- `fn set_unchecked(self: & mut Self, index: usize, value: bool)` - Writes a new value into a single bit, without bounds checking.
- `fn replace(self: & mut Self, index: usize, value: bool) -> bool` - Writes a new value into a bit, and returns its previous value.
- `fn replace_unchecked(self: & mut Self, index: usize, value: bool) -> bool` - Writes a new value into a bit, returning the previous value, without
- `fn swap_unchecked(self: & mut Self, a: usize, b: usize)` - Swaps two bits in a bit-slice, without bounds checking.
- `fn split_at_unchecked(self: &Self, mid: usize) -> (&Self, &Self)` - Splits a bit-slice at an index, without bounds checking.
- `fn split_at_unchecked_mut(self: & mut Self, mid: usize) -> (& mut BitSlice<<T as >::Alias, O>, & mut BitSlice<<T as >::Alias, O>)` - Splits a mutable bit-slice at an index, without bounds checking.
- `fn copy_within_unchecked<R>(self: & mut Self, src: R, dest: usize)` - Copies bits from one region of the bit-slice to another region of
- `fn count_ones(self: &Self) -> usize` - Counts the number of bits set to `1` in the bit-slice contents.
- `fn count_zeros(self: &Self) -> usize` - Counts the number of bits cleared to `0` in the bit-slice contents.
- `fn iter_ones(self: &Self) -> IterOnes<T, O>` - Enumerates the index of each bit in a bit-slice set to `1`.
- `fn iter_zeros(self: &Self) -> IterZeros<T, O>` - Enumerates the index of each bit in a bit-slice cleared to `0`.
- `fn first_one(self: &Self) -> Option<usize>` - Finds the index of the first bit in the bit-slice set to `1`.
- `fn first_zero(self: &Self) -> Option<usize>` - Finds the index of the first bit in the bit-slice cleared to `0`.
- `fn last_one(self: &Self) -> Option<usize>` - Finds the index of the last bit in the bit-slice set to `1`.
- `fn last_zero(self: &Self) -> Option<usize>` - Finds the index of the last bit in the bit-slice cleared to `0`.
- `fn leading_ones(self: &Self) -> usize` - Counts the number of bits from the start of the bit-slice to the first
- `fn leading_zeros(self: &Self) -> usize` - Counts the number of bits from the start of the bit-slice to the first
- `fn trailing_ones(self: &Self) -> usize` - Counts the number of bits from the end of the bit-slice to the last bit
- `fn trailing_zeros(self: &Self) -> usize` - Counts the number of bits from the end of the bit-slice to the last bit
- `fn any(self: &Self) -> bool` - Tests if there is at least one bit set to `1` in the bit-slice.
- `fn all(self: &Self) -> bool` - Tests if every bit is set to `1` in the bit-slice.
- `fn not_any(self: &Self) -> bool` - Tests if every bit is cleared to `0` in the bit-slice.
- `fn not_all(self: &Self) -> bool` - Tests if at least one bit is cleared to `0` in the bit-slice.
- `fn some(self: &Self) -> bool` - Tests if at least one bit is set to `1`, and at least one bit is cleared
- `fn bit_domain(self: &Self) -> BitDomain<Const, T, O>` - Partitions a bit-slice into maybe-contended and known-uncontended parts.
- `fn bit_domain_mut(self: & mut Self) -> BitDomain<Mut, T, O>` - Partitions a mutable bit-slice into maybe-contended and
- `fn domain(self: &Self) -> Domain<Const, T, O>` - Views the underlying memory of a bit-slice, removing alias protections
- `fn domain_mut(self: & mut Self) -> Domain<Mut, T, O>` - Views the underlying memory of a bit-slice, removing alias protections
- `fn shift_start(self: & mut Self, by: usize)` - Shifts the contents of a bit-slice “left” (towards the zero-index),
- `fn shift_end(self: & mut Self, by: usize)` - Shifts the contents of a bit-slice “right” (away from the zero-index),
- `fn empty<'a>() -> &'a Self` - Produces an empty bit-slice with an arbitrary lifetime.
- `fn empty_mut<'a>() -> &'a  mut Self` - Produces an empty bit-slice with an arbitrary lifetime.
- `fn from_element(elem: &T) -> &Self` - Constructs a shared `&BitSlice` reference over a shared element.
- `fn from_element_mut(elem: & mut T) -> & mut Self` - Constructs an exclusive `&mut BitSlice` reference over an element.
- `fn from_slice(slice: &[T]) -> &Self` - Constructs a shared `&BitSlice` reference over a slice of elements.
- `fn try_from_slice(slice: &[T]) -> Result<&Self, BitSpanError<T>>` - Attempts to construct a shared `&BitSlice` reference over a slice of
- `fn from_slice_mut(slice: & mut [T]) -> & mut Self` - Constructs an exclusive `&mut BitSlice` reference over a slice of
- `fn try_from_slice_mut(slice: & mut [T]) -> Result<& mut Self, BitSpanError<T>>` - Attempts to construct an exclusive `&mut BitSlice` reference over a
- `fn from_slice_unchecked(slice: &[T]) -> &Self` - Constructs a shared `&BitSlice` over an element slice, without checking
- `fn from_slice_unchecked_mut(slice: & mut [T]) -> & mut Self` - Constructs an exclusive `&mut BitSlice` over an element slice, without
- `fn set_aliased(self: &Self, index: usize, value: bool)` - Writes a new value into a single bit, using alias-safe operations.
- `fn set_aliased_unchecked(self: &Self, index: usize, value: bool)` - Writes a new value into a single bit, using alias-safe operations and
- `fn to_bitvec(self: &Self) -> BitVec<<T as >::Unalias, O>` - Copies a bit-slice into an owned bit-vector.
- `fn len(self: &Self) -> usize` - Gets the number of bits in the bit-slice.
- `fn is_empty(self: &Self) -> bool` - Tests if the bit-slice is empty (length zero).
- `fn first(self: &Self) -> Option<BitRef<Const, T, O>>` - Gets a reference to the first bit of the bit-slice, or `None` if it is
- `fn first_mut(self: & mut Self) -> Option<BitRef<Mut, T, O>>` - Gets a mutable reference to the first bit of the bit-slice, or `None` if
- `fn split_first(self: &Self) -> Option<(BitRef<Const, T, O>, &Self)>` - Splits the bit-slice into a reference to its first bit, and the rest of
- `fn split_first_mut(self: & mut Self) -> Option<(BitRef<Mut, <T as >::Alias, O>, & mut BitSlice<<T as >::Alias, O>)>` - Splits the bit-slice into mutable references of its first bit, and the
- `fn split_last(self: &Self) -> Option<(BitRef<Const, T, O>, &Self)>` - Splits the bit-slice into a reference to its last bit, and the rest of
- `fn split_last_mut(self: & mut Self) -> Option<(BitRef<Mut, <T as >::Alias, O>, & mut BitSlice<<T as >::Alias, O>)>` - Splits the bit-slice into mutable references to its last bit, and the
- `fn last(self: &Self) -> Option<BitRef<Const, T, O>>` - Gets a reference to the last bit of the bit-slice, or `None` if it is
- `fn last_mut(self: & mut Self) -> Option<BitRef<Mut, T, O>>` - Gets a mutable reference to the last bit of the bit-slice, or `None` if
- `fn get<'a, I>(self: &'a Self, index: I) -> Option<<I as >::Immut>` - Gets a reference to a single bit or a subsection of the bit-slice,
- `fn get_mut<'a, I>(self: &'a  mut Self, index: I) -> Option<<I as >::Mut>` - Gets a mutable reference to a single bit or a subsection of the
- `fn get_unchecked<'a, I>(self: &'a Self, index: I) -> <I as >::Immut` - Gets a reference to a single bit or to a subsection of the bit-slice,
- `fn get_unchecked_mut<'a, I>(self: &'a  mut Self, index: I) -> <I as >::Mut` - Gets a mutable reference to a single bit or a subsection of the
- `fn as_ptr(self: &Self) -> BitPtr<Const, T, O>`
- `fn as_mut_ptr(self: & mut Self) -> BitPtr<Mut, T, O>`
- `fn as_ptr_range(self: &Self) -> Range<BitPtr<Const, T, O>>` - Produces a range of bit-pointers to each bit in the bit-slice.
- `fn as_mut_ptr_range(self: & mut Self) -> Range<BitPtr<Mut, T, O>>` - Produces a range of mutable bit-pointers to each bit in the bit-slice.
- `fn swap(self: & mut Self, a: usize, b: usize)` - Exchanges the bit values at two indices.
- `fn reverse(self: & mut Self)` - Reverses the order of bits in a bit-slice.
- `fn iter(self: &Self) -> Iter<T, O>` - Produces an iterator over each bit in the bit-slice.
- `fn iter_mut(self: & mut Self) -> IterMut<T, O>` - Produces a mutable iterator over each bit in the bit-slice.
- `fn windows(self: &Self, size: usize) -> Windows<T, O>` - Iterates over consecutive windowing subslices in a bit-slice.
- `fn chunks(self: &Self, chunk_size: usize) -> Chunks<T, O>` - Iterates over non-overlapping subslices of a bit-slice.
- `fn chunks_mut(self: & mut Self, chunk_size: usize) -> ChunksMut<T, O>` - Iterates over non-overlapping mutable subslices of a bit-slice.
- `fn chunks_exact(self: &Self, chunk_size: usize) -> ChunksExact<T, O>` - Iterates over non-overlapping subslices of a bit-slice.
- `fn chunks_exact_mut(self: & mut Self, chunk_size: usize) -> ChunksExactMut<T, O>` - Iterates over non-overlapping mutable subslices of a bit-slice.
- `fn rchunks(self: &Self, chunk_size: usize) -> RChunks<T, O>` - Iterates over non-overlapping subslices of a bit-slice, from the back
- `fn rchunks_mut(self: & mut Self, chunk_size: usize) -> RChunksMut<T, O>` - Iterates over non-overlapping mutable subslices of a bit-slice, from the
- `fn rchunks_exact(self: &Self, chunk_size: usize) -> RChunksExact<T, O>` - Iterates over non-overlapping subslices of a bit-slice, from the back
- `fn rchunks_exact_mut(self: & mut Self, chunk_size: usize) -> RChunksExactMut<T, O>` - Iterates over non-overlapping mutable subslices of a bit-slice, from the
- `fn split_at(self: &Self, mid: usize) -> (&Self, &Self)` - Splits a bit-slice in two parts at an index.
- `fn split_at_mut(self: & mut Self, mid: usize) -> (& mut BitSlice<<T as >::Alias, O>, & mut BitSlice<<T as >::Alias, O>)` - Splits a mutable bit-slice in two parts at an index.
- `fn split<F>(self: &Self, pred: F) -> Split<T, O, F>` - Iterates over subslices separated by bits that match a predicate. The
- `fn split_mut<F>(self: & mut Self, pred: F) -> SplitMut<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn split_inclusive<F>(self: &Self, pred: F) -> SplitInclusive<T, O, F>` - Iterates over subslices separated by bits that match a predicate. Unlike
- `fn split_inclusive_mut<F>(self: & mut Self, pred: F) -> SplitInclusiveMut<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn rsplit<F>(self: &Self, pred: F) -> RSplit<T, O, F>` - Iterates over subslices separated by bits that match a predicate, from
- `fn rsplit_mut<F>(self: & mut Self, pred: F) -> RSplitMut<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn splitn<F>(self: &Self, n: usize, pred: F) -> SplitN<T, O, F>` - Iterates over subslices separated by bits that match a predicate, giving
- `fn splitn_mut<F>(self: & mut Self, n: usize, pred: F) -> SplitNMut<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn rsplitn<F>(self: &Self, n: usize, pred: F) -> RSplitN<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn rsplitn_mut<F>(self: & mut Self, n: usize, pred: F) -> RSplitNMut<T, O, F>` - Iterates over mutable subslices separated by bits that match a
- `fn contains<T2, O2>(self: &Self, other: &BitSlice<T2, O2>) -> bool` - Tests if the bit-slice contains the given sequence anywhere within it.
- `fn starts_with<T2, O2>(self: &Self, needle: &BitSlice<T2, O2>) -> bool` - Tests if the bit-slice begins with the given sequence.
- `fn ends_with<T2, O2>(self: &Self, needle: &BitSlice<T2, O2>) -> bool` - Tests if the bit-slice ends with the given sequence.
- `fn strip_prefix<T2, O2>(self: &Self, prefix: &BitSlice<T2, O2>) -> Option<&Self>` - Removes a prefix bit-slice, if present.
- `fn strip_suffix<T2, O2>(self: &Self, suffix: &BitSlice<T2, O2>) -> Option<&Self>` - Removes a suffix bit-slice, if present.
- `fn rotate_left(self: & mut Self, by: usize)` - Rotates the contents of a bit-slice to the left (towards the zero
- `fn rotate_right(self: & mut Self, by: usize)` - Rotates the contents of a bit-slice to the right (away from the zero
- `fn fill(self: & mut Self, value: bool)` - Fills the bit-slice with a given bit.
- `fn fill_with<F>(self: & mut Self, func: F)` - Fills the bit-slice with bits produced by a generator function.
- `fn clone_from_slice<T2, O2>(self: & mut Self, src: &BitSlice<T2, O2>)`
- `fn copy_from_slice(self: & mut Self, src: &Self)`
- `fn copy_within<R>(self: & mut Self, src: R, dest: usize)` - Copies a span of bits to another location in the bit-slice.
- `fn swap_with_slice<T2, O2>(self: & mut Self, other: & mut BitSlice<T2, O2>)`
- `fn align_to<U>(self: &Self) -> (&Self, &BitSlice<U, O>, &Self)` - Produces bit-slice view(s) with different underlying storage types.
- `fn align_to_mut<U>(self: & mut Self) -> (& mut Self, & mut BitSlice<U, O>, & mut Self)` - Produces bit-slice view(s) with different underlying storage types.
- `fn to_vec(self: &Self) -> BitVec<<T as >::Unalias, O>`
- `fn repeat(self: &Self, n: usize) -> BitVec<<T as >::Unalias, O>` - Creates a bit-vector by repeating a bit-slice `n` times.

**Traits:** Sync, Eq, Send

**Trait Implementations:**

- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: BitVec<T, O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &BitSlice<T2, O2>)` - # Boolean Arithmetic
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: BitBox<T, O>)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &BitBox<T, O>)`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output` - Looks up a single bit by its semantic index.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &BitVec<T, O>)`
- **Index**
  - `fn index(self: &Self, index: Range<usize>) -> &<Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &BitArray<A, O2>) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, rhs: && mut BitSlice<T2, O2>) -> Option<cmp::Ordering>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: RangeTo<usize>) -> & mut <Self as >::Output`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: BitArray<A, O>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &BitVec<T2, O2>) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &BitBox<T, O>)`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, index: RangeToInclusive<usize>) -> &<Self as >::Output`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &BitArray<A, O>)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: BitVec<T, O>)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &BitSlice<T2, O2>)` - # Boolean Arithmetic
- **PartialEq**
  - `fn eq(self: &Self, other: &BitBox<T2, O2>) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: && mut BitSlice<T2, O2>) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &BitVec<T2, O2>) -> Option<cmp::Ordering>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: RangeFull) -> & mut <Self as >::Output`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &BitVec<T, O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &BitBox<T, O>)`
- **Index**
  - `fn index(self: &Self, index: RangeInclusive<usize>) -> &<Self as >::Output`
- **BitField**
  - `fn load_le<I>(self: &Self) -> I` - # `Lsb0` Little-Endian Integer Loading
  - `fn load_be<I>(self: &Self) -> I` - # `Lsb0` Big-Endian Integer Loading
  - `fn store_le<I>(self: & mut Self, value: I)` - # `Lsb0` Little-Endian Integer Storing
  - `fn store_be<I>(self: & mut Self, value: I)` - # `Lsb0` Big-Endian Integer Storing
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Self`
- **Ord**
  - `fn cmp(self: &Self, rhs: &Self) -> cmp::Ordering`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: Range<usize>) -> & mut <Self as >::Output`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, index: RangeFrom<usize>) -> &<Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &BitArray<A, O>) -> Option<cmp::Ordering>`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: RangeToInclusive<usize>) -> & mut <Self as >::Output`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &BitVec<T, O>)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &BitSlice<T2, O2>)` - # Boolean Arithmetic
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: BitArray<A, O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, rhs: &BitSlice<T2, O2>) -> Option<cmp::Ordering>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: BitBox<T, O>)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &BitArray<A, O>)`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: BitArray<A, O>)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: BitVec<T, O>)`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: RangeInclusive<usize>) -> & mut <Self as >::Output`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &BitArray<A, O>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &BitBox<T2, O2>) -> Option<cmp::Ordering>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, rhs: &&BitSlice<T2, O2>) -> Option<cmp::Ordering>`
- **Index**
  - `fn index(self: &Self, index: RangeTo<usize>) -> &<Self as >::Output`
- **BitField**
  - `fn load_le<I>(self: &Self) -> I` - # `Msb0` Little-Endian Integer Loading
  - `fn load_be<I>(self: &Self) -> I` - # `Msb0` Big-Endian Integer Loading
  - `fn store_le<I>(self: & mut Self, value: I)` - # `Msb0` Little-Endian Integer Storing
  - `fn store_be<I>(self: & mut Self, value: I)` - # `Msb0` Big-Endian Integer Storing
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &BitSlice<T2, O2>) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: BitBox<T, O>)`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: RangeFrom<usize>) -> & mut <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &&BitSlice<T2, O2>) -> bool`
- **Index**
  - `fn index(self: &Self, index: RangeFull) -> &<Self as >::Output`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`



## bitvec::slice::from_raw_parts_unchecked

*Function*

# Raw Bit-Slice Construction

This is equivalent to [`slice::from_raw_parts()`], except that it does not check
any of the encoding requirements.

## Safety

Callers must both uphold the safety requirements of that function, as well as
ensure that the arguments would not cause it to fail gracefully.

Arguments that would cause `from_raw_parts` to return `Err` instead produce a
bit-slice handle whose value is undefined.

## Parameters

1. `ptr`: A bit-pointer to a `T` memory element. The pointer’s data address must
   be well-aligned, the bit-index must be valid for `T`, the target region
   must be initialized for `len` bits.
1. `len`: A count of live bits beginning at `ptr`. It must not exceed
   [`MAX_BITS`].

## Returns

An exclusive `BitSlice` reference over the described region. If either of the
parameters are invalid, then the value of the reference is library-level
undefined.

[`MAX_BITS`]: crate::slice::BitSlice::MAX_BITS
[`slice::from_raw_parts()`]: crate::slice::from_raw_parts

```rust
fn from_raw_parts_unchecked<'a, T, O>(ptr: crate::BitPtr<wyz::Const, T, O>, len: usize) -> &'a BitSlice<T, O>
```



## bitvec::slice::from_raw_parts_unchecked_mut

*Function*

# Raw Bit-Slice Construction

This is equivalent to [`slice::from_raw_parts_mut()`], except that it does not
check any of the encoding requirements.

## Safety

Callers must both uphold the safety requirements of that function, as well as
ensure that the arguments would not cause it to fail gracefully.

Arguments that would cause `from_raw_parts_mut` to return `Err` instead produce
a bit-slice handle whose value is undefined.

## Parameters

1. `ptr`: A bit-pointer to a `T` memory element. The pointer’s data address must
   be well-aligned, the bit-index must be valid for `T`, the target region
   must be initialized for `len` bits.
1. `len`: A count of live bits beginning at `ptr`. It must not exceed
   [`MAX_BITS`].

## Returns

An exclusive `BitSlice` reference over the described region. If either of the
parameters are invalid, then the value of the reference is library-level
undefined. If any other reference, `BitSlice` or not, targets any of the bits
that this reference governs while it is alive, then behavior is language-level
undefined.

[`MAX_BITS`]: crate::slice::BitSlice::MAX_BITS
[`slice::from_raw_parts_mut()`]: crate::slice::from_raw_parts_mut

```rust
fn from_raw_parts_unchecked_mut<'a, T, O>(ptr: crate::BitPtr<wyz::Mut, T, O>, len: usize) -> &'a  mut BitSlice<T, O>
```




**bitvec > array**

# Module: array

## Contents

**Structs**

- [`BitArray`](#bitarray) - # Bit-Precision Array Immediate

---

## bitvec::array::BitArray

*Struct*

# Bit-Precision Array Immediate

This type is a wrapper over the [array fundamental][0] `[T; N]` that views its
contents as a [`BitSlice`] region. As an array, it can be held directly by value
and does not require an indirection such as the `&BitSlice` reference.

## Original

[`[T; N]`](https://doc.rust-lang.org/std/primitive.array.html)

## Usage

`BitArray` is a Rust analogue of the C++ [`std::bitset<N>`] container. However,
restrictions in the Rust type system do not allow specifying exact bit lengths
in the array type. Instead, it must specify a storage array that can contain all
the bits you want.

Because `BitArray` is a plain-old-data object, its fields are public and it has
no restrictions on its interior value. You can freely access the interior
storage and move data in or out of the `BitArray` type with no cost.

As a convenience, the [`BitArr!`] type-constructor macro can produce correct
type definitions from an exact bit count and your memory-layout type parameters.
Values of that type can then be built from the [`bitarr!`] *value*-constructor
macro:

```rust
use bitvec::prelude::*;

type Example = BitArr!(for 43, in u32, Msb0);
let example: Example = bitarr!(u32, Msb0; 1; 33);

struct HasBitfield {
  inner: Example,
}

let ex2 = HasBitfield {
  inner: BitArray::new([1, 2]),
};
```

Note that the actual type of the `Example` alias is `BitArray<[u32; 2], Msb0>`,
as that is `ceil(32, 43)`, so the `bitarr!` macro can accept any number of bits
in `33 .. 65` and will produce a value of the correct type.

## Type Parameters

`BitArray` differs from the other data structures in the crate in that it does
not take a `T: BitStore` parameter, but rather takes `A: BitViewSized`. That
trait is implemented by all `T: BitStore` scalars and all `[T; N]` arrays of
them, and provides the logic to translate the aggregate storage into the memory
sequence that the crate expects.

As with all `BitSlice` regions, the `O: BitOrder` parameter specifies the
ordering of bits within a single `A::Store` element.

## Future API Changes

Exact bit lengths cannot be encoded into the `BitArray` type until the
const-generics system in the compiler can allow type-level computation on type
integers. When this stabilizes, `bitvec` will issue a major upgrade that
replaces the `BitArray<A, O>` definition with `BitArray<T, O, const N: usize>`
and match the C++ `std::bitset<N>` definition.

## Large Bit-Arrays

As with ordinary arrays, large arrays can be expensive to move by value, and
should generally be preferred to have static locations such as actual `static`
bindings, a long lifetime in a low stack frame, or a heap allocation. While you
certainly can `Box<[BitArray<A, O>]>` directly, you may instead prefer the
[`BitBox`] or [`BitVec`] heap-allocated regions. These offer the same storage
behavior and are better optimized than `Box<BitArray>` for working with the
contained `BitSlice` region.

## Examples

```rust
use bitvec::prelude::*;

const WELL_KNOWN: BitArr!(for 16, in u8, Lsb0) = BitArray::<[u8; 2], Lsb0> {
  data: *b"bv",
  ..BitArray::ZERO
};

struct HasBitfields {
  inner: BitArr!(for 50, in u8, Lsb0),
}

impl HasBitfields {
  fn new() -> Self {
    Self {
      inner: bitarr!(u8, Lsb0; 0; 50),
    }
  }

  fn some_field(&self) -> &BitSlice<u8, Lsb0> {
    &self.inner[2 .. 52]
  }
}
```

[0]: https://doc.rust-lang.org/std/primitive.array.html
[`BitArr!`]: macro@crate::BitArr
[`BitBox`]: crate::boxed::BitBox
[`BitSlice`]: crate::slice::BitSlice
[`BitVec`]: crate::vec::BitVec
[`bitarr!`]: macro@crate::bitarr
[`std::bitset<N>`]: https://en.cppreference.com/w/cpp/utility/bitset

**Generic Parameters:**
- A
- O

**Fields:**
- `_ord: core::marker::PhantomData<O>` - The ordering of bits within an `A::Store` element.
- `data: A` - The wrapped data buffer.

**Methods:**

- `fn as_slice(self: &Self) -> &BitSlice<<A as >::Store, O>` - Returns a bit-slice containing the entire bit-array. Equivalent to
- `fn as_mut_slice(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>` - Returns a mutable bit-slice containing the entire bit-array. Equivalent
- `fn new(data: A) -> Self` - Wraps an existing buffer as a bit-array.
- `fn into_inner(self: Self) -> A` - Removes the bit-array wrapper, returning the contained buffer.
- `fn as_bitslice(self: &Self) -> &BitSlice<<A as >::Store, O>` - Explicitly views the bit-array as a bit-slice.
- `fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>` - Explicitly views the bit-array as a mutable bit-slice.
- `fn as_raw_slice(self: &Self) -> &[<A as >::Store]` - Views the bit-array as a slice of its underlying memory elements.
- `fn as_raw_mut_slice(self: & mut Self) -> & mut [<A as >::Store]` - Views the bit-array as a mutable slice of its underlying memory
- `fn len(self: &Self) -> usize` - Gets the length (in bits) of the bit-array.
- `fn is_empty(self: &Self) -> bool` - Tests whether the array is empty.

**Traits:** Eq, Copy

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **From**
  - `fn from(data: A) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: Idx) -> & mut <Self as >::Output`
- **TryFrom**
  - `fn try_from(src: &BitSlice<<A as >::Store, O>) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Rhs) -> bool`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut BitSlice<<A as >::Store, O>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Rhs)`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Rhs) -> <Self as >::Output`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **BitField**
  - `fn load_le<I>(self: &Self) -> I`
  - `fn load_be<I>(self: &Self) -> I`
  - `fn store_le<I>(self: & mut Self, value: I)`
  - `fn store_be<I>(self: & mut Self, value: I)`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Rhs) -> Option<cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, index: Idx) -> &<Self as >::Output`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Rhs)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Rhs)`
- **Borrow**
  - `fn borrow(self: &Self) -> &BitSlice<<A as >::Store, O>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &BitSlice<<A as >::Store, O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: Rhs) -> <Self as >::Output`




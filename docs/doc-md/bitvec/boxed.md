**bitvec > boxed**

# Module: boxed

## Contents

**Structs**

- [`BitBox`](#bitbox) - # Fixed-Size, Heap-Allocated, Bit Slice

---

## bitvec::boxed::BitBox

*Struct*

# Fixed-Size, Heap-Allocated, Bit Slice

`BitBox` is a heap-allocated [`BitSlice`] region. It is a distinct type because
the implementation of bit-slice pointers means that `Box<BitSlice>` cannot
exist. It can be created by cloning a bit-slice into the heap, or by freezing
the allocation of a [`BitVec`]

## Original

[`Box<[T]>`](alloc::boxed::Box)

## API Differences

As with `BitSlice`, this takes a pair of [`BitOrder`] and [`BitStore`] type
parameters to govern the buffer’s memory representation. Because `BitSlice` is
unsized, `BitBox` has almost none of the `Box` API, and is difficult to use
directly.

## Behavior

`BitBox`, like `&BitSlice`, is an opaque pointer to a bit-addressed slice
region. Unlike `&BitSlice`, it uses the allocator to guarantee that it is the
sole accessor to the referent buffer, and is able to use that uniqueness
guarantee to specialize some `BitSlice` behavior to be faster or more efficient.

## Safety

`BitBox` is, essentially, a `NonNull<BitSlice<T, O>>` pointer. The internal
value is opaque and cannot be inspected or modified by user code.

If you attempt to do so, your program becomes inconsistent. You will likely
break the allocator’s internal state and cause a crash. No guarantees of crash
*or* recovery are provided. Do not inspect or modify the `BitBox` handle value.

## Construction

The simplest way to construct a `BitBox` is by using the [`bitbox!`] macro. You
can also explicitly clone a `BitSlice` with [`BitBox::from_bitslice`], or freeze
a `BitVec` with [`BitVec::into_boxed_bitslice`].

## Examples

```rust
use bitvec::prelude::*;

let a = BitBox::from_bitslice(bits![1, 0, 1, 1, 0]);
let b = bitbox![0, 1, 0, 0, 1];

let b_raw: *mut BitSlice = BitBox::into_raw(b);
let b_reformed = unsafe { BitBox::from_raw(b_raw) };
```

[`BitBox::from_bitslice`]: self::BitBox::from_bitslice
[`BitOrder`]: crate::order::BitOrder
[`BitSlice`]: crate::slice::BitSlice
[`BitStore`]: crate::store::BitStore
[`BitVec`]: crate::vec::BitVec
[`BitVec::into_boxed_bitslice`]: crate::vec::BitVec::into_boxed_bitslice
[`bitbox!`]: macro@crate::bitbox

**Generic Parameters:**
- T
- O

**Methods:**

- `fn from_bitslice(slice: &BitSlice<T, O>) -> Self` - Copies a bit-slice region into a new bit-box allocation.
- `fn from_boxed_slice(boxed: Box<[T]>) -> Self` - Converts a `Box<[T]>` into a `BitBox<T, O>`, in place.
- `fn try_from_boxed_slice(boxed: Box<[T]>) -> Result<Self, Box<[T]>>` - Attempts to convert an ordinary boxed slice into a boxed bit-slice.
- `fn into_boxed_slice(self: Self) -> Box<[T]>` - Converts the bit-box back into an ordinary boxed element slice.
- `fn into_bitvec(self: Self) -> BitVec<T, O>` - Converts the bit-box into a bit-vector.
- `fn as_bitslice(self: &Self) -> &BitSlice<T, O>` - Explicitly views the bit-box as a bit-slice.
- `fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<T, O>` - Explicitly views the bit-box as a mutable bit-slice.
- `fn as_raw_slice(self: &Self) -> &[T]` - Views the bit-box as a slice of its underlying memory elements.
- `fn as_raw_mut_slice(self: & mut Self) -> & mut [T]` - Views the bit-box as a mutable slice of its underlying memory elements.
- `fn fill_uninitialized(self: & mut Self, value: bool)` - Sets the unused bits outside the `BitBox` buffer to a fixed value.
- `fn force_align(self: & mut Self)` - Ensures that the allocated buffer has no dead bits between the start of
- `fn from_raw(raw: *mut BitSlice<T, O>) -> Self` - Constructs a bit-box from a raw bit-slice pointer.
- `fn into_raw(this: Self) -> *mut BitSlice<T, O>` - Consumes the bit-box, returning a raw bit-slice pointer.
- `fn leak<'a>(this: Self) -> &'a  mut BitSlice<T, O>` - Deliberately leaks the allocated memory, returning an

**Traits:** Eq, Sync, Send

**Trait Implementations:**

- **From**
  - `fn from(slice: &BitSlice<T, O>) -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Borrow**
  - `fn borrow(self: &Self) -> &BitSlice<T, O>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Rhs) -> Option<cmp::Ordering>`
- **TryFrom**
  - `fn try_from(boxed: Box<[T]>) -> Result<Self, <Self as >::Error>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **FromIterator**
  - `fn from_iter<II>(iter: II) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &BitSlice<T, O>`
- **BitOr**
  - `fn bitor(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Index**
  - `fn index(self: &Self, index: Idx) -> &<Self as >::Output`
- **From**
  - `fn from(elem: Box<T>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Rhs) -> bool`
- **From**
  - `fn from(array: BitArray<A, O>) -> Self`
- **From**
  - `fn from(cow: Cow<'a, BitSlice<T, O>>) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Rhs)`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut BitSlice<T, O>`
- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut BitSlice<T, O>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Rhs)`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: Idx) -> & mut <Self as >::Output`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **BitField**
  - `fn load_le<I>(self: &Self) -> I`
  - `fn load_be<I>(self: &Self) -> I`
  - `fn store_le<I>(self: & mut Self, value: I)`
  - `fn store_be<I>(self: & mut Self, value: I)`
- **From**
  - `fn from(bv: BitVec<T, O>) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Rhs)`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`




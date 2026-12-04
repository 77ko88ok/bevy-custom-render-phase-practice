**bitvec > ptr > single**

# Module: ptr::single

## Contents

**Structs**

- [`BitPtr`](#bitptr) - # Single-Bit Pointer

**Enums**

- [`BitPtrError`](#bitptrerror) - Errors produced by invalid bit-pointer components.

---

## bitvec::ptr::single::BitPtr

*Struct*

# Single-Bit Pointer

This structure defines a pointer to exactly one bit in a memory element. It is a
structure, rather than an encoding of a `*Bit` raw pointer, because it contains
more information than can be packed into such a pointer. Furthermore, it can
uphold the same requirements and guarantees that the rest of the crate demands,
whereäs a raw pointer cannot.

## Original

[`*bool`](https://doc.rust-lang.org/std/primitive.pointer.html) and
[`NonNull<bool>`](core::ptr::NonNull)

## API Differences

Since raw pointers are not sufficient in space or guarantees, and are limited by
not being marked `#[fundamental]`, this is an ordinary `struct`. Because it
cannot use the `*const`/`*mut` distinction that raw pointers and references can,
this encodes mutability in a type parameter instead.

In order to be consistent with the rest of the crate, particularly the
`*BitSlice` encoding, this enforces that all `T` element addresses are
well-aligned to `T` and non-null. While this type is used in the API as an
analogue of raw pointers, it is restricted in value to only contain the values
of valid *references* to memory, not arbitrary pointers.

## ABI Differences

This is aligned to `1`, rather than the processor word, in order to enable some
crate-internal space optimizations.

## Type Parameters

- `M`: Marks whether the pointer has mutability permissions to the referent
  memory. Only `Mut` pointers can be used to create `&mut` references.
- `T`: A memory type used to select both the register width and the bus behavior
  when performing memory accesses.
- `O`: The ordering of bits within a memory element.

## Usage

This structure is used as the `bitvec` equivalent to `*bool`. It is used in all
raw-pointer APIs and provides behavior to emulate raw pointers. It cannot be
directly dereferenced, as it is not a pointer; it can only be transformed back
into higher referential types, or used in functions that accept it.

These pointers can never be null or misaligned.

## Safety

Rust and LLVM **do not** have a concept of bit-level initialization yet.
Furthermore, the underlying foundational code that this type uses to manipulate
individual bits in memory relies on construction of **shared references** to
memory, which means that unlike standard pointers, the `T` element to which
`BitPtr` values point must always be **already initialized** in your program
context.

`bitvec` is not able to detect or enforce this requirement, and is currently not
able to avoid it. See [`BitAccess`] for more information.

[`BitAccess`]: crate::access::BitAccess

**Generic Parameters:**
- M
- T
- O

**Methods:**

- `fn as_mut<'a>(self: Self) -> Option<BitRef<'a, Mut, T, O>>` - Produces a proxy reference to the referent bit.
- `fn copy_from<T2, O2>(self: Self, src: BitPtr<Const, T2, O2>, count: usize)` - Copies `count` bits from the region starting at `src` to the region
- `fn copy_from_nonoverlapping<T2, O2>(self: Self, src: BitPtr<Const, T2, O2>, count: usize)` - Copies `count` bits from the region starting at `src` to the region
- `fn drop_in_place(self: Self)` - Runs the destructor of the referent value.
- `fn write(self: Self, value: bool)` - Writes a new bit into the given location.
- `fn write_volatile(self: Self, value: bool)` - Writes a new bit using volatile I/O operations.
- `fn write_unaligned(self: Self, value: bool)` - Writes a bit into memory, tolerating unaligned addresses.
- `fn replace(self: Self, value: bool) -> bool` - Replaces the bit at `*self` with a new value, returning the previous
- `fn swap<T2, O2>(self: Self, with: BitPtr<Mut, T2, O2>)` - Swaps the bits at two mutable locations.
- `fn new(ptr: Address<M, T>, bit: BitIdx<<T as >::Mem>) -> Result<Self, MisalignError<T>>` - Tries to construct a `BitPtr` from a memory location and a bit index.
- `fn new_unchecked(ptr: Address<M, T>, bit: BitIdx<<T as >::Mem>) -> Self` - Constructs a `BitPtr` from an address and head index, without checking
- `fn address(self: Self) -> Address<M, T>` - Gets the address of the base storage element.
- `fn bit(self: Self) -> BitIdx<<T as >::Mem>` - Gets the `BitIdx` that selects the bit within the memory element.
- `fn raw_parts(self: Self) -> (Address<M, T>, BitIdx<<T as >::Mem>)` - Decomposes a bit-pointer into its element address and bit index.
- `fn to_const(self: Self) -> BitPtr<Const, T, O>` - Removes write permissions from a bit-pointer.
- `fn to_mut(self: Self) -> BitPtr<Mut, T, O>` - Adds write permissions to a bit-pointer.
- `fn is_null(self: Self) -> bool` - Tests if a bit-pointer is the null value.
- `fn cast<U>(self: Self) -> BitPtr<M, U, O>` - Casts to a `BitPtr` with a different storage parameter.
- `fn to_raw_parts(self: Self) -> (Address<M, T>, BitIdx<<T as >::Mem>)` - Decomposes a bit-pointer into its address and head-index components.
- `fn as_ref<'a>(self: Self) -> Option<BitRef<'a, Const, T, O>>` - Produces a proxy reference to the referent bit.
- `fn offset(self: Self, count: isize) -> Self` - Creates a new bit-pointer at a specified offset from the original.
- `fn wrapping_offset(self: Self, count: isize) -> Self` - Creates a new bit-pointer at a specified offset from the original.
- `fn offset_from<U>(self: Self, origin: BitPtr<M, U, O>) -> isize` - Calculates the distance (in bits) between two bit-pointers.
- `fn add(self: Self, count: usize) -> Self` - Adjusts a bit-pointer upwards in memory. This is equivalent to
- `fn sub(self: Self, count: usize) -> Self` - Adjusts a bit-pointer downwards in memory. This is equivalent to
- `fn wrapping_add(self: Self, count: usize) -> Self` - Adjusts a bit-pointer upwards in memory, using wrapping semantics. This
- `fn wrapping_sub(self: Self, count: usize) -> Self` - Adjusts a bit-pointer downwards in memory, using wrapping semantics.
- `fn read(self: Self) -> bool` - Reads the bit from `*self`.
- `fn read_volatile(self: Self) -> bool` - Reads the bit from `*self` using a volatile load.
- `fn read_unaligned(self: Self) -> bool` - Reads the bit from `*self` using an unaligned memory access.
- `fn copy_to<T2, O2>(self: Self, dest: BitPtr<Mut, T2, O2>, count: usize)` - Copies `count` bits from `self` to `dest`. The source and destination
- `fn copy_to_nonoverlapping<T2, O2>(self: Self, dest: BitPtr<Mut, T2, O2>, count: usize)` - Copies `count` bits from `self` to `dest`. The source and destination
- `fn align_offset(self: Self, align: usize) -> usize` - Computes the offset (in bits) that needs to be applied to the
- `fn from_ref(elem: &T) -> Self` - Constructs a `BitPtr` to the zeroth bit in a single element.
- `fn from_slice(slice: &[T]) -> Self` - Constructs a `BitPtr` to the zeroth bit in the zeroth element of a
- `fn pointer(self: &Self) -> *const T` - Gets a raw pointer to the memory element containing the selected bit.
- `fn from_mut(elem: & mut T) -> Self` - Constructs a mutable `BitPtr` to the zeroth bit in a single element.
- `fn from_mut_slice(slice: & mut [T]) -> Self` - Constructs a `BitPtr` to the zeroth bit in the zeroth element of a
- `fn from_slice_mut(slice: & mut [T]) -> Self` - Constructs a mutable `BitPtr` to the zeroth bit in the zeroth element of
- `fn pointer(self: &Self) -> *mut T` - Gets a raw pointer to the memory location containing the selected bit.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **From**
  - `fn from(elem: &T) -> Self`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &BitPtr<M2, T2, O>) -> bool`
- **From**
  - `fn from(elem: & mut T) -> Self`
- **TryFrom**
  - `fn try_from(elem: *const T) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(elem: *mut T) -> Result<Self, <Self as >::Error>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &BitPtr<M2, T2, O>) -> Option<cmp::Ordering>`



## bitvec::ptr::single::BitPtrError

*Enum*

Errors produced by invalid bit-pointer components.

**Generic Parameters:**
- T

**Variants:**
- `Null(wyz::NullPtrError)` - Attempted to construct a bit-pointer with the null element address.
- `Misaligned(super::MisalignError<T>)` - Attempted to construct a bit-pointer with an address not aligned for the

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(err: NullPtrError) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(err: MisalignError<T>) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`




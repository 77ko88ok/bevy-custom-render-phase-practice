**bitvec > vec**

# Module: vec

## Contents

**Structs**

- [`BitVec`](#bitvec) - # Bit-Precision Dynamic Array

---

## bitvec::vec::BitVec

*Struct*

# Bit-Precision Dynamic Array

This is an analogue to `Vec<bool>` that stores its data using a compaction
scheme to ensure that each `bool` takes exactly one bit of memory. It is similar
to the C++ type [`std::vector<bool>`], but uses `bitvec`’s type parameter system
to provide more detailed control over the in-memory representation.

This is *always* a heap allocation. If you know your sizes at compile-time, you
may prefer to use [`BitArray`] instead, which is able to store its data as an
immediate value rather than through an indirection.

## Documentation Practices

`BitVec` exactly replicates the API of the standard-library `Vec` type,
including inherent methods, trait implementations, and relationships with the
[`BitSlice`] slice analogue.

Items that are either direct ports, or renamed variants, of standard-library
APIs will have a `## Original` section that links to their standard-library
documentation. Items that map to standard-library APIs but have a different API
signature will also have an `## API Differences` section that describes what
the difference is, why it exists, and how to transform your code to fit it. For
example:

## Original

[`Vec<T>`](alloc::vec::Vec)

## API Differences

As with all `bitvec` data structures, this takes two type parameters `<T, O>`
that govern the bit-vector’s storage representation in the underlying memory,
and does *not* take a type parameter to govern what data type it stores (always
`bool`)

## Suggested Uses

`BitVec` is able to act as a compacted `usize => bool` dictionary, and is useful
for holding large collections of truthiness. For instance, you might replace a
`Vec<Option<T>>` with a `(BitVec, Vec<MaybeUninit<T>>`) to cut down on the
resident size of the discriminant.

Through the [`BitField`] trait, `BitVec` is also able to act as a transport
buffer for data that can be marshalled as integers. Serializing data to a
narrower compacted form, or deserializing data *from* that form, can be easily
accomplished by viewing subsets of a bit-vector and storing integers into, or
loading integers out of, that subset. As an example, transporting four ten-bit
integers can be done in five bytes instead of eight like so:

```rust
use bitvec::prelude::*;

let mut bv = bitvec![u8, Msb0; 0; 40];
bv[0 .. 10].store::<u16>(0x3A8);
bv[10 .. 20].store::<u16>(0x2F9);
bv[20 .. 30].store::<u16>(0x154);
bv[30 .. 40].store::<u16>(0x06D);
```

If you wish to use bit-field memory representations as `struct` fields rather
than a transport buffer, consider `BitArray` instead: that type keeps its data
as an immediate, and is more likely to act like a C struct with bitfields.

## Examples

`BitVec` has exactly the same API as `Vec<bool>`, and even extends it with some
of `Vec<T>`’s behaviors. As a brief tour:

### Push and Pop

```rust
use bitvec::prelude::*;

let mut bv: BitVec = BitVec::new();
bv.push(false);
bv.push(true);

assert_eq!(bv.len(), 2);
assert_eq!(bv[0], false);

assert_eq!(bv.pop(), Some(true));
assert_eq!(bv.len(), 1);
```

### Writing Into a Bit-Vector

The only `Vec<bool>` API that `BitVec` does *not* implement is `IndexMut`,
because that is not yet possible. Instead, [`.get_mut()`] can produce a proxy
reference, or [`.set()`] can take an index and a value to write.

```rust
use bitvec::prelude::*;

let mut bv: BitVec = BitVec::new();
bv.push(false);

*bv.get_mut(0).unwrap() = true;
assert!(bv[0]);
bv.set(0, false);
assert!(!bv[0]);
```

### Macro Construction

Like `Vec`, `BitVec` also has a macro constructor: [`bitvec!`] takes a sequence
of bit expressions and encodes them at compile-time into a suitable buffer. At
run-time, this buffer is copied into the heap as a `BitVec` with no extra cost
beyond the allocation.

```rust
use bitvec::prelude::*;

let bv = bitvec![0; 10];
let bv = bitvec![0, 1, 0, 0, 1];
let bv = bitvec![u16, Msb0; 1; 20];
```

### Borrowing as `BitSlice`

`BitVec` lends its buffer as a `BitSlice`, so you can freely give permission to
view or modify the contained data without affecting the allocation:

```rust
use bitvec::prelude::*;

fn read_bitslice(bits: &BitSlice) {
  // …
}

let bv = bitvec![0; 30];
read_bitslice(&bv);
let bs: &BitSlice = &bv;
```

## Other Notes

The default type parameters are `<usize, Lsb0>`. This is the most performant
pair when operating on memory, but likely does not match your needs if you are
using `BitVec` to represent a transport buffer. See [the user guide][book] for
more details on how the type parameters govern memory representation.

Applications, or single-purpose libraries, built atop `bitvec` will likely want
to create a `type` alias with specific type parameters for their usage. `bitvec`
is fully generic over the ordering/storage types, but this generality is rarely
useful for client crates to propagate. `<usize, Lsb0>` is fastest; `<u8, Msb0>`
matches what most debugger views of memory will print, and the rest are
documented in the guide.

## Safety

Unlike the other data structures in this crate, `BitVec` is uniquely able to
hold uninitialized memory and produce pointers into it. As described in the
[`BitAccess`] documentation, this crate is categorically unable to operate on
uninitialized memory in any way. In particular, you may not allocate a buffer
using [`::with_capacity()`], then use [`.as_mut_bitptr()`] to create a pointer
used to write into the uninitialized buffer.

You must always initialize the buffer contents of a `BitVec` before attempting
to view its contents. You can accomplish this through safe APIs such as
`.push()`, `.extend()`, or `.reserve()`. These are all guaranteed to safely
initialize the memory elements underlying the `BitVec` buffer without incurring
undefined behavior in their operation.

[book]: https://bitvecto-rs.github.io/bitvec/type-parameters.html
[`BitAccess`]: crate::access::BitAccess
[`BitArray`]: crate::array::BitArray
[`BitField`]: crate::field::BitField
[`BitSlice`]: crate::slice::BitSlice
[`bitvec!`]: macro@crate::bitvec
[`std::vector<bool>`]: https://en.cppreference.com/w/cpp/container/vector_bool
[`.as_mut_bitptr()`]: crate::slice::BitSlice::as_mut_bitptr
[`.get_mut()`]: crate::slice::BitSlice::get_mut
[`.set()`]: crate::slice::BitSlice::set
[`::with_capacity()`]: Self::with_capacity

**Generic Parameters:**
- T
- O

**Methods:**

- `fn as_bitslice(self: &Self) -> &BitSlice<T, O>` - Explicitly views the bit-vector as a bit-slice.
- `fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<T, O>` - Explicitly views the bit-vector as a mutable bit-slice.
- `fn as_raw_slice(self: &Self) -> &[T]` - Views the bit-vector as a slice of its underlying memory elements.
- `fn as_raw_mut_slice(self: & mut Self) -> & mut [T]` - Views the bit-vector as a mutable slice of its underlying memory
- `fn as_bitptr(self: &Self) -> BitPtr<Const, T, O>` - Creates an unsafe shared bit-pointer to the start of the buffer.
- `fn as_mut_bitptr(self: & mut Self) -> BitPtr<Mut, T, O>` - Creates an unsafe writable bit-pointer to the start of the buffer.
- `fn into_boxed_bitslice(self: Self) -> BitBox<T, O>` - Converts a bit-vector into a boxed bit-slice.
- `fn into_vec(self: Self) -> Vec<T>` - Converts a bit-vector into a `Vec` of its underlying storage.
- `fn set_elements(self: & mut Self, element: <T as >::Mem)` - Overwrites each element (visible in [`.as_raw_mut_slice()`]) with a new
- `fn set_uninitialized(self: & mut Self, value: bool)` - Sets the uninitialized bits of a bit-vector to a known value.
- `fn force_align(self: & mut Self)` - Ensures that the live region of the bit-vector’s contents begin at the
- `fn repeat(bit: bool, len: usize) -> Self` - Creates a new bit-vector by repeating a bit for the desired length.
- `fn from_bitslice(slice: &BitSlice<T, O>) -> Self` - Copies the contents of a bit-slice into a new heap allocation.
- `fn from_element(elem: T) -> Self` - Constructs a new bit-vector from a single element.
- `fn from_slice(slice: &[T]) -> Self` - Constructs a new bit-vector from a slice of memory elements.
- `fn try_from_slice(slice: &[T]) -> Result<Self, BitSpanError<T>>` - Fallibly constructs a new bit-vector from a slice of memory elements.
- `fn from_vec(vec: Vec<T>) -> Self` - Converts a regular vector in-place into a bit-vector.
- `fn try_from_vec(vec: Vec<T>) -> Result<Self, Vec<T>>` - Attempts to convert a regular vector in-place into a bit-vector.
- `fn extend_from_bitslice<T2, O2>(self: & mut Self, other: &BitSlice<T2, O2>)` - Appends the contents of a bit-slice to a bit-vector.
- `fn extend_from_raw_slice(self: & mut Self, slice: &[T])` - Appends a slice of `T` elements to a bit-vector.
- `fn new() -> Self` - Constructs a new, empty, bit-vector.
- `fn with_capacity(capacity: usize) -> Self` - Allocates a new, empty, bit-vector with space for at least `capacity`
- `fn from_raw_parts(bitptr: BitPtr<Mut, T, O>, length: usize, capacity: usize) -> Self` - Constructs a bit-vector handle from its constituent fields.
- `fn into_raw_parts(self: Self) -> (BitPtr<Mut, T, O>, usize, usize)` - Decomposes a bit-vector into its constituent member fields.
- `fn capacity(self: &Self) -> usize` - Gets the allocation capacity, measured in bits.
- `fn reserve(self: & mut Self, additional: usize)` - Ensures that the bit-vector has allocation capacity for *at least*
- `fn reserve_exact(self: & mut Self, additional: usize)` - Ensures that the bit-vector has allocation capacity for *at least*
- `fn shrink_to_fit(self: & mut Self)` - Releases excess capacity back to the allocator.
- `fn into_boxed_slice(self: Self) -> BitBox<T, O>`
- `fn truncate(self: & mut Self, new_len: usize)` - Shortens the bit-vector, keeping the first `new_len` bits and discarding
- `fn as_slice(self: &Self) -> &BitSlice<T, O>`
- `fn as_mut_slice(self: & mut Self) -> & mut BitSlice<T, O>`
- `fn as_ptr(self: &Self) -> BitPtr<Const, T, O>`
- `fn as_mut_ptr(self: & mut Self) -> BitPtr<Mut, T, O>`
- `fn set_len(self: & mut Self, new_len: usize)` - Resizes a bit-vector to a new length.
- `fn swap_remove(self: & mut Self, index: usize) -> bool` - Takes a bit out of the bit-vector.
- `fn insert(self: & mut Self, index: usize, value: bool)` - Inserts a bit at a given position, shifting all bits after it one spot
- `fn remove(self: & mut Self, index: usize) -> bool` - Removes a bit at a given position, shifting all bits after it one spot
- `fn retain<F>(self: & mut Self, func: F)` - Retains only the bits that the predicate allows.
- `fn push(self: & mut Self, value: bool)` - Appends a single bit to the vector.
- `fn pop(self: & mut Self) -> Option<bool>` - Attempts to remove the trailing bit from the bit-vector.
- `fn append<T2, O2>(self: & mut Self, other: & mut BitVec<T2, O2>)` - Moves all the bits out of `other` into the back of `self`.
- `fn drain<R>(self: & mut Self, range: R) -> Drain<T, O>` - Iterates over a portion of the bit-vector, *removing* all yielded bits
- `fn clear(self: & mut Self)` - Empties the bit-vector.
- `fn len(self: &Self) -> usize` - Gets the length of the bit-vector.
- `fn is_empty(self: &Self) -> bool` - Tests if the bit-vector is empty.
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the bit-vector in half at an index, moving `self[at ..]` out into
- `fn resize_with<F>(self: & mut Self, new_len: usize, func: F)` - Resizes the bit-vector to a new length, using a function to produce each
- `fn leak<'a>(self: Self) -> &'a  mut BitSlice<T, O>` - Destroys the `BitVec` handle without destroying the bit-vector
- `fn resize(self: & mut Self, new_len: usize, value: bool)` - Resizes the bit-vector to a new length. New bits are initialized to
- `fn extend_from_slice<T2, O2>(self: & mut Self, other: &BitSlice<T2, O2>)`
- `fn extend_from_within<R>(self: & mut Self, src: R)` - Extends `self` by copying an internal range of its bit-slice as the
- `fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<T, O, <I as >::IntoIter>` - Modifies [`self.drain()`] so that the removed bit-slice is instead

**Traits:** Sync, Send, Eq

**Trait Implementations:**

- **BitXor**
  - `fn bitxor(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **From**
  - `fn from(boxed: BitBox<T, O>) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Rhs) -> <Self as >::Output`
- **Drop**
  - `fn drop(self: & mut Self)`
- **From**
  - `fn from(slice: &BitSlice<T, O>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Self`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Index**
  - `fn index(self: &Self, index: Idx) -> &<Self as >::Output`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **From**
  - `fn from(cow: Cow<'a, BitSlice<T, O>>) -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **TryFrom**
  - `fn try_from(vec: Vec<T>) -> Result<Self, <Self as >::Error>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Rhs)`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &BitSlice<T, O>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Rhs) -> bool`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Borrow**
  - `fn borrow(self: &Self) -> &BitSlice<T, O>`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Rhs)`
- **From**
  - `fn from(slice: & mut BitSlice<T, O>) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Self`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, rhs: Rhs) -> <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: Idx) -> & mut <Self as >::Output`
- **From**
  - `fn from(array: BitArray<A, O>) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Default**
  - `fn default() -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut BitSlice<T, O>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Rhs) -> Option<cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut BitSlice<T, O>`
- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> io::Result<usize>`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> io::Result<usize>`
  - `fn flush(self: & mut Self) -> io::Result<()>`
- **BitField**
  - `fn load_le<I>(self: &Self) -> I`
  - `fn load_be<I>(self: &Self) -> I`
  - `fn store_le<I>(self: & mut Self, value: I)`
  - `fn store_be<I>(self: & mut Self, value: I)`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Rhs)`




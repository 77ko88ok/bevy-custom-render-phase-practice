**bitvec > vec > BitVec**

# Module: vec::BitVec

## Contents

**Functions**

- [`as_bitslice`](#as_bitslice) - Explicitly views the bit-vector as a bit-slice.
- [`as_mut_bitslice`](#as_mut_bitslice) - Explicitly views the bit-vector as a mutable bit-slice.
- [`as_raw_mut_slice`](#as_raw_mut_slice) - Views the bit-vector as a mutable slice of its underlying memory
- [`as_raw_slice`](#as_raw_slice) - Views the bit-vector as a slice of its underlying memory elements.
- [`capacity`](#capacity) - Gets the allocation capacity, measured in bits.
- [`drain`](#drain) - Iterates over a portion of the bit-vector, *removing* all yielded bits
- [`extend_from_bitslice`](#extend_from_bitslice) - Appends the contents of a bit-slice to a bit-vector.
- [`force_align`](#force_align) - Ensures that the live region of the bit-vector’s contents begin at the
- [`from_bitslice`](#from_bitslice) - Copies the contents of a bit-slice into a new heap allocation.
- [`from_raw_parts`](#from_raw_parts) - Constructs a bit-vector handle from its constituent fields.
- [`into_boxed_bitslice`](#into_boxed_bitslice) - Converts a bit-vector into a boxed bit-slice.
- [`into_raw_parts`](#into_raw_parts) - Decomposes a bit-vector into its constituent member fields.
- [`push`](#push) - Appends a single bit to the vector.
- [`reserve`](#reserve) - Ensures that the bit-vector has allocation capacity for *at least*
- [`reserve_exact`](#reserve_exact) - Ensures that the bit-vector has allocation capacity for *at least*
- [`set_uninitialized`](#set_uninitialized) - Sets the uninitialized bits of a bit-vector to a known value.
- [`splice`](#splice) - Modifies [`self.drain()`] so that the removed bit-slice is instead
- [`with_capacity`](#with_capacity) - Allocates a new, empty, bit-vector with space for at least `capacity`

---

## bitvec::vec::BitVec::as_bitslice

*Function*

Explicitly views the bit-vector as a bit-slice.

```rust
fn as_bitslice(self: &Self) -> &BitSlice<T, O>
```



## bitvec::vec::BitVec::as_mut_bitslice

*Function*

Explicitly views the bit-vector as a mutable bit-slice.

```rust
fn as_mut_bitslice(self: & mut Self) -> & mut BitSlice<T, O>
```



## bitvec::vec::BitVec::as_raw_mut_slice

*Function*

Views the bit-vector as a mutable slice of its underlying memory
elements.

```rust
fn as_raw_mut_slice(self: & mut Self) -> & mut [T]
```



## bitvec::vec::BitVec::as_raw_slice

*Function*

Views the bit-vector as a slice of its underlying memory elements.

```rust
fn as_raw_slice(self: &Self) -> &[T]
```



## bitvec::vec::BitVec::capacity

*Function*

Gets the allocation capacity, measured in bits.

This counts how many total bits the bit-vector can store before it must
perform a reällocation to acquire more memory.

If the capacity is not a multiple of 8, you should call
[`.force_align()`].

## Original

[`Vec::capacity`](alloc::vec::Vec::capacity)

## Examples

```rust
use bitvec::prelude::*;

let bv = bitvec![0, 1, 0, 0, 1];
```

[`.force_align()`]: Self::force_align

```rust
fn capacity(self: &Self) -> usize
```



## bitvec::vec::BitVec::drain

*Function*

Iterates over a portion of the bit-vector, *removing* all yielded bits
from it.

When the iterator drops, *all* bits in its coverage are removed from
`self`, even if the iterator did not yield them. If the iterator is
leaked or otherwise forgotten, and its destructor never runs, then the
amount of un-yielded bits removed from the bit-vector is not specified.

## Original

[`Vec::drain`](alloc::vec::Vec::drain)

## Panics

This panics if `range` departs `0 .. self.len()`.

## Examples

```rust
use bitvec::prelude::*;

let mut bv = bitvec![0, 1, 0, 0, 1];
let bv2 = bv.drain(1 ..= 3).collect::<BitVec>();
assert_eq!(bv, bits![0,          1]);
assert_eq!(bv2, bits![1, 0, 0]);

// A full range clears the bit-vector.
bv.drain(..);
assert!(bv.is_empty());
```

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<T, O>
```



## bitvec::vec::BitVec::extend_from_bitslice

*Function*

Appends the contents of a bit-slice to a bit-vector.

This can extend from a bit-slice of any type parameters; it is not
restricted to using the same parameters as `self`. However, when the
type parameters *do* match, it is possible for this to use a batch-copy
optimization to go faster than the individual-bit crawl that is
necessary when they differ.

Until Rust provides extensive support for specialization in trait
implementations, you should use this method whenever you are extending
from a `BitSlice` proper, and only use the general [`.extend()`]
implementation if you are required to use a generic `bool` source.

## Original

[`Vec::extend_from_slice`](alloc::vec::Vec::extend_from_slice)

## Examples

```rust
use bitvec::prelude::*;

let mut bv = bitvec![0, 1];
bv.extend_from_bitslice(bits![0, 1, 0, 0, 1]);
assert_eq!(bv, bits![0, 1, 0, 1, 0, 0, 1]);
```

[`.extend()`]: https://docs.rs/bitvec/latest/bitvec/vec/struct.Vec.html#impl-Extend

```rust
fn extend_from_bitslice<T2, O2>(self: & mut Self, other: &BitSlice<T2, O2>)
```



## bitvec::vec::BitVec::force_align

*Function*

Ensures that the live region of the bit-vector’s contents begin at the
front edge of the buffer.

`BitVec` has performance optimizations where it moves its view of its
buffer contents in order to avoid needless moves of its data within the
buffer. This can lead to unexpected contents of the raw memory values,
so this method ensures that the semantic contents of the bit-vector
match its in-memory storage.

## Examples

```rust
use bitvec::prelude::*;

let data = 0b00_1111_00u8;
let bits = data.view_bits::<Msb0>();

let mut bv = bits[2 .. 6].to_bitvec();
assert_eq!(bv, bits![1; 4]);
assert_eq!(bv.as_raw_slice()[0], data);

bv.force_align();
assert_eq!(bv, bits![1; 4]);
// BitVec does not specify the value of dead bits in its buffer.
assert_eq!(bv.as_raw_slice()[0] & 0xF0, 0xF0);
```

```rust
fn force_align(self: & mut Self)
```



## bitvec::vec::BitVec::from_bitslice

*Function*

Copies the contents of a bit-slice into a new heap allocation.

This copies the raw underlying elements into a new allocation, and sets
the produced bit-vector to use the same memory layout as the originating
bit-slice. This means that it may begin at any bit in the first element,
not just the zeroth bit. If you require this property, call
[`.force_align()`].

Dead bits in the copied memory elements are guaranteed to be zeroed.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![0, 1, 0, 0, 1];
let bv = BitVec::from_bitslice(bits);
assert_eq!(bv, bits);
```

[`.force_align()`]: Self::force_align

```rust
fn from_bitslice(slice: &BitSlice<T, O>) -> Self
```



## bitvec::vec::BitVec::from_raw_parts

*Function*

Constructs a bit-vector handle from its constituent fields.

## Original

[`Vec::from_raw_parts`](alloc::vec::Vec::from_raw_parts)

## Safety

The **only** acceptable argument values for this function are those that
were previously produced by calling [`.into_raw_parts()`]. Furthermore,
you may only call this **at most once** on any set of arguments. Using
the same arguments in more than one call to this function will result in
a double- or use-after free error.

Attempting to conjure your own values and pass them into this function
will break the allocator state.

## Examples

```rust
use bitvec::prelude::*;

let bv = bitvec![0, 1, 0, 0, 1];
let (bitptr, len, capa) = bv.into_raw_parts();
let bv2 = unsafe {
  BitVec::from_raw_parts(bitptr, len, capa)
};
assert_eq!(bv2, bits![0, 1, 0, 0, 1]);
```

[`.into_raw_parts()`]: Self::into_raw_parts

```rust
fn from_raw_parts(bitptr: BitPtr<Mut, T, O>, length: usize, capacity: usize) -> Self
```



## bitvec::vec::BitVec::into_boxed_bitslice

*Function*

Converts a bit-vector into a boxed bit-slice.

This may cause a reällocation to drop any excess capacity.

## Original

[`Vec::into_boxed_slice`](alloc::vec::Vec::into_boxed_slice)

## Examples

```rust
use bitvec::prelude::*;

let bv = bitvec![0, 1, 0, 0, 1];
let bb = bv.into_boxed_bitslice();
```

```rust
fn into_boxed_bitslice(self: Self) -> BitBox<T, O>
```



## bitvec::vec::BitVec::into_raw_parts

*Function*

Decomposes a bit-vector into its constituent member fields.

This disarms the destructor. In order to prevent a memory leak, you must
pass **these exact values** back into [`::from_raw_parts()`].

## Original

[`Vec::into_raw_parts`](alloc::vec::Vec::into_raw_parts)

## API Differences

This method is still unstable as of 1.54. It is provided here as a
convenience, under the expectation that the standard-library method will
stabilize as-is.

[`::from_raw_parts()`]: Self::from_raw_parts

```rust
fn into_raw_parts(self: Self) -> (BitPtr<Mut, T, O>, usize, usize)
```



## bitvec::vec::BitVec::push

*Function*

Appends a single bit to the vector.

## Original

[`Vec::push`](alloc::vec::Vec::push)

## Panics

This panics if the push would cause the bit-vector to exceed its maximum
capacity.

## Examples

```rust
use bitvec::prelude::*;

let mut bv = bitvec![0, 0];
bv.push(true);
assert_eq!(bv.as_bitslice(), bits![0, 0, 1]);
```

```rust
fn push(self: & mut Self, value: bool)
```



## bitvec::vec::BitVec::reserve

*Function*

Ensures that the bit-vector has allocation capacity for *at least*
`additional` more bits to be appended to it.

For convenience, this method *guarantees* that the underlying memory for
`self[.. self.len() + additional]` is initialized, and may be safely
accessed directly without requiring use of `.push()` or `.extend()` to
initialize it.

Newly-allocated memory is always initialized to zero. It is still *dead*
until the bit-vector is grown (by `.push()`, `.extend()`, or
`.set_len()`), but direct access will not trigger UB.

## Original

[`Vec::reserve`](alloc::vec::Vec::reserve)

## Panics

This panics if the new capacity exceeds the bit-vector’s maximum.

## Examples

```rust
use bitvec::prelude::*;

let mut bv: BitVec = BitVec::with_capacity(80);
assert!(bv.capacity() >= 80);
bv.reserve(800);
assert!(bv.capacity() >= 800);
```

```rust
fn reserve(self: & mut Self, additional: usize)
```



## bitvec::vec::BitVec::reserve_exact

*Function*

Ensures that the bit-vector has allocation capacity for *at least*
`additional` more bits to be appended to it.

This differs from [`.reserve()`] by requesting that the allocator
provide the minimum capacity necessary, rather than a potentially larger
amount that the allocator may find more convenient.

Remember that this is a *request*: the allocator provides what it
provides, and you cannot rely on the new capacity to be exactly minimal.
You should still prefer `.reserve()`, especially if you expect to append
to the bit-vector in the future.

## Original

[`Vec::reserve_exact`](alloc::vec::Vec::reserve_exact)

## Panics

This panics if the new capacity exceeds the bit-vector’s maximum.

## Examples

```rust
use bitvec::prelude::*;

let mut bv: BitVec = BitVec::with_capacity(80);
assert!(bv.capacity() >= 80);
bv.reserve_exact(800);
assert!(bv.capacity() >= 800);
```

[`.reserve()`]: Self::reserve

```rust
fn reserve_exact(self: & mut Self, additional: usize)
```



## bitvec::vec::BitVec::set_uninitialized

*Function*

Sets the uninitialized bits of a bit-vector to a known value.

This method modifies all bits that are observable in [`.as_raw_slice()`]
but *not* observable in [`.as_bitslice()`] to a known value.
Memory beyond the raw-slice view, but still within the allocation, is
considered fully dead and will never be seen.

This can be used to zero the unused memory so that when viewed as a raw
slice, unused bits have a consistent and predictable value.

## Examples

```rust
use bitvec::prelude::*;

let mut bv = 0b1101_1100u8.view_bits::<Lsb0>().to_bitvec();
assert_eq!(bv.as_raw_slice()[0], 0b1101_1100u8);

bv.truncate(4);
assert_eq!(bv.count_ones(), 2);
assert_eq!(bv.as_raw_slice()[0], 0b1101_1100u8);

bv.set_uninitialized(false);
assert_eq!(bv.as_raw_slice()[0], 0b0000_1100u8);

bv.set_uninitialized(true);
assert_eq!(bv.as_raw_slice()[0], 0b1111_1100u8);
```

[`.as_bitslice()`]: Self::as_bitslice
[`.as_raw_slice()`]: Self::as_raw_slice

```rust
fn set_uninitialized(self: & mut Self, value: bool)
```



## bitvec::vec::BitVec::splice

*Function*

Modifies [`self.drain()`] so that the removed bit-slice is instead
replaced with the contents of another bit-stream.

As with `.drain()`, the specified range is always removed from the
bit-vector even if the splicer is not fully consumed, and the splicer
does not specify how many bits are removed if it leaks.

The replacement source is only consumed when the splicer drops; however,
it may be pulled before then. The replacement source cannot assume that
there will be a delay between creation of the splicer and when it must
begin producing bits.

This copies the `Vec::splice` implementation; see its documentation for
more details about how the replacement should act.

## Original

[`Vec::splice`](alloc::vec::Vec::splice)

## Panics

This panics if `range` departs `0 .. self.len()`.

## Examples

```rust
use bitvec::prelude::*;

let mut bv = bitvec![0, 1, 1];
//                   a  b  c
let mut yank = bv.splice(
  .. 2,
  bits![static 1, 1, 0].iter().by_vals(),
//             d  e  f
);

assert!(!yank.next().unwrap()); // a
assert!(yank.next().unwrap()); // b
drop(yank);
assert_eq!(bv, bits![1, 1, 0, 1]);
//                   d  e  f  c
```

[`self.drain()`]: Self::drain

```rust
fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<T, O, <I as >::IntoIter>
```



## bitvec::vec::BitVec::with_capacity

*Function*

Allocates a new, empty, bit-vector with space for at least `capacity`
bits before reallocating.

## Original

[`Vec::with_capacity`](alloc::vec::Vec::with_capacity)

## Panics

This panics if the requested capacity is longer than what the bit-vector
can represent. See [`BitSlice::MAX_BITS`].

## Examples

```rust
use bitvec::prelude::*;

let mut bv: BitVec = BitVec::with_capacity(128);

assert!(bv.is_empty());
assert!(bv.capacity() >= 128);

for i in 0 .. 128 {
  bv.push(i & 0xC0 == i);
}
assert_eq!(bv.len(), 128);
assert!(bv.capacity() >= 128);

bv.push(false);
assert_eq!(bv.len(), 129);
assert!(bv.capacity() >= 129);
```

[`BitSlice::MAX_BITS`]: crate::slice::BitSlice::MAX_BITS

```rust
fn with_capacity(capacity: usize) -> Self
```




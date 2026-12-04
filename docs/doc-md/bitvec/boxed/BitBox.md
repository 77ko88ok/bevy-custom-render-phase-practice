**bitvec > boxed > BitBox**

# Module: boxed::BitBox

## Contents

**Functions**

- [`fill_uninitialized`](#fill_uninitialized) - Sets the unused bits outside the `BitBox` buffer to a fixed value.
- [`force_align`](#force_align) - Ensures that the allocated buffer has no dead bits between the start of
- [`from_bitslice`](#from_bitslice) - Copies a bit-slice region into a new bit-box allocation.
- [`from_raw`](#from_raw) - Constructs a bit-box from a raw bit-slice pointer.
- [`into_raw`](#into_raw) - Consumes the bit-box, returning a raw bit-slice pointer.
- [`leak`](#leak) - Deliberately leaks the allocated memory, returning an

---

## bitvec::boxed::BitBox::fill_uninitialized

*Function*

Sets the unused bits outside the `BitBox` buffer to a fixed value.

This method modifies all bits that the allocated buffer owns but which
are outside the `self.as_bitslice()` view. `bitvec` guarantees that all
owned bits are initialized to *some* value, but does not guarantee
*which* value. This method can be used to make all such unused bits have
a known value after the call, so that viewing the underlying memory
directly has consistent results.

Note that the crate implementation guarantees that all bits owned by its
handles are stably initialized according to the language and compiler
rules! `bitvec` will never cause UB by using uninitialized memory.

## Examples

```rust
use bitvec::prelude::*;

let bits = 0b1011_0101u8.view_bits::<Msb0>();
let mut bb = BitBox::from_bitslice(&bits[2 .. 6]);
assert_eq!(bb.count_ones(), 3);
// Remember, the two bits on each edge are unspecified, and cannot be
// observed! They must be masked away for the test to be meaningful.
assert_eq!(bb.as_raw_slice()[0] & 0x3C, 0b00_1101_00u8);

bb.fill_uninitialized(false);
assert_eq!(bb.as_raw_slice(), &[0b00_1101_00u8]);

bb.fill_uninitialized(true);
assert_eq!(bb.as_raw_slice(), &[0b11_1101_11u8]);
```

```rust
fn fill_uninitialized(self: & mut Self, value: bool)
```



## bitvec::boxed::BitBox::force_align

*Function*

Ensures that the allocated buffer has no dead bits between the start of
the buffer and the start of the live bit-slice.

This is useful for ensuring a consistent memory layout in bit-boxes
created by cloning an arbitrary bit-slice into the heap. As bit-slices
can begin and end anywhere in memory, the [`::from_bitslice()`] function
does not attempt to normalize them and only does a fast element-wise
copy when creating the bit-box.

The value of dead bits that are in the allocation but not in the live
region are *initialized*, but do not have a *specified* value. After
calling this method, you should use [`.fill_uninitialized()`] to set the
excess bits in the buffer to a fixed value.

## Examples

```rust
use bitvec::prelude::*;

let bits = &0b10_1101_01u8.view_bits::<Msb0>()[2 .. 6];
let mut bb = BitBox::from_bitslice(bits);
// Remember, the two bits on each edge are unspecified, and cannot be
// observed! They must be masked away for the test to be meaningful.
assert_eq!(bb.as_raw_slice()[0] & 0x3C, 0b00_1101_00u8);

bb.force_align();
bb.fill_uninitialized(false);
assert_eq!(bb.as_raw_slice(), &[0b1101_0000u8]);
```

[`::from_bitslice()`]: Self::from_bitslice
[`.fill_uninitialized()`]: Self::fill_uninitialized

```rust
fn force_align(self: & mut Self)
```



## bitvec::boxed::BitBox::from_bitslice

*Function*

Copies a bit-slice region into a new bit-box allocation.

The referent memory is `memcpy`d into the heap, exactly preserving the
original bit-slice’s memory layout and contents. This allows the
function to run as fast as possible, but misaligned source bit-slices
may result in decreased performance or unexpected layout behavior during
use. You can use [`.force_align()`] to ensure that the referent
bit-slice is aligned in memory.

## Notes

Bits in the allocation of the source bit-slice, but outside its own
description of that memory, have an **unspecified**, but initialized,
value. You may not rely on their contents in any way, and you *should*
call [`.force_align()`] and/or [`.fill_uninitialized()`] if you are
going to inspect the underlying memory of the new allocation.

## Examples

```rust
use bitvec::prelude::*;

let data = 0b0101_1011u8;
let bits = data.view_bits::<Msb0>();
let bb = BitBox::from_bitslice(&bits[2 ..]);
assert_eq!(bb, bits[2 ..]);
```

[`.fill_uninitialized()`]: Self::fill_uninitialized
[`.force_align()`]: Self::force_align

```rust
fn from_bitslice(slice: &BitSlice<T, O>) -> Self
```



## bitvec::boxed::BitBox::from_raw

*Function*

Constructs a bit-box from a raw bit-slice pointer.

This converts a `*mut BitSlice` pointer that had previously been
produced by either [`::into_raw()`] or [`::leak()`] and restores the
bit-box containing it.

## Original

[`Box::from_raw`](alloc::boxed::Box::from_raw)

## Safety

You must only call this function on pointers produced by leaking a prior
`BitBox`; you may not modify the value of a pointer returned by
[`::into_raw()`], nor may you conjure pointer values of your own. Doing
so will corrupt the allocator state.

You must only call this function on any given leaked pointer at most
once. Not calling it at all will merely render the allocated memory
unreachable for the duration of the program runtime, a normal (and safe)
memory leak. Calling it once restores ordinary functionality, and
ensures ordinary destruction at or before program termination. However,
calling it more than once on the same pointer will introduce data races,
use-after-free, and/or double-free errors.

## Examples

```rust
use bitvec::prelude::*;

let bb = bitbox![0; 80];
let ptr: *mut BitSlice = BitBox::into_raw(bb);
let bb = unsafe { BitBox::from_raw(ptr) };
// unsafe { BitBox::from_raw(ptr) }; // UAF crash!
```

[`::into_raw()`]: Self::into_raw
[`::leak()`]: Self::leak

```rust
fn from_raw(raw: *mut BitSlice<T, O>) -> Self
```



## bitvec::boxed::BitBox::into_raw

*Function*

Consumes the bit-box, returning a raw bit-slice pointer.

Bit-slice pointers are always correctly encoded and non-null. The
referent region is dereferenceäble *as a `BitSlice` for the remainder of
the program, or until it is first passed to [`::from_raw()`], whichever
comes first. Once the pointer is first passed to `::from_raw()`, all
copies of that pointer become invalid to dereference.

## Original

[`Box::into_raw`](alloc::boxed::Box::into_raw)

## Examples

```rust
use bitvec::prelude::*;

let bb = bitbox![0; 80];
let ptr = BitBox::into_raw(bb);
let bb = unsafe { BitBox::from_raw(ptr) };
```

You **may not** deällocate pointers produced by this function through
any other means.

[`::from_raw()`]: Self::from_raw

```rust
fn into_raw(this: Self) -> *mut BitSlice<T, O>
```



## bitvec::boxed::BitBox::leak

*Function*

Deliberately leaks the allocated memory, returning an
`&'static mut BitSlice` reference.

This differs from [`::into_raw()`] in that the reference is safe to use
and can be tracked by the Rust borrow-checking system. Like the
bit-slice pointer produced by `::into_raw()`, this reference can be
un-leaked by passing it into [`::from_raw()`] to reclaim the memory.

## Original

[`Box::leak`](alloc::boxed::Box::leak)

## Examples

```rust
use bitvec::prelude::*;

let bb = bitbox![0; 80];
let static_ref: &'static mut BitSlice = BitBox::leak(bb);

static_ref.set(0, true);
assert!(static_ref[0]);
let _ = unsafe {
  BitBox::from_raw(static_ref)
};
```

[`::from_raw()`]: Self::from_raw
[`::into_raw()`]: Self::into_raw

```rust
fn leak<'a>(this: Self) -> &'a  mut BitSlice<T, O>
```




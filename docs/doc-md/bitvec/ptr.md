**bitvec > ptr**

# Module: ptr

## Contents

**Functions**

- [`bitslice_from_raw_parts`](#bitslice_from_raw_parts) - # Bit-Slice Pointer Construction
- [`bitslice_from_raw_parts_mut`](#bitslice_from_raw_parts_mut) - # Bit-Slice Pointer Construction
- [`copy`](#copy) - # Bit-wise `memcpy`
- [`copy_nonoverlapping`](#copy_nonoverlapping) - # Bit-wise `memcpy`
- [`drop_in_place`](#drop_in_place) - # Remote Destructor
- [`eq`](#eq) - # Bit-Pointer Equality
- [`hash`](#hash) - # Bit-Pointer Hashing
- [`null`](#null) - # Bit-Pointer Sentinel Value
- [`null_mut`](#null_mut) - # Bit-Pointer Sentinel Value
- [`read`](#read) - # Single-Bit Read
- [`read_unaligned`](#read_unaligned) - # Single-Bit Unaligned Read
- [`read_volatile`](#read_volatile) - # Single-Bit Volatile Read
- [`replace`](#replace) - # Single-Bit Replacement
- [`slice_from_raw_parts`](#slice_from_raw_parts) - # Raw Bit-Slice Pointer Construction
- [`slice_from_raw_parts_mut`](#slice_from_raw_parts_mut) - # Raw Bit-Slice Pointer Construction
- [`swap`](#swap) - # Bit Swap
- [`swap_nonoverlapping`](#swap_nonoverlapping) - # Many-Bit Swap
- [`write`](#write) - # Single-Bit Write
- [`write_bits`](#write_bits) - # Bit-wise `memset`
- [`write_bytes`](#write_bytes) - # Bit-wise `memset`
- [`write_unaligned`](#write_unaligned) - # Single-Bit Unaligned Write
- [`write_volatile`](#write_volatile) - # Single-Bit Volatile Write

---

## bitvec::ptr::bitslice_from_raw_parts

*Function*

# Bit-Slice Pointer Construction

This forms a raw [`BitSlice`] pointer from a bit-pointer and a length.

## Original

[`ptr::slice_from_raw_parts`](core::ptr::slice_from_raw_parts)

## Examples

You will need to construct a `BitPtr` first; these are typically produced by
existing `BitSlice` views, or you can do so manually.

```rust
use bitvec::{
  prelude::*,
  index::BitIdx,
  ptr as bv_ptr,
};

let data = 6u16;
let head = BitIdx::new(1).unwrap();
let ptr = BitPtr::<_, _, Lsb0>::new((&data).into(), head).unwrap();
let slice = bv_ptr::bitslice_from_raw_parts(ptr, 10);
let slice_ref = unsafe { &*slice };
assert_eq!(slice_ref.len(), 10);
assert_eq!(slice_ref, bits![1, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
```

[`BitSlice`]: crate::slice::BitSlice

```rust
fn bitslice_from_raw_parts<T, O>(ptr: BitPtr<Const, T, O>, len: usize) -> *const crate::slice::BitSlice<T, O>
```



## bitvec::ptr::bitslice_from_raw_parts_mut

*Function*

# Bit-Slice Pointer Construction

This forms a raw [`BitSlice`] pointer from a bit-pointer and a length.

## Original

[`ptr::slice_from_raw_parts`](core::ptr::slice_from_raw_parts)

## Examples

You will need to construct a `BitPtr` first; these are typically produced by
existing `BitSlice` views, or you can do so manually.

```rust
use bitvec::{
  prelude::*,
  index::BitIdx,
  ptr as bv_ptr,
};

let mut data = 6u16;
let head = BitIdx::new(1).unwrap();
let ptr = BitPtr::<_, _, Lsb0>::new((&mut data).into(), head).unwrap();
let slice = bv_ptr::bitslice_from_raw_parts_mut(ptr, 10);
let slice_ref = unsafe { &mut *slice };
assert_eq!(slice_ref.len(), 10);
slice_ref.set(2, true);
assert_eq!(slice_ref, bits![1, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
```

[`BitSlice`]: crate::slice::BitSlice

```rust
fn bitslice_from_raw_parts_mut<T, O>(ptr: BitPtr<Mut, T, O>, len: usize) -> *mut crate::slice::BitSlice<T, O>
```



## bitvec::ptr::copy

*Function*

# Bit-wise `memcpy`

This copies bits from a region beginning at `src` into a region beginning at
`dst`, each extending upwards in the address space for `count` bits.

The two regions may overlap.

If the two regions are known to *never* overlap, then [`copy_nonoverlapping`][0]
can be used instead.

## Original

[`ptr::copy`](core::ptr::copy)

## Overlap Definition

`bitvec` defines region overlap only when the bit-pointers used to access them
have the same `O: BitOrder` type parameter. When this parameter differs, the
regions are always assumed to not overlap in real memory, because `bitvec` does
not define the effects of different orderings mapping to the same locations.

## Safety

In addition to the bit-ordering constraints, this inherits the restrictions of
the original `ptr::copy`:

- `src` must be valid to read the next `count` bits out of memory.
- `dst` must be valid to write into the next `count` bits.
- Both `src` and `dst` must satisfy [`BitPtr`]’s non-null, well-aligned,
  requirements.

## Behavior

This reads and writes each bit individually. It is incapable of optimizing its
behavior to perform batched memory accesses that have better awareness of the
underlying memory.

The [`BitSlice::copy_from_bitslice`][1] method *is* able to perform this
optimization. You should always prefer to use `BitSlice` if you are sensitive to
performance.

## Examples

This example performs a simple copy across independent regions. You can see that
it follows the ordering parameter for the source and destination regions as it
walks each bit individually.

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let start = 0b1011u8;
let mut end = 0u16;

let src = BitPtr::<_, _, Lsb0>::from_ref(&start);
let dst = BitPtr::<_, _, Msb0>::from_mut(&mut end);

unsafe {
  bv_ptr::copy(src, dst, 4);
}
assert_eq!(end, 0b1101_0000_0000_0000);
```

This can detect overlapping regions. Note again that overlap only exists when
the ordering parameter is the same! Using bit-pointers that overlap in real
memory with different ordering is not defined, and `bitvec` does not specify any
result.

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut x = 0b1111_0010u8;
let src = BitPtr::<_, _, Lsb0>::from_mut(&mut x);
let dst = unsafe { src.add(2) };

unsafe {
  bv_ptr::copy(src.to_const(), dst, 4);
}

assert_eq!(x, 0b1100_1010);
// bottom nibble  ^^ ^^ moved here
```

[`BitPtr`]: crate::ptr::BitPtr
[0]: crate::ptr::copy_nonoverlapping
[1]: crate::slice::BitSlice::copy_from_bitslice

```rust
fn copy<T1, T2, O1, O2>(src: BitPtr<Const, T1, O1>, dst: BitPtr<Mut, T2, O2>, count: usize)
```



## bitvec::ptr::copy_nonoverlapping

*Function*

# Bit-wise `memcpy`

This copies bits from a region beginning at `src` into a region beginning at
`dst`, each extending upwards in the address space for `count` bits.

The two regions *may not* overlap.

## Original

[`ptr::copy_nonoverlapping`](core::ptr::copy_nonoverlapping)

## Overlap Definition

The two regions may be in the same provenance as long as they have no common
bits. `bitvec` only defines the possibility of overlap when the `O1` and `O2`
bit-ordering parameters are the same; if they are different, then it considers
the regions to not overlap, and does not attempt to detect real-memory
collisions.

## Safety

In addition to the bit-ordering constraints, this inherits the restrictions of
the original `ptr::copy_nonoverlapping`:

- `src` must be valid to read the next `count` bits out of memory.
- `dst` must be valid to write into the next `count` bits.
- Both `src` and `dst` must satisfy [`BitPtr`]’s non-null, well-aligned,
  requirements.

## Behavior

This reads and writes each bit individually. It is incapable of optimizing its
behavior to perform batched memory accesses that have better awareness of the
underlying memory.

The [`BitSlice::copy_from_bitslice`][1] method *is* able to perform this
optimization, and tolerates overlap. You should always prefer to use `BitSlice`
if you are sensitive to performance.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let start = 0b1011u8;
let mut end = 0u16;

let src = BitPtr::<_, _, Lsb0>::from_ref(&start);
let dst = BitPtr::<_, _, Msb0>::from_mut(&mut end);

unsafe {
  bv_ptr::copy_nonoverlapping(src, dst, 4);
}
assert_eq!(end, 0b1101_0000_0000_0000);
```

[1]: crate::slice::BitSlice::copy_from_bitslice
[`BitPtr`]: crate::ptr::BitPtr

```rust
fn copy_nonoverlapping<T1, T2, O1, O2>(src: BitPtr<Const, T1, O1>, dst: BitPtr<Mut, T2, O2>, count: usize)
```



## bitvec::ptr::drop_in_place

*Function*

# Remote Destructor

`BitPtr` only points to indestructible types. This has no effect, and is only
present for symbol compatibility. You should not have been calling it on your
integers or `bool`s anyway!

## Original

[`ptr::drop_in_place`](core::ptr::drop_in_place)

```rust
fn drop_in_place<T, O>(_: BitPtr<Mut, T, O>)
```



## bitvec::ptr::eq

*Function*

# Bit-Pointer Equality

This compares two bit-pointers for equality by their address value, not by the
value of their referent bit. This does not dereference either.

## Original

[`ptr::eq`](core::ptr::eq)

## API Differences

The two bit-pointers can differ in their storage type parameters. `bitvec`
defines pointer equality only between pointers with the same underlying
[`BitStore::Mem`][0] element type. Numerically-equal bit-pointers with different
integer types *will not* compare equal, though this function will compile and
accept them.

This cannot compare encoded span poiters. `*const BitSlice` can be used in the
standard-library `ptr::eq`, and does not need an override.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;
use core::cell::Cell;

let data = 0u16;
let bare_ptr = BitPtr::<_, _, Lsb0>::from_ref(&data);
let cell_ptr = bare_ptr.cast::<Cell<u16>>();

assert!(bv_ptr::eq(bare_ptr, cell_ptr));

let byte_ptr = bare_ptr.cast::<u8>();
assert!(!bv_ptr::eq(bare_ptr, byte_ptr));
```

[0]: crate::store::BitStore::Mem

```rust
fn eq<T1, T2, O>(this: BitPtr<Const, T1, O>, that: BitPtr<Const, T2, O>) -> bool
```



## bitvec::ptr::hash

*Function*

# Bit-Pointer Hashing

This hashes a bit-pointer by the value of its components, rather than its
referent bit. It does not dereference the pointer.

This can be used to ensure that you are hashing the bit-pointer’s address value,
though, as always, hashing an address rather than a data value is likely unwise.

## Original

[`ptr::hash`](core::ptr::hash)

```rust
fn hash<T, O, S>(ptr: BitPtr<Const, T, O>, into: & mut S)
```



## bitvec::ptr::null

*Function*

# Bit-Pointer Sentinel Value

`BitPtr` does not permit actual null pointers. Instead, it uses the canonical
dangling address as a sentinel for uninitialized, useless, locations.

You should use `Option<BitPtr>` if you need to track nullability.

## Original

[`ptr::null`](core::ptr::null)

```rust
fn null<T, O>() -> BitPtr<Const, T, O>
```



## bitvec::ptr::null_mut

*Function*

# Bit-Pointer Sentinel Value

`BitPtr` does not permit actual null pointers. Instead, it uses the canonical
dangling address as a sentinel for uninitialized, useless, locations.

You should use `Option<BitPtr>` if you need to track nullability.

## Original

[`ptr::null_mut`](core::ptr::null_mut)

```rust
fn null_mut<T, O>() -> BitPtr<Mut, T, O>
```



## bitvec::ptr::read

*Function*

# Single-Bit Read

This reads the bit out of `src` directly.

## Original

[`ptr::read`](core::ptr::read)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::read`’s requirements:

- `src` must be valid to read.
- `src` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.
- `src` must point to an initialized value of `T`.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let data = 128u8;
let ptr = BitPtr::<_, _, Msb0>::from_ref(&data);
assert!(unsafe { bv_ptr::read(ptr) });
```

```rust
fn read<T, O>(src: BitPtr<Const, T, O>) -> bool
```



## bitvec::ptr::read_unaligned

*Function*

# Single-Bit Unaligned Read

This reads the bit out of `src` directly. It uses compiler intrinsics to
tolerate an unaligned `T` address. However, because `BitPtr` has a type
invariant that addresses are always well-aligned (and non-null), this has no
benefit or purpose.

## Original

[`ptr::read_unaligned`](core::ptr::read_unaligned)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::read_unaligned`’s requirements:

- `src` must be valid to read.
- `src` must point to an initialized value of `T`.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;


let data = 128u8;
let ptr = BitPtr::<_, _, Msb0>::from_ref(&data);
assert!(unsafe { bv_ptr::read_unaligned(ptr) });
```

```rust
fn read_unaligned<T, O>(src: BitPtr<Const, T, O>) -> bool
```



## bitvec::ptr::read_volatile

*Function*

# Single-Bit Volatile Read

This reads the bit out of `src` directly, using a volatile I/O intrinsic to
prevent compiler reördering or removal.

You should not use `bitvec` to perform any volatile I/O operations. You should
instead do volatile I/O work on integer values directly, or use a crate like
[`voladdress`][0] to perform I/O transactions, and use `bitvec` only on stack
locals that have no additional memory semantics.

## Original

[`ptr::read_volatile`](core::ptr::read_volatile)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::read_volatile`’s requirements:

- `src` must be valid to read.
- `src` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.
- `src` must point to an initialized value of `T`.

Remember that volatile accesses are ordinary loads that the compiler cannot
remove or reörder! They are *not* an atomic synchronizer.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let data = 128u8;
let ptr = BitPtr::<_, _, Msb0>::from_ref(&data);
assert!(unsafe { bv_ptr::read_volatile(ptr) });
```

[0]: https://docs.rs/voladdress/latest/voladdress

```rust
fn read_volatile<T, O>(src: BitPtr<Const, T, O>) -> bool
```



## bitvec::ptr::replace

*Function*

# Single-Bit Replacement

This writes a new value into a location, and returns the bit-value previously
stored there. It is semantically and behaviorally equivalent to
[`BitRef::replace`][0], except that it works on bit-pointer structures rather
than proxy references. Prefer to use a proxy reference or
[`BitSlice::replace`][1] instead.

## Original

[`ptr::replace`](core::ptr::replace)

## Safety

This has the same safety requirements as [`ptr::read`][2] and [`ptr::write`][3],
as it is required to use them in its implementation.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 4u8;
let ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
assert!(unsafe {
  bv_ptr::replace(ptr.add(2), false)
});
assert_eq!(data, 0);
```

[0]: crate::ptr::BitRef::replace
[1]: crate::slice::BitSlice::replace
[2]: crate::ptr::read
[3]: crate::ptr::write

```rust
fn replace<T, O>(dst: BitPtr<Mut, T, O>, src: bool) -> bool
```



## bitvec::ptr::slice_from_raw_parts

*Function*

# Raw Bit-Slice Pointer Construction

This is an alias for [`bitslice_from_raw_parts`][0], renamed for symbol
compatibility. See its documentation instead.

## Original

[`ptr::slice_from_raw_parts`](core::ptr::slice_from_raw_parts)

[0]: crate::ptr::bitslice_from_raw_parts

```rust
fn slice_from_raw_parts<T, O>(ptr: BitPtr<Const, T, O>, len: usize) -> *const crate::slice::BitSlice<T, O>
```



## bitvec::ptr::slice_from_raw_parts_mut

*Function*

# Raw Bit-Slice Pointer Construction

This is an alias for [`bitslice_from_raw_parts_mut`][0], renamed for symbol
compatibility. See its documentation instead.

## Original

[`ptr::slice_from_raw_parts_mut`](core::ptr::slice_from_raw_parts_mut)

[0]: crate::ptr::bitslice_from_raw_parts_mut

```rust
fn slice_from_raw_parts_mut<T, O>(ptr: BitPtr<Mut, T, O>, len: usize) -> *mut crate::slice::BitSlice<T, O>
```



## bitvec::ptr::swap

*Function*

# Bit Swap

This exchanges the bit-values in two locations. It is semantically and
behaviorally equivalent to [`BitRef::swap`][0], except that it works on
bit-pointer structures rather than proxy references. Prefer to use a proxy
reference or [`BitSlice::swap`][1] instead.

## Original

[`ptr::swap`](core::ptr::swap)

## Safety

This has the same safety requirements as [`ptr::read`][2] and [`ptr::write`][3],
as it is required to use them in its implementation.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 2u8;
let x = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
let y = unsafe { x.add(1) };

unsafe { bv_ptr::swap(x, y); }
assert_eq!(data, 1);
```

[0]: crate::ptr::BitRef::swap
[1]: crate::slice::BitSlice::swap
[2]: crate::ptr::read
[3]: crate::ptr::write

```rust
fn swap<T1, T2, O1, O2>(one: BitPtr<Mut, T1, O1>, two: BitPtr<Mut, T2, O2>)
```



## bitvec::ptr::swap_nonoverlapping

*Function*

# Many-Bit Swap

Exchanges the contents of two regions, which cannot overlap.

## Original

[`ptr::swap_nonoverlapping`](core::ptr::swap_nonoverlapping)

## Safety

Both `one` and `two` must be:

- correct `BitPtr` instances (well-aligned, non-null)
- valid to read and write for the next `count` bits

Additionally, the ranges `one .. one + count` and `two .. two + count` must be
entirely disjoint. They can be adjacent, but no bit can be in both.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut x = [0u8; 2];
let mut y = !0u16;
let x_ptr = BitPtr::<_, _, Msb0>::from_slice_mut(&mut x);
let y_ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut y);

unsafe {
  bv_ptr::swap_nonoverlapping(x_ptr, y_ptr, 12);
}
assert_eq!(x, [!0, 0xF0]);
assert_eq!(y, 0xF0_00);
```

```rust
fn swap_nonoverlapping<T1, T2, O1, O2>(one: BitPtr<Mut, T1, O1>, two: BitPtr<Mut, T2, O2>, count: usize)
```



## bitvec::ptr::write

*Function*

# Single-Bit Write

This writes a bit into `dst` directly.

## Original

[`ptr::write`](core::ptr::write)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::write`’s requirements:

- `dst` must be valid to write
- `dst` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.

Additionally, `dst` must point to an initialized value of `T`. Integers cannot
be initialized one bit at a time.

## Behavior

This is required to perform a read/modify/write cycle on the memory location.
LLVM *may or may not* emit a bit-write instruction on targets that have them in
the ISA, but this is not specified in any way.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 0u8;
let ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
unsafe { bv_ptr::write(ptr.add(2), true); }
assert_eq!(data, 4);
```

```rust
fn write<T, O>(dst: BitPtr<Mut, T, O>, value: bool)
```



## bitvec::ptr::write_bits

*Function*

# Bit-wise `memset`

This fills a region of memory with a bit value. It is equivalent to using
`memset` with only `!0` or `0`, masked appropriately for the region edges.

## Original

[`ptr::write_bytes`](core::ptr::write_bytes)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::write_bytes`’ requirements:

- `dst` must be valid to write
- `dst` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.

Additionally, `dst` must point to an initialized value of `T`. Integers cannot
be initialized one bit at a time.

## Behavior

This function does not specify an implementation. You should assume the worst
case (`O(n)` read/modify/write of each bit). The [`BitSlice::fill`][0] method
will have equal or better performance.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 0u8;
let ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
unsafe {
  bv_ptr::write_bits(ptr.add(1), true, 5);
}
assert_eq!(data, 0b0011_1110);
```

[0]: crate::slice::BitSlice::fill

```rust
fn write_bits<T, O>(dst: BitPtr<Mut, T, O>, value: bool, count: usize)
```



## bitvec::ptr::write_bytes

*Function*

# Bit-wise `memset`

This is an alias for [`write_bits`][0], renamed for symbol compatibility. See
its documentation instead.

## Original

[`ptr::write_bytes`](core::ptr::write_bytes)

[0]: crate::ptr::write_bits

```rust
fn write_bytes<T, O>(dst: BitPtr<Mut, T, O>, value: bool, count: usize)
```



## bitvec::ptr::write_unaligned

*Function*

# Single-Bit Unaligned Write

This writes a bit into `dst` directly. It uses compiler intrinsics to tolerate
an unaligned `T` address. However, because `BitPtr` has a type invariant that
addresses are always well-aligned (and non-null), this has no benefit or
purpose.

## Original

[`ptr::write_unaligned](core::ptr::write_unaligned)

## Safety

- `dst` must be valid to write
- `dst` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.

Additionally, `dst` must point to an initialized value of `T`. Integers cannot
be initialized one bit at a time.

## Behavior

This is required to perform a read/modify/write cycle on the memory location.
LLVM *may or may not* emit a bit-write instruction on targets that have them in
the ISA, but this is not specified in any way.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 0u8;
let ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
unsafe { bv_ptr::write_unaligned(ptr.add(2), true); }
assert_eq!(data, 4);
```

```rust
fn write_unaligned<T, O>(dst: BitPtr<Mut, T, O>, value: bool)
```



## bitvec::ptr::write_volatile

*Function*

# Single-Bit Volatile Write

This writes a bit into `dst` directly, using a volatile I/O intrinsic to
prevent compiler reördering or removal.

You should not use `bitvec` to perform any volatile I/O operations. You should
instead do volatile I/O work on integer values directly, or use a crate like
[`voladdress`][0] to perform I/O transactions, and use `bitvec` only on stack
locals that have no additional memory semantics.

## Original

[`ptr::write_volatile](core::ptr::write_volatile)

## Safety

Because this performs a dereference of memory, it inherits the original
`ptr::write_volatile`’s requirements:

- `dst` must be valid to write
- `dst` must be properly aligned. This is an invariant of the `BitPtr` type as
  well as of the memory access.

Additionally, `dst` must point to an initialized value of `T`. Integers cannot
be initialized one bit at a time.

## Behavior

This is required to perform a read/modify/write cycle on the memory location.
LLVM *may or may not* emit a bit-write instruction on targets that have them in
the ISA, but this is not specified in any way.

## Examples

```rust
use bitvec::prelude::*;
use bitvec::ptr as bv_ptr;

let mut data = 0u8;
let ptr = BitPtr::<_, _, Lsb0>::from_mut(&mut data);
unsafe { bv_ptr::write_volatile(ptr.add(2), true); }
assert_eq!(data, 4);
```

[0]: https://docs.rs/voladdress/latest/voladdress

```rust
fn write_volatile<T, O>(dst: BitPtr<Mut, T, O>, value: bool)
```




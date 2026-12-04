**bitvec > ptr > single > BitPtr**

# Module: ptr::single::BitPtr

## Contents

**Functions**

- [`add`](#add) - Adjusts a bit-pointer upwards in memory. This is equivalent to
- [`copy_from`](#copy_from) - Copies `count` bits from the region starting at `src` to the region
- [`from_mut`](#from_mut) - Constructs a mutable `BitPtr` to the zeroth bit in a single element.
- [`from_ref`](#from_ref) - Constructs a `BitPtr` to the zeroth bit in a single element.
- [`from_slice`](#from_slice) - Constructs a `BitPtr` to the zeroth bit in the zeroth element of a
- [`from_slice_mut`](#from_slice_mut) - Constructs a mutable `BitPtr` to the zeroth bit in the zeroth element of
- [`offset`](#offset) - Creates a new bit-pointer at a specified offset from the original.
- [`raw_parts`](#raw_parts) - Decomposes a bit-pointer into its element address and bit index.
- [`wrapping_add`](#wrapping_add) - Adjusts a bit-pointer upwards in memory, using wrapping semantics. This
- [`wrapping_offset`](#wrapping_offset) - Creates a new bit-pointer at a specified offset from the original.

---

## bitvec::ptr::single::BitPtr::add

*Function*

Adjusts a bit-pointer upwards in memory. This is equivalent to
`.offset(count as isize)`.

`count` is in units of bits.

## Original

[`pointer::add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.add)

## Safety

See [`.offset()`](Self::offset).

```rust
fn add(self: Self, count: usize) -> Self
```



## bitvec::ptr::single::BitPtr::copy_from

*Function*

Copies `count` bits from the region starting at `src` to the region
starting at `self`.

The regions are free to overlap; the implementation will detect overlap
and correctly avoid it.

Note: this has the *opposite* argument order from [`ptr::copy`]: `self`
is the destination, not the source.

## Original

[`pointer::copy_from`](https://doc.rust-lang.org/std/primitive.pointer.html#method.copy_from)

## Safety

See [`ptr::copy`].

[`ptr::copy`]: crate::ptr::copy

```rust
fn copy_from<T2, O2>(self: Self, src: BitPtr<Const, T2, O2>, count: usize)
```



## bitvec::ptr::single::BitPtr::from_mut

*Function*

Constructs a mutable `BitPtr` to the zeroth bit in a single element.

```rust
fn from_mut(elem: & mut T) -> Self
```



## bitvec::ptr::single::BitPtr::from_ref

*Function*

Constructs a `BitPtr` to the zeroth bit in a single element.

```rust
fn from_ref(elem: &T) -> Self
```



## bitvec::ptr::single::BitPtr::from_slice

*Function*

Constructs a `BitPtr` to the zeroth bit in the zeroth element of a
slice.

This method is distinct from `Self::from_ref(&elem[0])`, because it
ensures that the returned bit-pointer has provenance over the entire
slice. Indexing within a slice narrows the provenance range, and makes
departure from the subslice, *even within the original slice*, illegal.

```rust
fn from_slice(slice: &[T]) -> Self
```



## bitvec::ptr::single::BitPtr::from_slice_mut

*Function*

Constructs a mutable `BitPtr` to the zeroth bit in the zeroth element of
a slice.

This method is distinct from `Self::from_mut(&mut elem[0])`, because it
ensures that the returned bit-pointer has provenance over the entire
slice. Indexing within a slice narrows the provenance range, and makes
departure from the subslice, *even within the original slice*, illegal.

```rust
fn from_slice_mut(slice: & mut [T]) -> Self
```



## bitvec::ptr::single::BitPtr::offset

*Function*

Creates a new bit-pointer at a specified offset from the original.

`count` is in units of bits.

## Original

[`pointer::offset`](https://doc.rust-lang.org/std/primitive.pointer.html#method.offset)

## Safety

`BitPtr` is implemented with Rust raw pointers internally, and is
subject to all of Rust’s rules about provenance and permission tracking.
You must abide by the safety rules established in the original method,
to which this internally delegates.

Additionally, `bitvec` imposes its own rules: while Rust cannot observe
provenance beyond an element or byte level, `bitvec` demands that
`&mut BitSlice` have exclusive view over all bits it observes. You must
not produce a bit-pointer that departs a `BitSlice` region and intrudes
on any `&mut BitSlice`’s handle, and you must not produce a
write-capable bit-pointer that intrudes on a `&BitSlice` handle that
expects its contents to be immutable.

Note that it is illegal to *construct* a bit-pointer that invalidates
any of these rules. If you wish to defer safety-checking to the point of
dereferencing, and allow the temporary construction *but not*
*dereference* of illegal `BitPtr`s, use [`.wrapping_offset()`] instead.

## Examples

```rust
use bitvec::prelude::*;

let data = 5u8;
let ptr = BitPtr::<_, _, Lsb0>::from_ref(&data);
unsafe {
  assert!(ptr.read());
  assert!(!ptr.offset(1).read());
  assert!(ptr.offset(2).read());
}
```

[`.wrapping_offset()`]: Self::wrapping_offset

```rust
fn offset(self: Self, count: isize) -> Self
```



## bitvec::ptr::single::BitPtr::raw_parts

*Function*

Decomposes a bit-pointer into its element address and bit index.

## Parameters

- `self`

## Returns

- `.0`: The memory address in which the referent bit is located.
- `.1`: The index of the referent bit in `*.0` according to the `O` type
  parameter.

```rust
fn raw_parts(self: Self) -> (Address<M, T>, BitIdx<<T as >::Mem>)
```



## bitvec::ptr::single::BitPtr::wrapping_add

*Function*

Adjusts a bit-pointer upwards in memory, using wrapping semantics. This
is equivalent to `.wrapping_offset(count as isize)`.

`count` is in units of bits.

## Original

[`pointer::wrapping_add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.wrapping_add)

## Safety

See [`.wrapping_offset()`](Self::wrapping_offset).

```rust
fn wrapping_add(self: Self, count: usize) -> Self
```



## bitvec::ptr::single::BitPtr::wrapping_offset

*Function*

Creates a new bit-pointer at a specified offset from the original.

`count` is in units of bits.

## Original

[`pointer::wrapping_offset`](https://doc.rust-lang.org/std/primitive.pointer.html#method.wrapping_offset)

## API Differences

`bitvec` makes it explicitly illegal to wrap a pointer around the high
end of the address space, because it is incapable of representing a null
pointer.

However, `<*T>::wrapping_offset` has additional properties as a result
of its tolerance for wrapping the address space: it tolerates departing
a provenance region, and is not unsafe to use to *create* a bit-pointer
that is outside the bounds of its original provenance.

## Safety

This function is safe to use because the bit-pointers it creates defer
their provenance checks until the point of dereference. As such, you
can safely use this to perform arbitrary pointer arithmetic that Rust
considers illegal in ordinary arithmetic, as long as you do not
dereference the bit-pointer until it has been brought in bounds of the
originating provenance region.

This means that, to the Rust rule engine,
`let z = x.wrapping_add(y as usize).wrapping_sub(x as usize);` is not
equivalent to `y`, but `z` is safe to construct, and
`z.wrapping_add(x as usize).wrapping_sub(y as usize)` produces a
bit-pointer that *is* equivalent to `x`.

See the documentation of the original method for more details about
provenance regions, and the distinctions that the optimizer makes about
them.

## Examples

```rust
use bitvec::prelude::*;

let data = 0u32;
let mut ptr = BitPtr::<_, _, Lsb0>::from_ref(&data);
let end = ptr.wrapping_offset(32);
while ptr < end {
  # #[cfg(feature = "std")] {
  println!("{}", unsafe { ptr.read() });
  # }
  ptr = ptr.wrapping_offset(3);
}
```

```rust
fn wrapping_offset(self: Self, count: isize) -> Self
```




**zerocopy > split_at**

# Module: split_at

## Contents

**Structs**

- [`Split`](#split) - A `T` that has been split into two possibly-overlapping parts.

**Traits**

- [`SplitAt`](#splitat) - Types that can be split in two.

---

## zerocopy::split_at::Split

*Struct*

A `T` that has been split into two possibly-overlapping parts.

For some dynamically sized types, the padding that appears after the
trailing slice field [is a dynamic function of the trailing slice
length](KnownLayout#slice-dst-layout). If `T` is split at a length that
requires trailing padding, the trailing padding of the left part of the
split `T` will overlap the right part. If `T` is a mutable reference or
permits interior mutation, you must ensure that the left and right parts do
not overlap. Use [`Self::via_into_bytes`] or
[`Self::via_no_dynamic_padding`] to establish this without a runtime check,
or [`Self::via_runtime_check`] to check a particular split. Shared references
to an [`Immutable`] type may overlap; use [`Self::via_immutable`] in that
case.

**Generic Parameters:**
- T

**Methods:**

- `fn via_immutable(self: Self) -> (&'a T, &'a [<T as >::Elem])` - Produces the split parts of `self`, using [`Immutable`] to ensure that
- `fn via_into_bytes(self: Self) -> (&'a T, &'a [<T as >::Elem])` - Produces the split parts of `self`, using [`IntoBytes`] to ensure that
- `fn via_no_dynamic_padding(self: Self) -> (&'a T, &'a [<T as >::Elem])` - Produces the split parts of `self` using a compile-time assertion to
- `fn via_runtime_check(self: Self) -> Result<(&'a T, &'a [<T as >::Elem]), Self>` - Produces the split parts of `self`, using a dynamic check to ensure that
- `fn via_unchecked(self: Self) -> (&'a T, &'a [<T as >::Elem])` - Unsafely produces the split parts of `self`.
- `fn via_into_bytes(self: Self) -> (&'a  mut T, &'a  mut [<T as >::Elem])` - Produces the split parts of `self`, using [`IntoBytes`] to ensure that
- `fn via_no_dynamic_padding(self: Self) -> (&'a  mut T, &'a  mut [<T as >::Elem])` - Produces the split parts of `self` using a compile-time assertion to
- `fn via_runtime_check(self: Self) -> Result<(&'a  mut T, &'a  mut [<T as >::Elem]), Self>` - Produces the split parts of `self`, using a dynamic check to ensure that
- `fn via_unchecked(self: Self) -> (&'a  mut T, &'a  mut [<T as >::Elem])` - Unsafely produces the split parts of `self`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zerocopy::split_at::SplitAt

*Trait*

Types that can be split in two.

This trait generalizes Rust's existing support for splitting slices to
support slices and slice-based dynamically-sized types ("slice DSTs").

For a `repr(C, packed)` or `repr(C, packed(N))` struct, the derive wraps
the trailing field's [`Elem`](Self::Elem) in [`Unalign`]. The returned
slice can therefore be accessed even when packing misaligns the original
elements. Each packed struct in the trailing-field chain adds one wrapper;
unpacked structs and [`ManuallyDrop`] forward their trailing type's `Elem`.

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(SplitAt)]`][derive]; e.g.:

```
# use zerocopy_derive::{SplitAt, KnownLayout};
#[derive(SplitAt, KnownLayout)]
#[repr(C)]
struct MyStruct<T: ?Sized> {
# /*
    ...,
# */
    // `SplitAt` types must have at least one field.
    field: T,
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `SplitAt`.

A packed struct exposes its trailing elements through `Unalign`:

```
use zerocopy::{FromBytes, SplitAt, Unalign};
# use zerocopy_derive::*;

#[derive(FromBytes, IntoBytes, KnownLayout, SplitAt)]
#[repr(C, packed)]
struct Packet {
    tag: u8,
    words: [u16],
}

let mut bytes = [0u8; 5];
let packet = Packet::mut_from_bytes(&mut bytes[..]).unwrap();
let (left, right): (&mut Packet, &mut [Unalign<u16>]) =
    packet.split_at_mut(1).unwrap().via_into_bytes();
left.tag = 1;
right[0] = Unalign::new(0x0202);
assert_eq!(bytes, [1, 0, 0, 2, 2]);
```

# Safety

This trait does not convey any safety guarantees to code outside this crate.

You must not rely on the `#[doc(hidden)]` internals of `SplitAt`. Future
releases of zerocopy may make backwards-breaking changes to these items,
including changes that only affect soundness, which may cause code which
uses those items to silently become unsound.

[derive]: zerocopy_derive::SplitAt

**Methods:**

- `Elem`: The element type exposed by the split's returned slice.
- `split_at_unchecked`: Unsafely splits `self` in two.
- `split_at`: Attempts to split `self` in two.
- `split_at_mut_unchecked`: Unsafely splits `self` in two.
- `split_at_mut`: Attempts to split `self` in two.




**zerocopy > byte_slice**

# Module: byte_slice

## Contents

**Traits**

- [`ByteSlice`](#byteslice) - A mutable or immutable reference to a byte slice.
- [`ByteSliceMut`](#byteslicemut) - A mutable reference to a byte slice.
- [`CloneableByteSlice`](#cloneablebyteslice) - A [`ByteSlice`] which can be cloned without violating dereference stability.
- [`CopyableByteSlice`](#copyablebyteslice) - A [`ByteSlice`] which can be copied without violating dereference stability.
- [`IntoByteSlice`](#intobyteslice) - A [`ByteSlice`] that conveys no ownership, and so can be converted into a
- [`IntoByteSliceMut`](#intobyteslicemut) - A [`ByteSliceMut`] that conveys no ownership, and so can be converted into a
- [`SplitByteSlice`](#splitbyteslice) - A [`ByteSlice`] that can be split in two.
- [`SplitByteSliceMut`](#splitbyteslicemut) - A shorthand for [`SplitByteSlice`] and [`ByteSliceMut`].

---

## zerocopy::byte_slice::ByteSlice

*Trait*

A mutable or immutable reference to a byte slice.

`ByteSlice` abstracts over the mutability of a byte slice reference, and is
implemented for various special reference types such as
[`Ref<[u8]>`](core::cell::Ref) and [`RefMut<[u8]>`](core::cell::RefMut).

# Safety

Implementations of `ByteSlice` must promise that their implementations of
[`Deref`] and [`DerefMut`] are "stable". In particular, given `B: ByteSlice`
and `b: B`, two calls, each to either `b.deref()` or `b.deref_mut()`, must
return a byte slice with the same address and length. This must hold even if
the two calls are separated by an arbitrary sequence of calls to methods on
`ByteSlice`, [`ByteSliceMut`], [`IntoByteSlice`], or [`IntoByteSliceMut`],
or on their super-traits. This does *not* need to hold if the two calls are
separated by any method calls, field accesses, or field modifications *other
than* those from these traits.

Note that this also implies that, given `b: B`, the address and length
cannot be modified via objects other than `b`, either on the same thread or
on another thread.



## zerocopy::byte_slice::ByteSliceMut

*Trait*

A mutable reference to a byte slice.

`ByteSliceMut` abstracts over various ways of storing a mutable reference to
a byte slice, and is implemented for various special reference types such as
`RefMut<[u8]>`.

`ByteSliceMut` is a shorthand for [`ByteSlice`] and [`DerefMut`].



## zerocopy::byte_slice::CloneableByteSlice

*Trait*

A [`ByteSlice`] which can be cloned without violating dereference stability.

# Safety

If `B: CloneableByteSlice`, then the dereference stability properties
required by [`ByteSlice`] (see that trait's safety documentation) do not
only hold regarding two calls to `b.deref()` or `b.deref_mut()`, but also
hold regarding `c.deref()` or `c.deref_mut()`, where `c` is produced by
`b.clone()`, `b.clone().clone()`, etc.



## zerocopy::byte_slice::CopyableByteSlice

*Trait*

A [`ByteSlice`] which can be copied without violating dereference stability.

# Safety

If `B: CopyableByteSlice`, then the dereference stability properties
required by [`ByteSlice`] (see that trait's safety documentation) do not
only hold regarding two calls to `b.deref()` or `b.deref_mut()`, but also
hold regarding `c.deref()` or `c.deref_mut()`, where `c` is produced by
copying `b`.



## zerocopy::byte_slice::IntoByteSlice

*Trait*

A [`ByteSlice`] that conveys no ownership, and so can be converted into a
byte slice.

Some `ByteSlice` types (notably, the standard library's [`Ref`] type) convey
ownership, and so they cannot soundly be moved by-value into a byte slice
type (`&[u8]`). Some methods in this crate's API (such as [`Ref::into_ref`])
are only compatible with `ByteSlice` types without these ownership
semantics.

[`Ref`]: core::cell::Ref

**Methods:**

- `into_byte_slice`: Coverts `self` into a `&[u8]`.



## zerocopy::byte_slice::IntoByteSliceMut

*Trait*

A [`ByteSliceMut`] that conveys no ownership, and so can be converted into a
mutable byte slice.

Some `ByteSliceMut` types (notably, the standard library's [`RefMut`] type)
convey ownership, and so they cannot soundly be moved by-value into a byte
slice type (`&mut [u8]`). Some methods in this crate's API (such as
[`Ref::into_mut`]) are only compatible with `ByteSliceMut` types without
these ownership semantics.

[`RefMut`]: core::cell::RefMut

**Methods:**

- `into_byte_slice_mut`: Coverts `self` into a `&mut [u8]`.



## zerocopy::byte_slice::SplitByteSlice

*Trait*

A [`ByteSlice`] that can be split in two.

# Safety

Unsafe code may depend for its soundness on the assumption that `split_at`
and `split_at_unchecked` are implemented correctly. In particular, given `B:
SplitByteSlice` and `b: B`, if `b.deref()` returns a byte slice with address
`addr` and length `len`, then if `split <= len`, both of these
invocations:
- `b.split_at(split)`
- `b.split_at_unchecked(split)`

...will return `(first, second)` such that:
- `first`'s address is `addr` and its length is `split`
- `second`'s address is `addr + split` and its length is `len - split`

**Methods:**

- `split_at`: Attempts to split `self` at the midpoint.
- `split_at_unchecked`: Splits the slice at the midpoint, possibly omitting bounds checks.



## zerocopy::byte_slice::SplitByteSliceMut

*Trait*

A shorthand for [`SplitByteSlice`] and [`ByteSliceMut`].




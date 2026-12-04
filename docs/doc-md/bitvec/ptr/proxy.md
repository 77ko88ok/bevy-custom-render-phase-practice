**bitvec > ptr > proxy**

# Module: ptr::proxy

## Contents

**Structs**

- [`BitRef`](#bitref) - # Proxy Bit-Reference

---

## bitvec::ptr::proxy::BitRef

*Struct*

# Proxy Bit-Reference

This structure simulates `&/mut bool` within `BitSlice` regions. It is analogous
to the C++ type [`std::bitset<N>::reference`][0].

This type wraps a [`BitPtr`] and caches a `bool` in one of the remaining padding
bytes. It is then able to freely give out references to its cached `bool`, and
commits the cached value back to the proxied location when dropped.

## Original

This is semantically equivalent to `&'a bool` or `&'a mut bool`.

## Quirks

Because this type has both a lifetime and a destructor, it can introduce an
uncommon syntax error condition in Rust. When an expression that produces this
type is in the final expression of a block, including if that expression is used
as a condition in a `match`, `if let`, or `if`, then the compiler will attempt
to extend the drop scope of this type to the outside of the block. This causes a
lifetime mismatch error if the source region from which this proxy is produced
begins its lifetime inside the block.

If you get a compiler error that this type causes something to be dropped while
borrowed, you can end the borrow by putting any expression-ending syntax element
after the offending expression that produces this type, including a semicolon or
an item definition.

## Examples

```rust
use bitvec::prelude::*;

let bits = bits![mut 0; 2];

let (left, right) = bits.split_at_mut(1);
let mut first = left.get_mut(0).unwrap();
let second = right.get_mut(0).unwrap();

// Writing through a dereference requires a `mut` binding.
*first = true;
// Writing through the explicit method call does not.
second.commit(true);

drop(first); // It’s not a reference, so NLL does not apply!
assert_eq!(bits, bits![1; 2]);
```

[0]: https://en.cppreference.com/w/cpp/utility/bitset/reference

**Generic Parameters:**
- 'a
- M
- T
- O

**Methods:**

- `fn replace(self: & mut Self, src: bool) -> bool` - Moves `src` into the referenced bit, returning the previous value.
- `fn swap<T2, O2>(self: & mut Self, other: & mut BitRef<Mut, T2, O2>)` - Swaps the bit values of two proxies.
- `fn commit(self: Self, value: bool)` - Commits a bit into the proxied location.
- `fn set(self: & mut Self, value: bool)` - Writes `value` into the proxy.
- `fn from_bitptr(bitptr: BitPtr<M, T, O>) -> Self` - Converts a bit-pointer into a proxy bit-reference.
- `fn into_bitptr(self: Self) -> BitPtr<M, T, O>` - Decays the bit-reference to an ordinary bit-pointer.

**Traits:** Sync, Eq, Send

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &bool`
- **Drop**
  - `fn drop(self: & mut Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &BitRef<M2, T2, O2>) -> bool`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &&bool) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &bool) -> Option<cmp::Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &bool) -> bool`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &&bool) -> Option<cmp::Ordering>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &BitRef<M2, T2, O2>) -> Option<cmp::Ordering>`




**zerocopy > wrappers**

# Module: wrappers

## Contents

**Structs**

- [`Unalign`](#unalign) - A type with no alignment requirement.

---

## zerocopy::wrappers::Unalign

*Struct*

A type with no alignment requirement.

An `Unalign` wraps a `T`, removing any alignment requirement. `Unalign<T>`
has the same size and bit validity as `T`, but not necessarily the same
alignment [or ABI]. This is useful if a type with an alignment requirement
needs to be read from a chunk of memory which provides no alignment
guarantees.

Since `Unalign` has no alignment requirement, the inner `T` may not be
properly aligned in memory. There are five ways to access the inner `T`:
- by value, using [`get`] or [`into_inner`]
- by reference inside of a callback, using [`update`]
- fallibly by reference, using [`try_deref`] or [`try_deref_mut`]; these can
  fail if the `Unalign` does not satisfy `T`'s alignment requirement at
  runtime
- unsafely by reference, using [`deref_unchecked`] or
  [`deref_mut_unchecked`]; it is the caller's responsibility to ensure that
  the `Unalign` satisfies `T`'s alignment requirement
- (where `T: Unaligned`) infallibly by reference, using [`Deref::deref`] or
  [`DerefMut::deref_mut`]

[or ABI]: https://github.com/google/zerocopy/issues/164
[`get`]: Unalign::get
[`into_inner`]: Unalign::into_inner
[`update`]: Unalign::update
[`try_deref`]: Unalign::try_deref
[`try_deref_mut`]: Unalign::try_deref_mut
[`deref_unchecked`]: Unalign::deref_unchecked
[`deref_mut_unchecked`]: Unalign::deref_mut_unchecked

# Example

In this example, we need `EthernetFrame` to have no alignment requirement -
and thus implement [`Unaligned`]. `EtherType` is `#[repr(u16)]` and so
cannot implement `Unaligned`. We use `Unalign` to relax `EtherType`'s
alignment requirement so that `EthernetFrame` has no alignment requirement
and can implement `Unaligned`.

```rust
use zerocopy::*;
# use zerocopy_derive::*;
# #[derive(FromBytes, KnownLayout, Immutable, Unaligned)] #[repr(C)] struct Mac([u8; 6]);

# #[derive(PartialEq, Copy, Clone, Debug)]
#[derive(TryFromBytes, KnownLayout, Immutable)]
#[repr(u16)]
enum EtherType {
    Ipv4 = 0x0800u16.to_be(),
    Arp = 0x0806u16.to_be(),
    Ipv6 = 0x86DDu16.to_be(),
    # /*
    ...
    # */
}

#[derive(TryFromBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
struct EthernetFrame {
    src: Mac,
    dst: Mac,
    ethertype: Unalign<EtherType>,
    payload: [u8],
}

let bytes = &[
    # 0, 1, 2, 3, 4, 5,
    # 6, 7, 8, 9, 10, 11,
    # /*
    ...
    # */
    0x86, 0xDD,            // EtherType
    0xDE, 0xAD, 0xBE, 0xEF // Payload
][..];

// PANICS: Guaranteed not to panic because `bytes` is of the right
// length, has the right contents, and `EthernetFrame` has no
// alignment requirement.
let packet = EthernetFrame::try_ref_from_bytes(&bytes).unwrap();

assert_eq!(packet.ethertype.get(), EtherType::Ipv6);
assert_eq!(packet.payload, [0xDE, 0xAD, 0xBE, 0xEF]);
```

# Safety

`Unalign<T>` is guaranteed to have the same size and bit validity as `T`,
and to have [`UnsafeCell`]s covering the same byte ranges as `T`.
`Unalign<T>` is guaranteed to have alignment 1.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: &Self) -> T` - Gets a copy of the inner `T`.
- `fn new(val: T) -> Unalign<T>` - Constructs a new `Unalign`.
- `fn into_inner(self: Self) -> T` - Consumes `self`, returning the inner `T`.
- `fn try_deref(self: &Self) -> Result<&T, AlignmentError<&Self, T>>` - Attempts to return a reference to the wrapped `T`, failing if `self` is
- `fn try_deref_mut(self: & mut Self) -> Result<& mut T, AlignmentError<& mut Self, T>>` - Attempts to return a mutable reference to the wrapped `T`, failing if
- `fn deref_unchecked(self: &Self) -> &T` - Returns a reference to the wrapped `T` without checking alignment.
- `fn deref_mut_unchecked(self: & mut Self) -> & mut T` - Returns a mutable reference to the wrapped `T` without checking
- `fn get_ptr(self: &Self) -> *const T` - Gets an unaligned raw pointer to the inner `T`.
- `fn get_mut_ptr(self: & mut Self) -> *mut T` - Gets an unaligned mutable raw pointer to the inner `T`.
- `fn set(self: & mut Self, t: T)` - Sets the inner `T`, dropping the previous value.
- `fn update<O, F>(self: & mut Self, f: F) -> O` - Updates the inner `T` by calling a function on it.

**Traits:** TryFromBytes, IntoBytes, KnownLayout, Immutable, FromBytes, FromZeros, Unaligned, Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T`
- **PartialEq**
  - `fn eq(self: &Self, other: &Unalign<T>) -> bool`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Unalign<T>) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Unalign<T>`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Ord**
  - `fn cmp(self: &Self, other: &Unalign<T>) -> Ordering`




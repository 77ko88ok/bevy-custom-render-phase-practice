**zerocopy > ref > def**

# Module: ref::def

## Contents

**Structs**

- [`Ref`](#ref) - A typed reference derived from a byte slice.

---

## zerocopy::ref::def::Ref

*Struct*

A typed reference derived from a byte slice.

A `Ref<B, T>` is a reference to a `T` which is stored in a byte slice, `B`.
Unlike a native reference (`&T` or `&mut T`), `Ref<B, T>` has the same
mutability as the byte slice it was constructed from (`B`).

# Examples

`Ref` can be used to treat a sequence of bytes as a structured type, and
to read and write the fields of that type as if the byte slice reference
were simply a reference to that type.

```rust
use zerocopy::*;
# use zerocopy_derive::*;

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
struct UdpHeader {
    src_port: [u8; 2],
    dst_port: [u8; 2],
    length: [u8; 2],
    checksum: [u8; 2],
}

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
struct UdpPacket {
    header: UdpHeader,
    body: [u8],
}

impl UdpPacket {
    pub fn parse<B: ByteSlice>(bytes: B) -> Option<Ref<B, UdpPacket>> {
        Ref::from_bytes(bytes).ok()
    }
}
```

**Generic Parameters:**
- B
- T

**Methods:**

- `fn read(r: &Self) -> T` - Reads a copy of `T`.
- `fn from_bytes(source: B) -> Result<Ref<B, T>, CastError<B, T>>` - Constructs a `Ref` from a byte slice.
- `fn from_prefix(source: B) -> Result<(Ref<B, T>, B), CastError<B, T>>` - Constructs a `Ref` from the prefix of a byte slice.
- `fn from_suffix(source: B) -> Result<(B, Ref<B, T>), CastError<B, T>>` - Constructs a `Ref` from the suffix of a byte slice.
- `fn into_ref(r: Self) -> &'a T` - Converts this `Ref` into a reference.
- `fn bytes(r: &Self) -> &[u8]` - Gets the underlying bytes.
- `fn write(r: & mut Self, t: T)` - Writes the bytes of `t` and then forgets `t`.
- `fn from_bytes_with_elems(source: B, count: usize) -> Result<Ref<B, T>, CastError<B, T>>` - Constructs a `Ref` from the given bytes with DST length equal to `count`
- `fn from_prefix_with_elems(source: B, count: usize) -> Result<(Ref<B, T>, B), CastError<B, T>>` - Constructs a `Ref` from the prefix of the given bytes with DST
- `fn from_suffix_with_elems(source: B, count: usize) -> Result<(B, Ref<B, T>), CastError<B, T>>` - Constructs a `Ref` from the suffix of the given bytes with DST length
- `fn bytes_mut(r: & mut Self) -> & mut [u8]` - Gets the underlying bytes mutably.
- `fn into_mut(r: Self) -> &'a  mut T` - Converts this `Ref` into a mutable reference.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &T` - Dereferences the value.
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Ref<B, T>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T` - Mutably dereferences the value.
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`




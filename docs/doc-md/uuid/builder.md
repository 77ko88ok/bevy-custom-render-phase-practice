**uuid > builder**

# Module: builder

## Contents

**Structs**

- [`Builder`](#builder) - A builder for creating a UUID.

---

## uuid::builder::Builder

*Struct*

A builder for creating a UUID.

This type is useful if you need to mutate individual fields of a [`Uuid`]
while constructing it. Since the [`Uuid`] type is `Copy`, it doesn't offer
any methods to mutate in place. They live on the `Builder` instead.

The `Builder` type also always exposes APIs to construct [`Uuid`]s for any
version without needing crate features or additional dependencies. It's a
lower-level API than the methods on [`Uuid`].

# Examples

Creating a version 4 UUID from externally generated random bytes:

```
# use uuid::{Builder, Version, Variant};
# let rng = || [
#     70, 235, 208, 238, 14, 109, 67, 201, 185, 13, 204, 195, 90,
# 145, 63, 62,
# ];
let random_bytes = rng();

let uuid = Builder::from_random_bytes(random_bytes).into_uuid();

assert_eq!(Some(Version::Random), uuid.get_version());
assert_eq!(Variant::RFC4122, uuid.get_variant());
```

**Tuple Struct**: `()`

**Methods:**

- `fn from_bytes(b: Bytes) -> Self` - Creates a `Builder` using the supplied bytes.
- `fn from_bytes_le(b: Bytes) -> Self` - Creates a `Builder` using the supplied bytes in little endian order.
- `fn from_gregorian_timestamp(ticks: u64, counter: u16, node_id: &[u8; 6]) -> Self` - Creates a `Builder` for a version 1 UUID using the supplied timestamp, counter, and node ID.
- `fn from_md5_bytes(md5_bytes: Bytes) -> Self` - Creates a `Builder` for a version 3 UUID using the supplied MD5 hashed bytes.
- `fn from_random_bytes(random_bytes: Bytes) -> Self` - Creates a `Builder` for a version 4 UUID using the supplied random bytes.
- `fn from_sha1_bytes(sha1_bytes: Bytes) -> Self` - Creates a `Builder` for a version 5 UUID using the supplied SHA-1 hashed bytes.
- `fn from_sorted_gregorian_timestamp(ticks: u64, counter: u16, node_id: &[u8; 6]) -> Self` - Creates a `Builder` for a version 6 UUID using the supplied timestamp, counter, and node ID.
- `fn from_unix_timestamp_millis(millis: u64, counter_random_bytes: &[u8; 10]) -> Self` - Creates a `Builder` for a version 7 UUID using the supplied Unix timestamp and counter bytes.
- `fn from_custom_bytes(custom_bytes: Bytes) -> Self` - Creates a `Builder` for a version 8 UUID using the supplied user-defined bytes.
- `fn from_slice(b: &[u8]) -> Result<Self, Error>` - Creates a `Builder` using the supplied bytes.
- `fn from_slice_le(b: &[u8]) -> Result<Self, Error>` - Creates a `Builder` using the supplied bytes in little endian order.
- `fn from_fields(d1: u32, d2: u16, d3: u16, d4: &[u8; 8]) -> Self` - Creates a `Builder` from four field values.
- `fn from_fields_le(d1: u32, d2: u16, d3: u16, d4: &[u8; 8]) -> Self` - Creates a `Builder` from four field values.
- `fn from_u128(v: u128) -> Self` - Creates a `Builder` from a 128bit value.
- `fn from_u128_le(v: u128) -> Self` - Creates a UUID from a 128bit value in little-endian order.
- `fn nil() -> Self` - Creates a `Builder` with an initial [`Uuid::nil`].
- `fn set_variant(self: & mut Self, v: Variant) -> & mut Self` - Specifies the variant of the UUID.
- `fn with_variant(self: Self, v: Variant) -> Self` - Specifies the variant of the UUID.
- `fn set_version(self: & mut Self, v: Version) -> & mut Self` - Specifies the version number of the UUID.
- `fn with_version(self: Self, v: Version) -> Self` - Specifies the version number of the UUID.
- `fn as_uuid(self: &Self) -> &Uuid` - Get a reference to the underlying [`Uuid`].
- `fn into_uuid(self: Self) -> Uuid` - Convert the builder into a [`Uuid`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




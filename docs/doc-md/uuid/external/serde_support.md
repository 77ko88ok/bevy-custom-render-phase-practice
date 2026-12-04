**uuid > external > serde_support**

# Module: external::serde_support

## Contents

**Modules**

- [`braced`](#braced) - Serialize a [`Uuid`] as [`uuid::fmt::Braced`](crate::fmt::Braced).
- [`bytes`](#bytes) - Serialize a [`Uuid`] as a byte string.
- [`compact`](#compact) - Serialize a [`Uuid`] as a `[u8; 16]`.
- [`hyphenated`](#hyphenated) - Serialize a [`Uuid`] as [`uuid::fmt::Hyphenated`](crate::fmt::Hyphenated).
- [`simple`](#simple) - Serialize a [`Uuid`] as [`uuid::fmt::Simple`](crate::fmt::Simple).
- [`urn`](#urn) - Serialize a [`Uuid`] as [`uuid::fmt::Urn`](crate::fmt::Urn).

---

## Module: braced

Serialize a [`Uuid`] as [`uuid::fmt::Braced`](crate::fmt::Braced).

[`Uuid`]: ../../struct.Uuid.html

## Examples

Serialize and deserialize using the braced format, failing to deserialize
any other format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructA {
    #[serde(with = "uuid::serde::braced")]
    id: uuid::Uuid,
}
```

Serialize using the braced format, but deserialize any format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructB {
    #[serde(serialize_with = "uuid::serde::braced::serialize")]
    id: uuid::Uuid,
}
```



## Module: bytes

Serialize a [`Uuid`] as a byte string.

Unlike [`compact`](crate::serde::compact), which serializes a [`Uuid`] as a
`[u8; 16]` array, this module uses the serializer's dedicated byte string
support through [`serialize_bytes`]. Formats that distinguish byte strings
from sequences, such as CBOR or MessagePack, can then encode the [`Uuid`] as
a single 16 byte string instead of a sequence of 16 individually encoded
integers.

[`Uuid`]: ../../struct.Uuid.html
[`serialize_bytes`]: serde_core::Serializer::serialize_bytes

## Examples

```
# use uuid::Uuid;
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct Container {
    #[serde(with = "uuid::serde::bytes")]
    id: Uuid,
}
```



## Module: compact

Serialize a [`Uuid`] as a `[u8; 16]`.

[`Uuid`]: ../../struct.Uuid.html



## Module: hyphenated

Serialize a [`Uuid`] as [`uuid::fmt::Hyphenated`](crate::fmt::Hyphenated).

[`Uuid`]: ../../struct.Uuid.html

## Examples

Serialize and deserialize using the hyphenated format, failing to deserialize
any other format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructA {
    #[serde(with = "uuid::serde::hyphenated")]
    id: uuid::Uuid,
}
```

Serialize using the hyphenated format, but deserialize any format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructB {
    #[serde(serialize_with = "uuid::serde::hyphenated::serialize")]
    id: uuid::Uuid,
}
```



## Module: simple

Serialize a [`Uuid`] as [`uuid::fmt::Simple`](crate::fmt::Simple).

[`Uuid`]: ../../struct.Uuid.html

## Examples

Serialize and deserialize using the simple format, failing to deserialize
any other format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructA {
    #[serde(with = "uuid::serde::simple")]
    id: uuid::Uuid,
}
```

Serialize using the simple format, but deserialize any format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructB {
    #[serde(serialize_with = "uuid::serde::simple::serialize")]
    id: uuid::Uuid,
}
```



## Module: urn

Serialize a [`Uuid`] as [`uuid::fmt::Urn`](crate::fmt::Urn).

[`Uuid`]: ../../struct.Uuid.html

## Examples

Serialize and deserialize using the URN format, failing to deserialize
any other format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructA {
    #[serde(with = "uuid::serde::urn")]
    id: uuid::Uuid,
}
```

Serialize using the URN format, but deserialize any format:

```
#[derive(serde_derive::Serialize, serde_derive::Deserialize)]
struct StructB {
    #[serde(serialize_with = "uuid::serde::urn::serialize")]
    id: uuid::Uuid,
}
```




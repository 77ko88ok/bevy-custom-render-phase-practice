**uuid > external > serde_support > urn**

# Module: external::serde_support::urn

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the URN format.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a URN-formatted string as a [`Uuid`].
- [`serialize`](#serialize) - Serialize a [`Uuid`] as a URN string.

---

## uuid::external::serde_support::urn::deserialize

*Function*

Deserialize a URN-formatted string as a [`Uuid`].

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the URN format.



## uuid::external::serde_support::urn::serialize

*Function*

Serialize a [`Uuid`] as a URN string.

[`Uuid`]: ../../struct.Uuid.html

# Examples

```
#[derive(serde_derive::Serialize)]
struct Struct {
    #[serde(serialize_with = "uuid::serde::urn::serialize")]
    id: uuid::Uuid,
}

```

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




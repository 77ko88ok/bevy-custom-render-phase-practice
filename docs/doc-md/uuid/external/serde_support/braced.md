**uuid > external > serde_support > braced**

# Module: external::serde_support::braced

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the braced format.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a braced-formatted string as a [`Uuid`].
- [`serialize`](#serialize) - Serialize a [`Uuid`] as a braced string.

---

## uuid::external::serde_support::braced::deserialize

*Function*

Deserialize a braced-formatted string as a [`Uuid`].

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the braced format.



## uuid::external::serde_support::braced::serialize

*Function*

Serialize a [`Uuid`] as a braced string.

[`Uuid`]: ../../struct.Uuid.html

# Examples

```
#[derive(serde_derive::Serialize)]
struct Struct {
    #[serde(serialize_with = "uuid::serde::braced::serialize")]
    id: uuid::Uuid,
}

```

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




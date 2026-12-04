**uuid > external > serde_support > simple**

# Module: external::serde_support::simple

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the simple format.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a simple-formatted string as a [`Uuid`].
- [`serialize`](#serialize) - Serialize a [`Uuid`] as a simple string.

---

## uuid::external::serde_support::simple::deserialize

*Function*

Deserialize a simple-formatted string as a [`Uuid`].

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the simple format.



## uuid::external::serde_support::simple::serialize

*Function*

Serialize a [`Uuid`] as a simple string.

[`Uuid`]: ../../struct.Uuid.html

# Examples

```
#[derive(serde_derive::Serialize)]
struct Struct {
    #[serde(serialize_with = "uuid::serde::simple::serialize")]
    id: uuid::Uuid,
}

```

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




**uuid > external > serde_support > hyphenated**

# Module: external::serde_support::hyphenated

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the hyphenated format.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a hyphenated-formatted string as a [`Uuid`].
- [`serialize`](#serialize) - Serialize a [`Uuid`] as a hyphenated string.

---

## uuid::external::serde_support::hyphenated::deserialize

*Function*

Deserialize a hyphenated-formatted string as a [`Uuid`].

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) in the hyphenated format.



## uuid::external::serde_support::hyphenated::serialize

*Function*

Serialize a [`Uuid`] as a hyphenated string.

[`Uuid`]: ../../struct.Uuid.html

# Examples

```
#[derive(serde_derive::Serialize)]
struct Struct {
    #[serde(serialize_with = "uuid::serde::hyphenated::serialize")]
    id: uuid::Uuid,
}

```

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




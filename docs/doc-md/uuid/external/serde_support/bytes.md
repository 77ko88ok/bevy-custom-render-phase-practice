**uuid > external > serde_support > bytes**

# Module: external::serde_support::bytes

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) as an optional byte string.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a byte string as a [`Uuid`].
- [`serialize`](#serialize) - Serialize from a [`Uuid`] as a byte string.

---

## uuid::external::serde_support::bytes::deserialize

*Function*

Deserialize a byte string as a [`Uuid`].

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) as an optional byte string.



## uuid::external::serde_support::bytes::serialize

*Function*

Serialize from a [`Uuid`] as a byte string.

[`Uuid`]: ../../struct.Uuid.html

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




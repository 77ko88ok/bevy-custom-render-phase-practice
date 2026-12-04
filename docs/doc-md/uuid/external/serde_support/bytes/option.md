**uuid > external > serde_support > bytes > option**

# Module: external::serde_support::bytes::option

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserialize an optional byte string as an optional [`Uuid`](crate::Uuid).
- [`serialize`](#serialize) - Serialize an optional [`Uuid`](crate::Uuid) as an optional byte string.

---

## uuid::external::serde_support::bytes::option::deserialize

*Function*

Deserialize an optional byte string as an optional [`Uuid`](crate::Uuid).

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<Option<crate::Uuid>, <D as >::Error>
```



## uuid::external::serde_support::bytes::option::serialize

*Function*

Serialize an optional [`Uuid`](crate::Uuid) as an optional byte string.

```rust
fn serialize<S>(u: &Option<crate::Uuid>, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




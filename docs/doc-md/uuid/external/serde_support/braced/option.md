**uuid > external > serde_support > braced > option**

# Module: external::serde_support::braced::option

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserialize an optional braced string as an optional [`Uuid`](crate::Uuid).
- [`serialize`](#serialize) - Serialize an optional [`Uuid`](crate::Uuid) in the braced format.

---

## uuid::external::serde_support::braced::option::deserialize

*Function*

Deserialize an optional braced string as an optional [`Uuid`](crate::Uuid).

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<Option<crate::Uuid>, <D as >::Error>
```



## uuid::external::serde_support::braced::option::serialize

*Function*

Serialize an optional [`Uuid`](crate::Uuid) in the braced format.

```rust
fn serialize<S>(u: &Option<crate::Uuid>, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




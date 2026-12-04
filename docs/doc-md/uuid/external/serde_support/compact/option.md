**uuid > external > serde_support > compact > option**

# Module: external::serde_support::compact::option

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserialize an optional `[u8; 16]` as an optional [`Uuid`](crate::Uuid).
- [`serialize`](#serialize) - Serialize an optional [`Uuid`](crate::Uuid) as an optional `[u8; 16]`.

---

## uuid::external::serde_support::compact::option::deserialize

*Function*

Deserialize an optional `[u8; 16]` as an optional [`Uuid`](crate::Uuid).

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<Option<crate::Uuid>, <D as >::Error>
```



## uuid::external::serde_support::compact::option::serialize

*Function*

Serialize an optional [`Uuid`](crate::Uuid) as an optional `[u8; 16]`.

```rust
fn serialize<S>(u: &Option<crate::Uuid>, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




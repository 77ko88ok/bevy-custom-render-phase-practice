**uuid > external > serde_support > urn > option**

# Module: external::serde_support::urn::option

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserialize an optional URN string as an optional [`Uuid`](crate::Uuid).
- [`serialize`](#serialize) - Serialize an optional [`Uuid`](crate::Uuid) in the URN format.

---

## uuid::external::serde_support::urn::option::deserialize

*Function*

Deserialize an optional URN string as an optional [`Uuid`](crate::Uuid).

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<Option<crate::Uuid>, <D as >::Error>
```



## uuid::external::serde_support::urn::option::serialize

*Function*

Serialize an optional [`Uuid`](crate::Uuid) in the URN format.

```rust
fn serialize<S>(u: &Option<crate::Uuid>, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




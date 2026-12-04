**uuid > external > serde_support > compact**

# Module: external::serde_support::compact

## Contents

**Modules**

- [`option`](#option) - Serialize and deserialize an optional [`Uuid`](crate::Uuid) as an optional `[u8; 16]`.

**Functions**

- [`deserialize`](#deserialize) - Deserialize a `[u8; 16]` as a [`Uuid`]
- [`serialize`](#serialize) - Serialize from a [`Uuid`] as a `[u8; 16]`

---

## uuid::external::serde_support::compact::deserialize

*Function*

Deserialize a `[u8; 16]` as a [`Uuid`]

[`Uuid`]: ../../struct.Uuid.html

```rust
fn deserialize<'de, D>(deserializer: D) -> Result<crate::Uuid, <D as >::Error>
```



## Module: option

Serialize and deserialize an optional [`Uuid`](crate::Uuid) as an optional `[u8; 16]`.



## uuid::external::serde_support::compact::serialize

*Function*

Serialize from a [`Uuid`] as a `[u8; 16]`

[`Uuid`]: ../../struct.Uuid.html

```rust
fn serialize<S>(u: &crate::Uuid, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```




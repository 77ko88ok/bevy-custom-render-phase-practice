**indexmap > map > serde_seq**

# Module: map::serde_seq

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserializes an [`IndexMap`] from an ordered sequence.
- [`serialize`](#serialize) - Serializes an [`IndexMap`] as an ordered sequence.

---

## indexmap::map::serde_seq::deserialize

*Function*

Deserializes an [`IndexMap`] from an ordered sequence.

This function may be used in a field attribute for deriving [`Deserialize`]:

```
# use indexmap::IndexMap;
# use serde::Deserialize;
#[derive(Deserialize)]
struct Data {
    #[serde(deserialize_with = "indexmap::map::serde_seq::deserialize")]
    map: IndexMap<i32, u64>,
    // ...
}
```

```rust
fn deserialize<'de, D, K, V, S>(deserializer: D) -> Result<crate::IndexMap<K, V, S>, <D as >::Error>
```



## indexmap::map::serde_seq::serialize

*Function*

Serializes an [`IndexMap`] as an ordered sequence.

This function may be used in a field attribute for deriving [`Serialize`]:

```
# use indexmap::IndexMap;
# use serde::Serialize;
#[derive(Serialize)]
struct Data {
    #[serde(serialize_with = "indexmap::map::serde_seq::serialize")]
    map: IndexMap<i32, u64>,
    // ...
}
```

```rust
fn serialize<K, V, S, T>(map: &crate::IndexMap<K, V, S>, serializer: T) -> Result<<T as >::Ok, <T as >::Error>
```




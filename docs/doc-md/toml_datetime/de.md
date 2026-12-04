**toml_datetime > de**

# Module: de

## Contents

**Structs**

- [`DatetimeDeserializer`](#datetimedeserializer) - Deserializer / format support for emitting [`Datetime`][crate::Datetime]

**Enums**

- [`VisitMap`](#visitmap) - Integrate [`Datetime`][crate::Datetime] into an untagged deserialize

**Functions**

- [`is_datetime`](#is_datetime) - Check if deserializing a [`Datetime`][crate::Datetime]

---

## toml_datetime::de::DatetimeDeserializer

*Struct*

Deserializer / format support for emitting [`Datetime`][crate::Datetime]

**Generic Parameters:**
- E

**Methods:**

- `fn new(date: crate::Datetime) -> Self` - Create a deserializer to emit [`Datetime`][crate::Datetime]

**Trait Implementations:**

- **MapAccess**
  - `fn next_key_seed<K>(self: & mut Self, seed: K) -> Result<Option<<K as >::Value>, <Self as >::Error>`
  - `fn next_value_seed<V>(self: & mut Self, seed: V) -> Result<<V as >::Value, <Self as >::Error>`
  - `fn size_hint(self: &Self) -> Option<usize>`



## toml_datetime::de::VisitMap

*Enum*

Integrate [`Datetime`][crate::Datetime] into an untagged deserialize

**Generic Parameters:**
- 'de

**Variants:**
- `Datetime(crate::Datetime)` - The map was deserialized as a [Datetime][crate::Datetime] value
- `Key(alloc::borrow::Cow<'de, str>)` - The map is of an unknown format and needs further deserialization

**Methods:**

- `fn next_key_seed<V>(visitor: & mut V) -> Result<Option<Self>, <V as >::Error>` - Determine the type of the map by deserializing it



## toml_datetime::de::is_datetime

*Function*

Check if deserializing a [`Datetime`][crate::Datetime]

```rust
fn is_datetime(name: &'static str) -> bool
```




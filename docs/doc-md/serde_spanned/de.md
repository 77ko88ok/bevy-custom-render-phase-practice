**serde_spanned > de**

# Module: de

## Contents

**Structs**

- [`SpannedDeserializer`](#spanneddeserializer) - Deserializer / format support for emitting [`Spanned`]

**Functions**

- [`is_spanned`](#is_spanned) - Check if deserializing a [`Spanned`]

---

## serde_spanned::de::SpannedDeserializer

*Struct*

Deserializer / format support for emitting [`Spanned`]

**Generic Parameters:**
- 'de
- T
- E

**Methods:**

- `fn new(value: T, span: core::ops::Range<usize>) -> Self` - Create a deserializer to emit [`Spanned`]

**Trait Implementations:**

- **MapAccess**
  - `fn next_key_seed<K>(self: & mut Self, seed: K) -> Result<Option<<K as >::Value>, <Self as >::Error>`
  - `fn next_value_seed<V>(self: & mut Self, seed: V) -> Result<<V as >::Value, <Self as >::Error>`
  - `fn size_hint(self: &Self) -> Option<usize>`



## serde_spanned::de::is_spanned

*Function*

Check if deserializing a [`Spanned`]

```rust
fn is_spanned(name: &'static str) -> bool
```




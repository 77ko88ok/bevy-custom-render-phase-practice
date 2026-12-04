**bevy_reflect > type_registry > ReflectDeserialize**

# Module: type_registry::ReflectDeserialize

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserializes a reflected value.

---

## bevy_reflect::type_registry::ReflectDeserialize::deserialize

*Function*

Deserializes a reflected value.

The underlying type of the reflected value, and thus the expected
structure of the serialized data, is determined by the type used to
construct this `ReflectDeserialize` value.

```rust
fn deserialize<'de, D>(self: &Self, deserializer: D) -> Result<Box<dyn Reflect>, <D as >::Error>
```




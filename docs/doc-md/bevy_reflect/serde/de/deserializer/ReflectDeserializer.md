**bevy_reflect > serde > de > deserializer > ReflectDeserializer**

# Module: serde::de::deserializer::ReflectDeserializer

## Contents

**Functions**

- [`new`](#new) - Creates a deserializer with no processor.
- [`with_processor`](#with_processor) - Creates a deserializer with a processor.

---

## bevy_reflect::serde::de::deserializer::ReflectDeserializer::new

*Function*

Creates a deserializer with no processor.

If you want to add custom logic for deserializing certain types, use
[`with_processor`].

[`with_processor`]: Self::with_processor

```rust
fn new(registry: &'a TypeRegistry) -> Self
```



## bevy_reflect::serde::de::deserializer::ReflectDeserializer::with_processor

*Function*

Creates a deserializer with a processor.

If you do not need any custom logic for handling certain types, use
[`new`].

[`new`]: Self::new

```rust
fn with_processor(registry: &'a TypeRegistry, processor: &'a  mut P) -> Self
```




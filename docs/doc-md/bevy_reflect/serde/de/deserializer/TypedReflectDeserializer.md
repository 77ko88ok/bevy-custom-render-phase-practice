**bevy_reflect > serde > de > deserializer > TypedReflectDeserializer**

# Module: serde::de::deserializer::TypedReflectDeserializer

## Contents

**Functions**

- [`new`](#new) - Creates a typed deserializer with no processor.
- [`with_processor`](#with_processor) - Creates a typed deserializer with a processor.

---

## bevy_reflect::serde::de::deserializer::TypedReflectDeserializer::new

*Function*

Creates a typed deserializer with no processor.

If you want to add custom logic for deserializing certain types, use
[`with_processor`].

[`with_processor`]: Self::with_processor

```rust
fn new(registration: &'a TypeRegistration, registry: &'a TypeRegistry) -> Self
```



## bevy_reflect::serde::de::deserializer::TypedReflectDeserializer::with_processor

*Function*

Creates a typed deserializer with a processor.

If you do not need any custom logic for handling certain types, use
[`new`].

[`new`]: Self::new

```rust
fn with_processor(registration: &'a TypeRegistration, registry: &'a TypeRegistry, processor: &'a  mut P) -> Self
```




**bevy_reflect > serde > ser > serializer > TypedReflectSerializer**

# Module: serde::ser::serializer::TypedReflectSerializer

## Contents

**Functions**

- [`new`](#new) - Creates a serializer with no processor.
- [`with_processor`](#with_processor) - Creates a serializer with a processor.

---

## bevy_reflect::serde::ser::serializer::TypedReflectSerializer::new

*Function*

Creates a serializer with no processor.

If you want to add custom logic for serializing certain values, use
[`with_processor`].

[`with_processor`]: Self::with_processor

```rust
fn new(value: &'a dyn PartialReflect, registry: &'a TypeRegistry) -> Self
```



## bevy_reflect::serde::ser::serializer::TypedReflectSerializer::with_processor

*Function*

Creates a serializer with a processor.

If you do not need any custom logic for handling certain values, use
[`new`].

[`new`]: Self::new

```rust
fn with_processor(value: &'a dyn PartialReflect, registry: &'a TypeRegistry, processor: &'a P) -> Self
```




**bevy_reflect > serde > ser > serializer**

# Module: serde::ser::serializer

## Contents

**Structs**

- [`ReflectSerializer`](#reflectserializer) - A general purpose serializer for reflected types.
- [`TypedReflectSerializer`](#typedreflectserializer) - A serializer for reflected types whose type will be known during deserialization.

---

## bevy_reflect::serde::ser::serializer::ReflectSerializer

*Struct*

A general purpose serializer for reflected types.

This is the serializer counterpart to [`ReflectDeserializer`].

See [`TypedReflectSerializer`] for a serializer that serializes a known type.

# Output

This serializer will output a map with a single entry,
where the key is the _full_ [type path] of the reflected type
and the value is the serialized data.

If you want to override serialization for specific values, you can pass in
a reference to a [`ReflectSerializerProcessor`] which will take priority
over all other serialization methods - see [`with_processor`].

# Example

```
# use bevy_reflect::prelude::*;
# use bevy_reflect::{TypeRegistry, serde::ReflectSerializer};
#[derive(Reflect, PartialEq, Debug)]
#[type_path = "my_crate"]
struct MyStruct {
  value: i32
}

let mut registry = TypeRegistry::default();
registry.register::<MyStruct>();

let input = MyStruct { value: 123 };

let reflect_serializer = ReflectSerializer::new(&input, &registry);
let output = ron::to_string(&reflect_serializer).unwrap();

assert_eq!(output, r#"{"my_crate::MyStruct":(value:123)}"#);
```

[`ReflectDeserializer`]: crate::serde::ReflectDeserializer
[type path]: crate::TypePath::type_path
[`with_processor`]: Self::with_processor

**Generic Parameters:**
- 'a
- P

**Methods:**

- `fn new(value: &'a dyn PartialReflect, registry: &'a TypeRegistry) -> Self` - Creates a serializer with no processor.
- `fn with_processor(value: &'a dyn PartialReflect, registry: &'a TypeRegistry, processor: &'a P) -> Self` - Creates a serializer with a processor.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## bevy_reflect::serde::ser::serializer::TypedReflectSerializer

*Struct*

A serializer for reflected types whose type will be known during deserialization.

This is the serializer counterpart to [`TypedReflectDeserializer`].

See [`ReflectSerializer`] for a serializer that serializes an unknown type.

# Output

Since the type is expected to be known during deserialization,
this serializer will not output any additional type information,
such as the [type path].

Instead, it will output just the serialized data.

If you want to override serialization for specific values, you can pass in
a reference to a [`ReflectSerializerProcessor`] which will take priority
over all other serialization methods - see [`with_processor`].

# Example

```
# use bevy_reflect::prelude::*;
# use bevy_reflect::{TypeRegistry, serde::TypedReflectSerializer};
#[derive(Reflect, PartialEq, Debug)]
#[type_path = "my_crate"]
struct MyStruct {
  value: i32
}

let mut registry = TypeRegistry::default();
registry.register::<MyStruct>();

let input = MyStruct { value: 123 };

let reflect_serializer = TypedReflectSerializer::new(&input, &registry);
let output = ron::to_string(&reflect_serializer).unwrap();

assert_eq!(output, r#"(value:123)"#);
```

[`TypedReflectDeserializer`]: crate::serde::TypedReflectDeserializer
[type path]: crate::TypePath::type_path
[`with_processor`]: Self::with_processor

**Generic Parameters:**
- 'a
- P

**Methods:**

- `fn new(value: &'a dyn PartialReflect, registry: &'a TypeRegistry) -> Self` - Creates a serializer with no processor.
- `fn with_processor(value: &'a dyn PartialReflect, registry: &'a TypeRegistry, processor: &'a P) -> Self` - Creates a serializer with a processor.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`




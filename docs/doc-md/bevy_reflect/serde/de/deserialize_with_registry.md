**bevy_reflect > serde > de > deserialize_with_registry**

# Module: serde::de::deserialize_with_registry

## Contents

**Structs**

- [`ReflectDeserializeWithRegistry`](#reflectdeserializewithregistry) - Type data used to deserialize a [`PartialReflect`] type with a custom [`DeserializeWithRegistry`] implementation.

**Traits**

- [`DeserializeWithRegistry`](#deserializewithregistry) - Trait used to provide finer control when deserializing a reflected type with one of

---

## bevy_reflect::serde::de::deserialize_with_registry::DeserializeWithRegistry

*Trait*

Trait used to provide finer control when deserializing a reflected type with one of
the reflection deserializers.

This trait is the reflection equivalent of `serde`'s [`Deserialize`] trait.
The main difference is that this trait provides access to the [`TypeRegistry`],
which means that we can use the registry and all its stored type information
to deserialize our type.

This can be useful when writing a custom reflection deserializer where we may
want to handle parts of the deserialization process, but temporarily pass control
to the standard reflection deserializer for other parts.

For the serialization equivalent of this trait, see [`SerializeWithRegistry`].

# Rationale

Without this trait and its associated [type data], such a deserializer would have to
write out all of the deserialization logic itself, possibly including
unnecessary code duplication and trivial implementations.

This is because a normal [`Deserialize`] implementation has no knowledge of the
[`TypeRegistry`] and therefore cannot create a reflection-based deserializer for
nested items.

# Implementors

In order for this to work with the reflection deserializers like [`TypedReflectDeserializer`]
and [`ReflectDeserializer`], implementors should be sure to register the
[`ReflectDeserializeWithRegistry`] type data.
This can be done [via the registry] or by adding `#[reflect(DeserializeWithRegistry)]` to
the type definition.

[`Deserialize`]: ::serde::Deserialize
[`SerializeWithRegistry`]: crate::serde::SerializeWithRegistry
[type data]: ReflectDeserializeWithRegistry
[`TypedReflectDeserializer`]: crate::serde::TypedReflectDeserializer
[`ReflectDeserializer`]: crate::serde::ReflectDeserializer
[via the registry]: TypeRegistry::register_type_data

**Methods:**

- `deserialize`: Deserialize this value using the given [Deserializer] and [`TypeRegistry`].



## bevy_reflect::serde::de::deserialize_with_registry::ReflectDeserializeWithRegistry

*Struct*

Type data used to deserialize a [`PartialReflect`] type with a custom [`DeserializeWithRegistry`] implementation.

**Methods:**

- `fn deserialize<'de, D>(self: &Self, deserializer: D, registry: &TypeRegistry) -> Result<Box<dyn PartialReflect>, <D as >::Error>` - Deserialize a [`PartialReflect`] type with this type data's custom [`DeserializeWithRegistry`] implementation.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`




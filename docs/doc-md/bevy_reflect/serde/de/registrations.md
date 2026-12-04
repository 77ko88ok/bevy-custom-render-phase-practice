**bevy_reflect > serde > de > registrations**

# Module: serde::de::registrations

## Contents

**Structs**

- [`TypeRegistrationDeserializer`](#typeregistrationdeserializer) - A deserializer for type registrations.

---

## bevy_reflect::serde::de::registrations::TypeRegistrationDeserializer

*Struct*

A deserializer for type registrations.

This will return a [`&TypeRegistration`] corresponding to the given type.
This deserializer expects a string containing the _full_ [type path] of the
type to find the `TypeRegistration` of.

[`&TypeRegistration`]: TypeRegistration
[type path]: crate::TypePath::type_path

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(registry: &'a TypeRegistry) -> Self` - Creates a new [`TypeRegistrationDeserializer`].

**Trait Implementations:**

- **DeserializeSeed**
  - `fn deserialize<D>(self: Self, deserializer: D) -> Result<<Self as >::Value, <D as >::Error>`




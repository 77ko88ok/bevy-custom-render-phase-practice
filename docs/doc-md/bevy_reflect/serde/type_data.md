**bevy_reflect > serde > type_data**

# Module: serde::type_data

## Contents

**Structs**

- [`SerializationData`](#serializationdata) - Contains data relevant to the automatic reflect powered (de)serialization of a type.
- [`SkippedField`](#skippedfield) - Data needed for (de)serialization of a skipped field.

---

## bevy_reflect::serde::type_data::SerializationData

*Struct*

Contains data relevant to the automatic reflect powered (de)serialization of a type.

**Methods:**

- `fn new<I>(skipped_iter: I) -> Self` - Creates a new `SerializationData` instance with the given skipped fields.
- `fn is_field_skipped(self: &Self, index: usize) -> bool` - Returns true if the given index corresponds to a field meant to be skipped during (de)serialization.
- `fn generate_default(self: &Self, index: usize) -> Option<Box<dyn Reflect>>` - Generates a default instance of the skipped field at the given index.
- `fn len(self: &Self) -> usize` - Returns the number of skipped fields.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no skipped fields.
- `fn iter_skipped(self: &Self) -> Iter<usize, SkippedField>` - Returns an iterator over the skipped fields.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_reflect::serde::type_data::SkippedField

*Struct*

Data needed for (de)serialization of a skipped field.

**Methods:**

- `fn new(default_fn: fn(...)) -> Self` - Create a new `SkippedField`.
- `fn generate_default(self: &Self) -> Box<dyn Reflect>` - Generates a default instance of the field.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




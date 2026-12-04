**ron > ser > path_meta**

# Module: ser::path_meta

## Contents

**Structs**

- [`Field`](#field) - The metadata and inner [`Fields`] of a field.
- [`Fields`](#fields) - Mapping of names to [`Field`]s.

---

## ron::ser::path_meta::Field

*Struct*

The metadata and inner [`Fields`] of a field.

**Methods:**

- `fn empty() -> Self` - Create a new empty field metadata.
- `fn new<impl Into<String>>(doc: impl Trait, fields: Option<Fields>) -> Self` - Create a new field metadata from parts.
- `fn doc(self: &Self) -> &str` - Get a shared reference to the documentation metadata of this field.
- `fn doc_mut(self: & mut Self) -> & mut String` - Get a mutable reference to the documentation metadata of this field.
- `fn with_doc<impl Into<String>>(self: & mut Self, doc: impl Trait) -> & mut Self` - Set the documentation metadata of this field.
- `fn fields(self: &Self) -> Option<&Fields>` - Get a shared reference to the inner fields of this field, if it has any.
- `fn fields_mut(self: & mut Self) -> Option<& mut Fields>` - Get a mutable reference to the inner fields of this field, if it has any.
- `fn has_fields(self: &Self) -> bool` - Return whether this field has inner fields.
- `fn with_fields(self: & mut Self, fields: Option<Fields>) -> & mut Self` - Set the inner fields of this field.
- `fn build_fields<impl FnOnce(&mut Fields)>(self: & mut Self, builder: impl Trait) -> & mut Self` - Ergonomic shortcut for building some inner fields.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## ron::ser::path_meta::Fields

*Struct*

Mapping of names to [`Field`]s.

**Methods:**

- `fn new() -> Self` - Return a new, empty metadata field map.
- `fn is_empty(self: &Self) -> bool` - Return whether this field map contains no fields.
- `fn contains<impl AsRef<str>>(self: &Self, name: impl Trait) -> bool` - Return whether this field map contains a field with the given name.
- `fn get<impl AsRef<str>>(self: &Self, name: impl Trait) -> Option<&Field>` - Get a reference to the field with the provided `name`, if it exists.
- `fn get_mut<impl AsRef<str>>(self: & mut Self, name: impl Trait) -> Option<& mut Field>` - Get a mutable reference to the field with the provided `name`, if it exists.
- `fn insert<impl Into<String>>(self: & mut Self, name: impl Trait, field: Field) -> Option<Field>` - Insert a field with the given name into the map.
- `fn remove<impl AsRef<str>>(self: & mut Self, name: impl Trait) -> Option<Field>` - Remove a field with the given name from the map.
- `fn field<impl Into<String>>(self: & mut Self, name: impl Trait) -> & mut Field` - Get a mutable reference to the field with the provided `name`,

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`




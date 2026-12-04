**bevy_reflect > enums > variants**

# Module: enums::variants

## Contents

**Structs**

- [`StructVariantInfo`](#structvariantinfo) - Type info for struct variants.
- [`TupleVariantInfo`](#tuplevariantinfo) - Type info for tuple variants.
- [`UnitVariantInfo`](#unitvariantinfo) - Type info for unit variants.

**Enums**

- [`VariantInfo`](#variantinfo) - A container for compile-time enum variant info.
- [`VariantInfoError`](#variantinfoerror) - A [`VariantInfo`]-specific error.
- [`VariantType`](#varianttype) - Describes the form of an enum variant.

---

## bevy_reflect::enums::variants::StructVariantInfo

*Struct*

Type info for struct variants.

**Methods:**

- `fn new(name: &'static str, fields: &[NamedField]) -> Self` - Create a new [`StructVariantInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this variant.
- `fn name(self: &Self) -> &'static str` - The name of this variant.
- `fn field_names(self: &Self) -> &[&'static str]` - A slice containing the names of all fields in order.
- `fn field(self: &Self, name: &str) -> Option<&NamedField>` - Get the field with the given name.
- `fn field_at(self: &Self, index: usize) -> Option<&NamedField>` - Get the field at the given index.
- `fn index_of(self: &Self, name: &str) -> Option<usize>` - Get the index of the field with the given name.
- `fn iter(self: &Self) -> Iter<NamedField>` - Iterate over the fields of this variant.
- `fn field_len(self: &Self) -> usize` - The total number of fields in this variant.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::enums::variants::TupleVariantInfo

*Struct*

Type info for tuple variants.

**Methods:**

- `fn new(name: &'static str, fields: &[UnnamedField]) -> Self` - Create a new [`TupleVariantInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this variant.
- `fn name(self: &Self) -> &'static str` - The name of this variant.
- `fn field_at(self: &Self, index: usize) -> Option<&UnnamedField>` - Get the field at the given index.
- `fn iter(self: &Self) -> Iter<UnnamedField>` - Iterate over the fields of this variant.
- `fn field_len(self: &Self) -> usize` - The total number of fields in this variant.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::enums::variants::UnitVariantInfo

*Struct*

Type info for unit variants.

**Methods:**

- `fn new(name: &'static str) -> Self` - Create a new [`UnitVariantInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this variant.
- `fn name(self: &Self) -> &'static str` - The name of this variant.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::enums::variants::VariantInfo

*Enum*

A container for compile-time enum variant info.

**Variants:**
- `Struct(StructVariantInfo)` - Struct enums take the form:
- `Tuple(TupleVariantInfo)` - Tuple enums take the form:
- `Unit(UnitVariantInfo)` - Unit enums take the form:

**Methods:**

- `fn name(self: &Self) -> &'static str` - The name of the enum variant.
- `fn variant_type(self: &Self) -> VariantType` - Returns the [type] of this variant.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this variant.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this variant has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this variant has a custom attribute with the specified [`TypeId`](::core::any::TypeId).
- `fn as_struct_variant(self: &Self) -> Result<&StructVariantInfo, VariantInfoError>` - Attempts a cast to [`StructVariantInfo`].
- `fn as_tuple_variant(self: &Self) -> Result<&TupleVariantInfo, VariantInfoError>` - Attempts a cast to [`TupleVariantInfo`].
- `fn as_unit_variant(self: &Self) -> Result<&UnitVariantInfo, VariantInfoError>` - Attempts a cast to [`UnitVariantInfo`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::enums::variants::VariantInfoError

*Enum*

A [`VariantInfo`]-specific error.

**Variants:**
- `TypeMismatch{ expected: VariantType, received: VariantType }` - Caused when a variant was expected to be of a certain [type], but was not.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_reflect::enums::variants::VariantType

*Enum*

Describes the form of an enum variant.

**Variants:**
- `Struct` - Struct enums take the form:
- `Tuple` - Tuple enums take the form:
- `Unit` - Unit enums take the form:

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`




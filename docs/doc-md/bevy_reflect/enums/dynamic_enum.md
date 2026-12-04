**bevy_reflect > enums > dynamic_enum**

# Module: enums::dynamic_enum

## Contents

**Structs**

- [`DynamicEnum`](#dynamicenum) - A dynamic representation of an enum.

**Enums**

- [`DynamicVariant`](#dynamicvariant) - A dynamic representation of an enum variant.

---

## bevy_reflect::enums::dynamic_enum::DynamicEnum

*Struct*

A dynamic representation of an enum.

This allows for enums to be configured at runtime.

# Example

```
# use bevy_reflect::{enums::{DynamicEnum, DynamicVariant}, Reflect, PartialReflect};

// The original enum value
let mut value: Option<usize> = Some(123);

// Create a DynamicEnum to represent the new value
let mut dyn_enum = DynamicEnum::new(
  "None",
  DynamicVariant::Unit
);

// Apply the DynamicEnum as a patch to the original value
value.apply(dyn_enum.as_partial_reflect());

// Tada!
assert_eq!(None, value);
```

**Methods:**

- `fn new<I, V>(variant_name: I, variant: V) -> Self` - Create a new [`DynamicEnum`] to represent an enum at runtime.
- `fn new_with_index<I, V>(variant_index: usize, variant_name: I, variant: V) -> Self` - Create a new [`DynamicEnum`] with a variant index to represent an enum at runtime.
- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicEnum`.
- `fn set_variant<I, V>(self: & mut Self, name: I, variant: V)` - Set the current enum variant represented by this struct.
- `fn set_variant_with_index<I, V>(self: & mut Self, variant_index: usize, variant_name: I, variant: V)` - Set the current enum variant represented by this struct along with its variant index.
- `fn variant(self: &Self) -> &DynamicVariant` - Get a reference to the [`DynamicVariant`] contained in `self`.
- `fn variant_mut(self: & mut Self) -> & mut DynamicVariant` - Get a mutable reference to the [`DynamicVariant`] contained in `self`.
- `fn from<TEnum>(value: TEnum) -> Self` - Create a [`DynamicEnum`] from an existing one.
- `fn try_from<TEnum>(value: TEnum) -> Result<Self, ReflectCloneError>` - Create a [`DynamicEnum`] from an existing one.
- `fn from_ref<TEnum>(value: &TEnum) -> Self` - Create a [`DynamicEnum`] from an existing one.
- `fn try_from_ref<TEnum>(value: &TEnum) -> Result<Self, ReflectCloneError>` - Create a [`DynamicEnum`] from an existing one.

**Trait Implementations:**

- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> Option<&'static TypeInfo>`
  - `fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn PartialReflect`
  - `fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> Option<&dyn Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> Option<& mut dyn Reflect>`
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn reflect_hash(self: &Self) -> Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn PartialReflect) -> Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Enum**
  - `fn field(self: &Self, name: &str) -> Option<&dyn PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> Option<& mut dyn PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn index_of(self: &Self, name: &str) -> Option<usize>`
  - `fn name_at(self: &Self, index: usize) -> Option<&str>`
  - `fn iter_fields(self: &Self) -> VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> VariantType`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`



## bevy_reflect::enums::dynamic_enum::DynamicVariant

*Enum*

A dynamic representation of an enum variant.

**Variants:**
- `Unit` - A unit variant.
- `Tuple(crate::DynamicTuple)` - A tuple variant.
- `Struct(crate::DynamicStruct)` - A struct variant.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(_: ()) -> Self`
- **From**
  - `fn from(value: DynamicTuple) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: DynamicStruct) -> Self`




**bevy_reflect > attributes**

# Module: attributes

## Contents

**Structs**

- [`CustomAttributes`](#customattributes) - A collection of custom attributes for a type, field, or variant.
- [`CustomAttributesBuilder`](#customattributesbuilder) - Builder for [`CustomAttributes`].

---

## bevy_reflect::attributes::CustomAttributes

*Struct*

A collection of custom attributes for a type, field, or variant.

These attributes can be created with the [`Reflect` derive macro], or with
[`CustomAttributesBuilder`].

Attributes are stored by their [`TypeId`].
Because of this, there can only be one attribute per type.

# Example

```
# use bevy_reflect::{Reflect, Typed, TypeInfo};
use core::ops::RangeInclusive;
#[derive(Reflect)]
struct Slider {
  #[reflect(@RangeInclusive::<f32>::new(0.0, 1.0))]
  value: f32
}

let TypeInfo::Struct(info) = <Slider as Typed>::type_info() else {
  panic!("expected struct info");
};

let range = info.field("value").unwrap().get_attribute::<RangeInclusive<f32>>().unwrap();
assert_eq!(0.0..=1.0, *range);
```

[`Reflect` derive macro]: derive@crate::Reflect

**Methods:**

- `fn contains<T>(self: &Self) -> bool` - Returns `true` if this collection contains a custom attribute of the specified type.
- `fn contains_by_id(self: &Self, id: TypeId) -> bool` - Returns `true` if this collection contains a custom attribute with the specified [`TypeId`].
- `fn get<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_by_id(self: &Self, id: TypeId) -> Option<&dyn Reflect>` - Gets a custom attribute by its [`TypeId`].
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all custom attributes.
- `fn len(self: &Self) -> usize` - Returns the number of custom attributes in this collection.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if this collection is empty.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_reflect::attributes::CustomAttributesBuilder

*Struct*

Builder for [`CustomAttributes`].

```
# use bevy_reflect::attributes::CustomAttributesBuilder;
let custom_attributes = CustomAttributesBuilder::new()
    .attribute("my attribute")
    .attribute(123)
    .build();
```

**Methods:**

- `fn new() -> Self` - Creates a new, empty builder.
- `fn attribute<T>(self: Self, value: T) -> Self` - Adds a single attribute to the builder.
- `fn build(self: Self) -> CustomAttributes` - Consumes the builder, returning the final [`CustomAttributes`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`




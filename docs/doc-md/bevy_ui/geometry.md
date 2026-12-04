**bevy_ui > geometry**

# Module: geometry

## Contents

**Structs**

- [`CornerRadius`](#cornerradius) - The horizontal and vertical radii of a rounded corner's elliptical arc.
- [`UiPosition`](#uiposition) - Responsive position relative to a UI node.
- [`UiRect`](#uirect) - A type which is commonly used to define margins, paddings and borders.

**Enums**

- [`Val`](#val) - Represents the possible value types for layout properties.
- [`ValArithmeticError`](#valarithmeticerror)
- [`ValParseError`](#valparseerror)

**Functions**

- [`auto`](#auto) - Returns a [`Val::Auto`] where the value is automatically determined
- [`em`](#em) - Returns a [`Val::Em`] representing a value proportional to the node's own font size, represented by an [`EmSize`] component.
- [`percent`](#percent) - Returns a [`Val::Percent`] representing a percentage of the parent node's length
- [`px`](#px) - Returns a [`Val::Px`] representing a value in logical pixels.
- [`rem`](#rem) - Returns a [`Val::Rem`] representing a value proportional to the root font size.
- [`vh`](#vh) - Returns a [`Val::Vh`] representing a percentage of the viewport height.
- [`vmax`](#vmax) - Returns a [`Val::VMax`] representing a percentage of the viewport's larger dimension.
- [`vmin`](#vmin) - Returns a [`Val::VMin`] representing a percentage of the viewport's smaller dimension.
- [`vw`](#vw) - Returns a [`Val::Vw`] representing a percentage of the viewport width.

**Traits**

- [`ValNum`](#valnum) - All the types that should be able to be used in the [`Val`] enum should implement this trait.

---

## bevy_ui::geometry::CornerRadius

*Struct*

The horizontal and vertical radii of a rounded corner's elliptical arc.
If one field is auto, the resolved radius will be circular and clamped to half the length of the node's shortest side.
If either field is zero, or both are auto, the node will have square corners.

# Example

```
# use bevy_math::{Vec2, Vec2Swizzles};
# use bevy_ui::{CornerRadius, Val};
# use bevy_text::{EmSize, RemSize};
let radius = Val::Px(10.0);
let size = Vec2::new(100.0, 50.0);
let viewport_size = Vec2::new(1920.0, 1080.0);
let em_size = EmSize(20.0);
let rem_size = RemSize(20.0);

let c1 = CornerRadius {
    x: radius,
    y: Val::ZERO,
};
let c2 = CornerRadius {
    x: Val::ZERO,
    y: radius,
};
let r = c1.resolve(1.0, size, viewport_size, em_size, rem_size);
assert_eq!(
    r,
    c2.resolve(1.0, size, viewport_size, em_size, rem_size).yx(),
);
assert_eq!(
    r,
    Vec2::new(10.0, 0.0),
);
```

**Fields:**
- `x: Val` - Responsive horizontal radius.
- `y: Val` - Responsive vertical radius.

**Methods:**

- `fn circular(radius: Val) -> Self` - Creates a circular corner radius, with `radius` resolved relative to the node's shortest side and clamped to half its length.
- `fn all(radius: Val) -> Self` - Creates a corner radius with the same `radius` on both axes.
- `fn new(x: Val, y: Val) -> Self` - Creates a corner radius with the given horizontal (`x`) and vertical (`y`) radii.
- `fn resolve(self: Self, scale_factor: f32, size: Vec2, viewport_size: Vec2, em_size: EmSize, rem_size: RemSize) -> Vec2` - Resolves this corner radius into horizontal and vertical radii in physical pixels.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(x: Val) -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **From**
  - `fn from([x, y]: [Val; 2]) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **From**
  - `fn from((x, y): (Val, Val)) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`



## bevy_ui::geometry::UiPosition

*Struct*

Responsive position relative to a UI node.

**Fields:**
- `anchor: bevy_math::Vec2` - Normalized anchor point
- `x: Val` - Responsive horizontal position relative to the anchor point
- `y: Val` - Responsive vertical position relative to the anchor point

**Methods:**

- `fn anchor(anchor: Vec2) -> Self` - Position at the given normalized anchor point
- `fn new(anchor: Vec2, x: Val, y: Val) -> Self` - Create a new position
- `fn at(self: Self, x: Val, y: Val) -> Self` - Creates a position from self with the given `x` and `y` coordinates
- `fn at_x(self: Self, x: Val) -> Self` - Creates a position from self with the given `x` coordinate
- `fn at_y(self: Self, y: Val) -> Self` - Creates a position from self with the given `y` coordinate
- `fn at_px(self: Self, x: f32, y: f32) -> Self` - Creates a position in logical pixels from self with the given `x` and `y` coordinates
- `fn at_percent(self: Self, x: f32, y: f32) -> Self` - Creates a percentage position from self with the given `x` and `y` coordinates
- `fn with_anchor(self: Self, anchor: Vec2) -> Self` - Creates a position from self with the given `anchor` point
- `fn top_left(x: Val, y: Val) -> Self` - Position relative to the top-left corner
- `fn left(x: Val, y: Val) -> Self` - Position relative to the left edge
- `fn bottom_left(x: Val, y: Val) -> Self` - Position relative to the bottom-left corner
- `fn top(x: Val, y: Val) -> Self` - Position relative to the top edge
- `fn center(x: Val, y: Val) -> Self` - Position relative to the center
- `fn bottom(x: Val, y: Val) -> Self` - Position relative to the bottom edge
- `fn top_right(x: Val, y: Val) -> Self` - Position relative to the top-right corner
- `fn right(x: Val, y: Val) -> Self` - Position relative to the right edge
- `fn bottom_right(x: Val, y: Val) -> Self` - Position relative to the bottom-right corner
- `fn resolve(self: Self, scale_factor: f32, physical_size: Vec2, physical_target_size: Vec2, em_size: EmSize, rem_size: RemSize) -> Vec2` - Resolves the `Position` into physical coordinates.

**Traits:** Copy

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **From**
  - `fn from(x: Val) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **From**
  - `fn from((x, y): (Val, Val)) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`



## bevy_ui::geometry::UiRect

*Struct*

A type which is commonly used to define margins, paddings and borders.

# Examples

## Margin

A margin is used to create space around UI elements, outside of any defined borders.

```
# use bevy_ui::{UiRect, Val};
#
let margin = UiRect::all(Val::Auto); // Centers the UI element
```

## Padding

A padding is used to create space around UI elements, inside of any defined borders.

```
# use bevy_ui::{UiRect, Val};
#
let padding = UiRect {
    left: Val::Px(10.0),
    right: Val::Px(20.0),
    top: Val::Px(30.0),
    bottom: Val::Px(40.0),
};
```

## Borders

A border is used to define the width of the border of a UI element.

```
# use bevy_ui::{UiRect, Val};
#
let border = UiRect {
    left: Val::Px(10.0),
    right: Val::Px(20.0),
    top: Val::Px(30.0),
    bottom: Val::Px(40.0),
};
```

**Fields:**
- `left: Val` - The value corresponding to the left side of the UI rect.
- `right: Val` - The value corresponding to the right side of the UI rect.
- `top: Val` - The value corresponding to the top side of the UI rect.
- `bottom: Val` - The value corresponding to the bottom side of the UI rect.

**Methods:**

- `fn new(left: Val, right: Val, top: Val, bottom: Val) -> Self` - Creates a new [`UiRect`] from the values specified.
- `fn all(value: Val) -> Self` - Creates a new [`UiRect`] where all sides have the same value.
- `fn px(left: f32, right: f32, top: f32, bottom: f32) -> Self` - Creates a new [`UiRect`] from the values specified in logical pixels.
- `fn percent(left: f32, right: f32, top: f32, bottom: f32) -> Self` - Creates a new [`UiRect`] from the values specified in percentages.
- `fn horizontal(value: Val) -> Self` - Creates a new [`UiRect`] where `left` and `right` take the given value,
- `fn vertical(value: Val) -> Self` - Creates a new [`UiRect`] where `top` and `bottom` take the given value,
- `fn axes(horizontal: Val, vertical: Val) -> Self` - Creates a new [`UiRect`] where both `left` and `right` take the value of `horizontal`, and both `top` and `bottom` take the value of `vertical`.
- `fn left(left: Val) -> Self` - Creates a new [`UiRect`] where `left` takes the given value, and
- `fn right(right: Val) -> Self` - Creates a new [`UiRect`] where `right` takes the given value,
- `fn top(top: Val) -> Self` - Creates a new [`UiRect`] where `top` takes the given value,
- `fn bottom(bottom: Val) -> Self` - Creates a new [`UiRect`] where `bottom` takes the given value,
- `fn with_left(self: Self, left: Val) -> Self` - Returns the [`UiRect`] with its `left` field set to the given value.
- `fn with_right(self: Self, right: Val) -> Self` - Returns the [`UiRect`] with its `right` field set to the given value.
- `fn with_top(self: Self, top: Val) -> Self` - Returns the [`UiRect`] with its `top` field set to the given value.
- `fn with_bottom(self: Self, bottom: Val) -> Self` - Returns the [`UiRect`] with its `bottom` field set to the given value.

**Traits:** Copy

**Trait Implementations:**

- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **From**
  - `fn from(value: Val) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_ui::geometry::Val

*Enum*

Represents the possible value types for layout properties.

This enum allows specifying values for various [`Node`](crate::Node) properties in different units,
such as logical pixels, percentages, or automatically determined values.

`Val` also implements [`core::str::FromStr`] to allow parsing values from strings in the format `#.#px`. Whitespaces between the value and unit is allowed. The following units are supported:
* `px`: logical pixels
* `%`: percentage
* `vw`: percentage of the viewport width
* `vh`: percentage of the viewport height
* `vmin`: percentage of the viewport's smaller dimension
* `vmax`: percentage of the viewport's larger dimension

Additionally, `auto` will be parsed as [`Val::Auto`].

**Variants:**
- `Auto` - Automatically determine the value based on the context and other [`Node`](crate::Node) properties.
- `Px(f32)` - Set this value in logical pixels.
- `Percent(f32)` - Set the value as a percentage of its parent node's length along a specific axis.
- `Vw(f32)` - Set this value in percent of the viewport width
- `Vh(f32)` - Set this value in percent of the viewport height
- `VMin(f32)` - Set this value in percent of the viewport's smaller dimension.
- `VMax(f32)` - Set this value in percent of the viewport's larger dimension.
- `Em(f32)` - Set this value as a multiple of the node's own font size.
- `Rem(f32)` - Set this value as a multiple of the root font size.

**Methods:**

- `fn left(self: Self) -> UiRect` - Returns a [`UiRect`] with its `left` equal to this value,
- `fn right(self: Self) -> UiRect` - Returns a [`UiRect`] with its `right` equal to this value,
- `fn top(self: Self) -> UiRect` - Returns a [`UiRect`] with its `top` equal to this value,
- `fn bottom(self: Self) -> UiRect` - Returns a [`UiRect`] with its `bottom` equal to this value,
- `fn all(self: Self) -> UiRect` - Returns a [`UiRect`] with all its fields equal to this value.
- `fn horizontal(self: Self) -> UiRect` - Returns a [`UiRect`] with all its `left` and `right` equal to this value,
- `fn vertical(self: Self) -> UiRect` - Returns a [`UiRect`] with all its `top` and `bottom` equal to this value,
- `fn try_add(self: Self, val: Val) -> Result<Val, ValArithmeticError>` - Try to add two `Val`s.
- `fn try_sub(self: Self, val: Val) -> Result<Val, ValArithmeticError>` - Try to subtract one `Val` from another.
- `fn resolve(self: Self, scale_factor: f32, physical_base_value: f32, physical_target_size: Vec2, em_size: EmSize, rem_size: RemSize) -> Result<f32, ValArithmeticError>` - Resolves this [`Val`] to a value in physical pixels from the given `scale_factor`, `physical_base_value`,

**Traits:** Copy

**Trait Implementations:**

- **TryStableInterpolate**
  - `fn try_interpolate_stable(self: &Self, other: &Self, t: f32) -> Result<Self, <Self as >::Error>` - # Example
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Default**
  - `fn default() -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`



## bevy_ui::geometry::ValArithmeticError

*Enum*

**Variants:**
- `NonEvaluable`
- `IncompatibleUnits`

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ui::geometry::ValNum

*Trait*

All the types that should be able to be used in the [`Val`] enum should implement this trait.

Instead of just implementing `Into<Val>` a custom trait is added.
This is done in order to prevent having to define a default unit, which could lead to confusion especially for newcomers.

**Methods:**

- `val_num_f32`: Called by the [`Val`] helper functions to convert the implementing type to an `f32` that can



## bevy_ui::geometry::ValParseError

*Enum*

**Variants:**
- `UnitMissing`
- `ValueMissing`
- `InvalidValue`
- `InvalidUnit`

**Traits:** Eq, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ui::geometry::auto

*Function*

Returns a [`Val::Auto`] where the value is automatically determined
based on the context and other [`Node`](crate::Node) properties.

```rust
fn auto() -> Val
```



## bevy_ui::geometry::em

*Function*

Returns a [`Val::Em`] representing a value proportional to the node's own font size, represented by an [`EmSize`] component.

```rust
fn em<T>(value: T) -> Val
```



## bevy_ui::geometry::percent

*Function*

Returns a [`Val::Percent`] representing a percentage of the parent node's length
along a specific axis.

If the UI node has no parent, the percentage is based on the window's length
along that axis.

Axis rules:
* For `flex_basis`, the percentage is relative to the main-axis length determined by the `flex_direction`.
* For `gap`, `min_size`, `size`, and `max_size`:
  - `width` is relative to the parent's width.
  - `height` is relative to the parent's height.
* For `margin`, `padding`, and `border` values: the percentage is relative to the parent's width.
* For positions, `left` and `right` are relative to the parent's width, while `bottom` and `top` are relative to the parent's height.

```rust
fn percent<T>(value: T) -> Val
```



## bevy_ui::geometry::px

*Function*

Returns a [`Val::Px`] representing a value in logical pixels.

```rust
fn px<T>(value: T) -> Val
```



## bevy_ui::geometry::rem

*Function*

Returns a [`Val::Rem`] representing a value proportional to the root font size.

```rust
fn rem<T>(value: T) -> Val
```



## bevy_ui::geometry::vh

*Function*

Returns a [`Val::Vh`] representing a percentage of the viewport height.

```rust
fn vh<T>(value: T) -> Val
```



## bevy_ui::geometry::vmax

*Function*

Returns a [`Val::VMax`] representing a percentage of the viewport's larger dimension.

```rust
fn vmax<T>(value: T) -> Val
```



## bevy_ui::geometry::vmin

*Function*

Returns a [`Val::VMin`] representing a percentage of the viewport's smaller dimension.

```rust
fn vmin<T>(value: T) -> Val
```



## bevy_ui::geometry::vw

*Function*

Returns a [`Val::Vw`] representing a percentage of the viewport width.

```rust
fn vw<T>(value: T) -> Val
```




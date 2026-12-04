**taffy > style > available_space**

# Module: style::available_space

## Contents

**Enums**

- [`AvailableSpace`](#availablespace) - The amount of space available to a node in a given axis

---

## taffy::style::available_space::AvailableSpace

*Enum*

The amount of space available to a node in a given axis
<https://www.w3.org/TR/css-sizing-3/#available>

**Variants:**
- `Definite(f32)` - The amount of space available is the specified number of pixels
- `MinContent` - The amount of space available is indefinite and the node should be laid out under a min-content constraint
- `MaxContent` - The amount of space available is indefinite and the node should be laid out under a max-content constraint

**Methods:**

- `fn is_definite(self: Self) -> bool` - Returns true for definite values, else false
- `fn into_option(self: Self) -> Option<f32>` - Convert to Option
- `fn unwrap_or(self: Self, default: f32) -> f32` - Return the definite value or a default value
- `fn unwrap(self: Self) -> f32` - Return the definite value. Panic is the value is not definite.
- `fn or(self: Self, default: AvailableSpace) -> AvailableSpace` - Return self if definite or a default value
- `fn or_else<impl FnOnce() -> AvailableSpace>(self: Self, default_cb: impl Trait) -> AvailableSpace` - Return self if definite or a the result of the default value callback
- `fn unwrap_or_else<impl FnOnce() -> f32>(self: Self, default_cb: impl Trait) -> f32` - Return the definite value or the result of the default value callback
- `fn maybe_set(self: Self, value: Option<f32>) -> AvailableSpace` - If passed value is Some then return AvailableSpace::Definite containing that value, else return self
- `fn map_definite_value<impl FnOnce(f32) -> f32>(self: Self, map_function: impl Trait) -> AvailableSpace` - If passed value is Some then return AvailableSpace::Definite containing that value, else return self
- `fn compute_free_space(self: &Self, used_space: f32) -> f32` - Compute free_space given the passed used_space
- `fn is_roughly_equal(self: Self, other: AvailableSpace) -> bool` - Compare equality with another AvailableSpace, treating definite values

**Traits:** TaffyMinContent, Copy, TaffyMaxContent, TaffyZero

**Trait Implementations:**

- **From**
  - `fn from(option: Option<f32>) -> Self`
- **MaybeMath**
  - `fn maybe_min(self: Self, rhs: f32) -> AvailableSpace`
  - `fn maybe_max(self: Self, rhs: f32) -> AvailableSpace`
  - `fn maybe_clamp(self: Self, min: f32, max: f32) -> AvailableSpace`
  - `fn maybe_add(self: Self, rhs: f32) -> AvailableSpace`
  - `fn maybe_sub(self: Self, rhs: f32) -> AvailableSpace`
- **From**
  - `fn from(value: f32) -> Self`
- **MaybeMath**
  - `fn maybe_min(self: Self, rhs: Option<f32>) -> AvailableSpace`
  - `fn maybe_max(self: Self, rhs: Option<f32>) -> AvailableSpace`
  - `fn maybe_clamp(self: Self, min: Option<f32>, max: Option<f32>) -> AvailableSpace`
  - `fn maybe_add(self: Self, rhs: Option<f32>) -> AvailableSpace`
  - `fn maybe_sub(self: Self, rhs: Option<f32>) -> AvailableSpace`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`




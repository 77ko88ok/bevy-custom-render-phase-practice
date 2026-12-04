**gilrs > ev > state**

# Module: ev::state

## Contents

**Structs**

- [`AxisData`](#axisdata) - Information about axis stored in `State`.
- [`AxisDataIter`](#axisdataiter) - Iterator over `AxisData`.
- [`ButtonData`](#buttondata) - Information about button stored in `State`.
- [`ButtonDataIter`](#buttondataiter) - Iterator over `ButtonData`.
- [`GamepadState`](#gamepadstate) - Cached gamepad state.

---

## gilrs::ev::state::AxisData

*Struct*

Information about axis stored in `State`.

**Methods:**

- `fn value(self: &Self) -> f32` - Returns value of axis. Value can be in the range \[-1.0, 1.0\].
- `fn counter(self: &Self) -> u64` - Returns value of counter when axis value last changed.
- `fn timestamp(self: &Self) -> SystemTime` - Returns when axis value last changed.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs::ev::state::AxisDataIter

*Struct*

Iterator over `AxisData`.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## gilrs::ev::state::ButtonData

*Struct*

Information about button stored in `State`.

**Methods:**

- `fn is_pressed(self: &Self) -> bool` - Returns `true` if button is pressed.
- `fn value(self: &Self) -> f32` - Returns value of button. Value can be in the range \[0.0, 1.0\].
- `fn is_repeating(self: &Self) -> bool` - Returns `true` if button is repeating.
- `fn counter(self: &Self) -> u64` - Returns value of counter when button state last changed.
- `fn timestamp(self: &Self) -> SystemTime` - Returns when button state last changed.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ev::state::ButtonDataIter

*Struct*

Iterator over `ButtonData`.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## gilrs::ev::state::GamepadState

*Struct*

Cached gamepad state.

**Methods:**

- `fn is_pressed(self: &Self, btn: Code) -> bool` - Returns `true` if given button is pressed. Returns `false` if there is no information about
- `fn value(self: &Self, el: Code) -> f32` - Returns value of `el` or 0.0 when there is no information about it. `el` can be either axis
- `fn buttons(self: &Self) -> ButtonDataIter` - Iterate over buttons data.
- `fn axes(self: &Self) -> AxisDataIter` - Iterate over axes data.
- `fn button_data(self: &Self, btn: Code) -> Option<&ButtonData>` - Returns button state and when it changed.
- `fn axis_data(self: &Self, axis: Code) -> Option<&AxisData>` - Returns axis state and when it changed.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




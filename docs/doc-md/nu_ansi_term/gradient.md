**nu_ansi_term > gradient**

# Module: gradient

## Contents

**Structs**

- [`Gradient`](#gradient) - Linear color gradient between two color stops

**Enums**

- [`TargetGround`](#targetground)

**Functions**

- [`build_all_gradient_text`](#build_all_gradient_text)

**Traits**

- [`ANSIColorCode`](#ansicolorcode)

---

## nu_ansi_term::gradient::ANSIColorCode

*Trait*

**Methods:**

- `ansi_color_code`



## nu_ansi_term::gradient::Gradient

*Struct*

Linear color gradient between two color stops

**Fields:**
- `start: crate::rgb::Rgb` - Start Color of Gradient
- `end: crate::rgb::Rgb` - End Color of Gradient

**Methods:**

- `fn new(start: Rgb, end: Rgb) -> Self` - Creates a new [Gradient] with two [Rgb] colors, `start` and `end`
- `fn from_color_rgb(start: Color, end: Color) -> Self`
- `fn at(self: &Self, t: f32) -> Rgb` - Computes the [Rgb] color between `start` and `end` for `t`
- `fn reverse(self: &Self) -> Self` - Returns the reverse of `self`
- `fn build(self: &Self, text: &str, target: TargetGround) -> String`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## nu_ansi_term::gradient::TargetGround

*Enum*

**Variants:**
- `Foreground`
- `Background`

**Methods:**

- `fn code(self: &Self) -> u8`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## nu_ansi_term::gradient::build_all_gradient_text

*Function*

```rust
fn build_all_gradient_text(text: &str, foreground: Gradient, background: Gradient) -> alloc::string::String
```




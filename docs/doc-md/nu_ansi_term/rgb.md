**nu_ansi_term > rgb**

# Module: rgb

## Contents

**Structs**

- [`Rgb`](#rgb)

---

## nu_ansi_term::rgb::Rgb

*Struct*

**Fields:**
- `r: u8` - Red
- `g: u8` - Green
- `b: u8` - Blue

**Methods:**

- `fn new(r: u8, g: u8, b: u8) -> Self` - Creates a new [Rgb] color
- `fn from_hex(hex: u32) -> Self` - Creates a new [Rgb] color with a hex code
- `fn from_hex_string(hex: String) -> Self`
- `fn from_f32(r: f32, g: f32, b: f32) -> Self` - Creates a new [Rgb] color with three [f32] values
- `fn gray(x: u8) -> Self` - Creates a grayscale [Rgb] color
- `fn gray_f32(x: f32) -> Self` - Creates a grayscale [Rgb] color with a [f32] value
- `fn lerp(self: &Self, other: Self, t: f32) -> Self` - Computes the linear interpolation between `self` and `other` for `t`

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from((r, g, b): (u8, u8, u8)) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Rgb) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: &Rgb) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: &Rgb) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: &f32) -> <Self as >::Output`
- **ANSIColorCode**
  - `fn ansi_color_code(self: &Self, target: TargetGround) -> String`
- **Add**
  - `fn add(self: Self, rhs: Rgb) -> <Self as >::Output`
- **From**
  - `fn from((r, g, b): (f32, f32, f32)) -> Self`




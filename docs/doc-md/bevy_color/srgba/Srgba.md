**bevy_color > srgba > Srgba**

# Module: srgba::Srgba

## Contents

**Functions**

- [`hex`](#hex) - New `Srgba` from a CSS-style hexadecimal string.
- [`new`](#new) - Construct a new [`Srgba`] color from components.
- [`rgb_u8`](#rgb_u8) - New `Srgba` from sRGB colorspace.
- [`rgba_u8`](#rgba_u8) - New `Srgba` from sRGB colorspace.

---

## bevy_color::srgba::Srgba::hex

*Function*

New `Srgba` from a CSS-style hexadecimal string.

# Examples

```
# use bevy_color::Srgba;
let color = Srgba::hex("FF00FF").unwrap(); // fuchsia
let color = Srgba::hex("FF00FF7F").unwrap(); // partially transparent fuchsia

// A standard hex color notation is also available
assert_eq!(Srgba::hex("#FFFFFF").unwrap(), Srgba::new(1.0, 1.0, 1.0, 1.0));
```

```rust
fn hex<T>(hex: T) -> Result<Self, HexColorError>
```



## bevy_color::srgba::Srgba::new

*Function*

Construct a new [`Srgba`] color from components.

# Arguments

* `red` - Red channel. [0.0, 1.0]
* `green` - Green channel. [0.0, 1.0]
* `blue` - Blue channel. [0.0, 1.0]
* `alpha` - Alpha channel. [0.0, 1.0]

```rust
fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Self
```



## bevy_color::srgba::Srgba::rgb_u8

*Function*

New `Srgba` from sRGB colorspace.

# Arguments

* `r` - Red channel. [0, 255]
* `g` - Green channel. [0, 255]
* `b` - Blue channel. [0, 255]

See also [`Srgba::new`], [`Srgba::rgba_u8`], [`Srgba::hex`].

```rust
fn rgb_u8(r: u8, g: u8, b: u8) -> Self
```



## bevy_color::srgba::Srgba::rgba_u8

*Function*

New `Srgba` from sRGB colorspace.

# Arguments

* `r` - Red channel. [0, 255]
* `g` - Green channel. [0, 255]
* `b` - Blue channel. [0, 255]
* `a` - Alpha channel. [0, 255]

See also [`Srgba::new`], [`Srgba::rgb_u8`], [`Srgba::hex`].

```rust
fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Self
```




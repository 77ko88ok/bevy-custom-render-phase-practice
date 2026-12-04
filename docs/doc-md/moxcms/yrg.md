**moxcms > yrg**

# Module: yrg

## Contents

**Structs**

- [`Ych`](#ych) - Structure for cone form of Yrg colorspace
- [`Yrg`](#yrg) - Structure for Yrg colorspace

**Functions**

- [`cie_y_1931_to_cie_y_2006`](#cie_y_1931_to_cie_y_2006)

---

## moxcms::yrg::Ych

*Struct*

Structure for cone form of Yrg colorspace

**Fields:**
- `y: f32`
- `c: f32`
- `h: f32`

**Methods:**

- `fn new(y: f32, c: f32, h: f32) -> Self`
- `fn from_yrg(yrg: Yrg) -> Self`
- `fn to_yrg(self: &Self) -> Yrg`

**Traits:** Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## moxcms::yrg::Yrg

*Struct*

Structure for Yrg colorspace

Kirk Yrg 2021.

**Fields:**
- `y: f32`
- `r: f32`
- `g: f32`

**Methods:**

- `fn new(y: f32, r: f32, g: f32) -> Yrg`
- `fn from_xyz(xyz: Xyz) -> Self` - Convert [Xyz] D65 to [Yrg]
- `fn to_xyz(self: &Self) -> Xyz`

**Traits:** Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## moxcms::yrg::cie_y_1931_to_cie_y_2006

*Function*

```rust
fn cie_y_1931_to_cie_y_2006(x: f32) -> f32
```




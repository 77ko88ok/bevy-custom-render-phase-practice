**moxcms > lab**

# Module: lab

## Contents

**Structs**

- [`Lab`](#lab) - Holds CIE LAB values

---

## moxcms::lab::Lab

*Struct*

Holds CIE LAB values

**Fields:**
- `l: f32` - `l`: lightness component (0 to 100)
- `a: f32` - `a`: green (negative) and red (positive) component.
- `b: f32` - `b`: blue (negative) and yellow (positive) component

**Methods:**

- `fn new(l: f32, a: f32, b: f32) -> Self` - Create a new CIELAB color.
- `fn from_pcs_xyz(xyz: Xyz) -> Self` - Converts to CIE Lab from CIE XYZ for PCS encoding
- `fn from_xyz(xyz: Xyz) -> Self` - Converts to CIE Lab from CIE XYZ
- `fn to_pcs_xyz(self: Self) -> Xyz` - Converts CIE [Lab] into CIE [Xyz] for PCS encoding
- `fn to_xyz(self: Self) -> Xyz` - Converts CIE [Lab] into CIE [Xyz]
- `fn desaturate_pcs(self: Self) -> Lab` - Desaturates out of gamut PCS encoded LAB

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`




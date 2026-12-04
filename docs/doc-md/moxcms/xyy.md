**moxcms > xyy**

# Module: xyy

## Contents

**Structs**

- [`XyY`](#xyy) - Holds CIE XyY representation

**Traits**

- [`XyYRepresentable`](#xyyrepresentable)

---

## moxcms::xyy::XyY

*Struct*

Holds CIE XyY representation

**Fields:**
- `x: f64`
- `y: f64`
- `yb: f64`

**Methods:**

- `fn new(x: f64, y: f64, yb: f64) -> Self`
- `fn to_xyz(self: Self) -> Xyz`
- `fn to_xyzd(self: Self) -> Xyzd`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **XyYRepresentable**
  - `fn to_xyy(self: Self) -> XyY`



## moxcms::xyy::XyYRepresentable

*Trait*

**Methods:**

- `to_xyy`




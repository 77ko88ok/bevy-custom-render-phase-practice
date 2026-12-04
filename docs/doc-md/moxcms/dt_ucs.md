**moxcms > dt_ucs**

# Module: dt_ucs

## Contents

**Structs**

- [`DtUchHcb`](#dtuchhcb) - Darktable HCB ( Darktable Uniform Color Space )
- [`DtUchHsb`](#dtuchhsb) - Darktable UCS HSB ( Darktable Uniform Color Space )
- [`DtUchJch`](#dtuchjch) - Darktable UCS JCH ( Darktable Uniform Color Space )

---

## moxcms::dt_ucs::DtUchHcb

*Struct*

Darktable HCB ( Darktable Uniform Color Space )

**Fields:**
- `h: f32`
- `c: f32`
- `b: f32`

**Methods:**

- `fn new(h: f32, c: f32, b: f32) -> DtUchHcb`
- `fn from_jch(jch: DtUchJch) -> DtUchHcb`
- `fn to_jch(self: &Self) -> DtUchJch`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::dt_ucs::DtUchHsb

*Struct*

Darktable UCS HSB ( Darktable Uniform Color Space )

**Fields:**
- `h: f32`
- `s: f32`
- `b: f32`

**Methods:**

- `fn new(h: f32, s: f32, b: f32) -> DtUchHsb`
- `fn from_jch(jch: DtUchJch) -> DtUchHsb`
- `fn to_jch(self: &Self) -> DtUchJch`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::dt_ucs::DtUchJch

*Struct*

Darktable UCS JCH ( Darktable Uniform Color Space )

**Fields:**
- `j: f32`
- `c: f32`
- `h: f32`

**Methods:**

- `fn new(j: f32, c: f32, h: f32) -> DtUchJch`
- `fn from_xyz(xyz: Xyz) -> DtUchJch`
- `fn to_xyz(self: &Self) -> Xyz`
- `fn from_xyy(xyy: [f32; 3]) -> DtUchJch`
- `fn to_xyy(self: &Self) -> [f32; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`




**skrifa > outline > autohint > metrics > blues**

# Module: outline::autohint::metrics::blues

## Contents

**Structs**

- [`BlueZones`](#bluezones) - Defines the zone(s) that are associated with a blue value.
- [`ScaledBlue`](#scaledblue) - A scaled alignment zone.
- [`UnscaledBlue`](#unscaledblue) - An unscaled alignment zone.

---

## skrifa::outline::autohint::metrics::blues::BlueZones

*Struct*

Defines the zone(s) that are associated with a blue value.

**Tuple Struct**: `()`

**Methods:**

- `fn contains(self: Self, other: Self) -> bool`
- `fn is_top(self: Self) -> bool`
- `fn is_sub_top(self: Self) -> bool`
- `fn is_neutral(self: Self) -> bool`
- `fn is_x_height(self: Self) -> bool`
- `fn retain_top_like_or_neutral(self: Self) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> <Self as >::Output`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`



## skrifa::outline::autohint::metrics::blues::ScaledBlue

*Struct*

A scaled alignment zone.

**Fields:**
- `position: super::ScaledWidth` - Scaled position of the blue.
- `overshoot: super::ScaledWidth` - Scaled overshoot for the blue.
- `zones: BlueZones` - Active zones for this blue.
- `is_active: bool` - True if the blue is active.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::autohint::metrics::blues::UnscaledBlue

*Struct*

An unscaled alignment zone.

**Fields:**
- `position: i32` - Position of the blue.
- `overshoot: i32` - Overshoot value of the blue.
- `ascender: i32` - Maximum extent of outlines used to compute this blue.
- `descender: i32` - Minimum extent of outlines used to compute this blue.
- `zones: BlueZones` - Active zones for this blue.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`




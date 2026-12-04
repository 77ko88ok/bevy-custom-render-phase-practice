**bevy_shape**

# Module: bevy_shape

## Contents

**Modules**

- [`prelude`](#prelude) - The shape prelude.
- [`sampling`](#sampling) - This module contains tools related to random sampling `bevy_shape`s.

**Enums**

- [`WindingOrder`](#windingorder) - The winding order for a set of points

**Traits**

- [`Measured2d`](#measured2d) - A trait for getting measurements of 2D shapes
- [`Measured3d`](#measured3d) - A trait for getting measurements of 3D shapes
- [`Primitive2d`](#primitive2d) - A marker trait for 2D primitives
- [`Primitive3d`](#primitive3d) - A marker trait for 3D primitives

---

## bevy_shape::Measured2d

*Trait*

A trait for getting measurements of 2D shapes

**Methods:**

- `perimeter`: Get the perimeter of the shape
- `area`: Get the area of the shape



## bevy_shape::Measured3d

*Trait*

A trait for getting measurements of 3D shapes

**Methods:**

- `area`: Get the surface area of the shape
- `volume`: Get the volume of the shape



## bevy_shape::Primitive2d

*Trait*

A marker trait for 2D primitives



## bevy_shape::Primitive3d

*Trait*

A marker trait for 3D primitives



## bevy_shape::WindingOrder

*Enum*

The winding order for a set of points

**Variants:**
- `Clockwise` - A clockwise winding order
- `CounterClockwise` - A counterclockwise winding order
- `Invalid` - An invalid winding order indicating that it could not be computed reliably.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## Module: prelude

The shape prelude.

This includes all primitive shape types in this crate, re-exported for your convenience.



## Module: sampling

This module contains tools related to random sampling `bevy_shape`s.

To use this, the "rand" feature must be enabled.




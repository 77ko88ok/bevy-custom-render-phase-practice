**zeno > command**

# Module: command

## Contents

**Structs**

- [`PointsCommands`](#pointscommands)
- [`TransformCommands`](#transformcommands)

**Enums**

- [`Command`](#command) - Path command.
- [`Verb`](#verb) - Action of a path command.

---

## zeno::command::Command

*Enum*

Path command.

**Variants:**
- `MoveTo(super::geometry::Point)` - Begins a new subpath at the specified point.
- `LineTo(super::geometry::Point)` - A straight line from the previous point to the specified point.
- `CurveTo(super::geometry::Point, super::geometry::Point, super::geometry::Point)` - A cubic bezier curve from the previous point to the final point with
- `QuadTo(super::geometry::Point, super::geometry::Point)` - A quadratic curve from the previous point to the final point with one
- `Close` - Closes a subpath, connecting the final point to the initial point.

**Methods:**

- `fn verb(self: &Self) -> Verb` - Returns the associated verb for the command.
- `fn transform(self: &Self, transform: &Transform) -> Self` - Returns the result of a transformation matrix applied to the command.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::command::PointsCommands

*Struct*

**Generic Parameters:**
- 'a



## zeno::command::TransformCommands

*Struct*

**Generic Parameters:**
- D

**Fields:**
- `data: D`
- `transform: super::geometry::Transform`



## zeno::command::Verb

*Enum*

Action of a path command.

**Variants:**
- `MoveTo`
- `LineTo`
- `CurveTo`
- `QuadTo`
- `Close`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`




**zeno > traversal**

# Module: traversal

## Contents

**Structs**

- [`Vertices`](#vertices) - An iterator over the vertices of a path.
- [`Walk`](#walk) - An iterator like type that walks along a path by arbitrary steps.

**Enums**

- [`Vertex`](#vertex) - A vertex of a path.

---

## zeno::traversal::Vertex

*Enum*

A vertex of a path.

**Variants:**
- `Start(Point, Vector)` - The start point and direction of a subpath.
- `Middle(Vector, Point, Vector)` - The incoming direction, location, and outgoing direction of an
- `End(Vector, Point, bool)` - The incoming direction and location of the final vertex in a subpath.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::traversal::Vertices

*Struct*

An iterator over the vertices of a path.

**Generic Parameters:**
- D

**Methods:**

- `fn with_transform<impl PathData<Commands = D>>(data: impl Trait, transform: Transform) -> Self` - Creates a new iterator over the vertices of a transformed path.
- `fn new<impl PathData<Commands = D>>(data: impl Trait) -> Self` - Creates a new iterator over the vertices of a path.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zeno::traversal::Walk

*Struct*

An iterator like type that walks along a path by arbitrary steps.

**Generic Parameters:**
- D

**Methods:**

- `fn with_transform<impl PathData<Commands = D>>(data: impl Trait, transform: Transform) -> Self` - Creates a new iterator like type that steps along a transformed path by arbitrary distances.
- `fn new<impl PathData<Commands = D>>(data: impl Trait) -> Self` - Creates a new iterator like type that steps along a path by arbitrary distances.
- `fn step(self: & mut Self, distance: f32) -> Option<(Point, Vector)>` - Steps by the specified distance and returns the point at the new
- `fn remaining(self: &Self) -> f32` - Returns the remaining distance available to walk on the path.




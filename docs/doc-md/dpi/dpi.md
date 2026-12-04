**dpi**

# Module: dpi

## Contents

**Structs**

- [`LogicalInsets`](#logicalinsets) - The logical distance between the edges of two rectangles.
- [`LogicalPosition`](#logicalposition) - A position represented in logical pixels.
- [`LogicalSize`](#logicalsize) - A size represented in logical pixels.
- [`LogicalUnit`](#logicalunit) - A logical pixel unit.
- [`PhysicalInsets`](#physicalinsets) - The physical distance between the edges of two rectangles.
- [`PhysicalPosition`](#physicalposition) - A position represented in physical pixels.
- [`PhysicalSize`](#physicalsize) - A size represented in physical pixels.
- [`PhysicalUnit`](#physicalunit) - A physical pixel unit.

**Enums**

- [`Insets`](#insets) - Insets that are either physical or logical.
- [`PixelUnit`](#pixelunit) - A pixel unit that's either physical or logical.
- [`Position`](#position) - A position that's either physical or logical.
- [`Size`](#size) - A size that's either physical or logical.

**Functions**

- [`validate_scale_factor`](#validate_scale_factor) - Checks that the scale factor is a normal positive `f64`.

**Traits**

- [`Pixel`](#pixel)

---

## dpi::Insets

*Enum*

Insets that are either physical or logical.

**Variants:**
- `Physical(PhysicalInsets<u32>)`
- `Logical(LogicalInsets<f64>)`

**Methods:**

- `fn new<S>(insets: S) -> Self`
- `fn to_logical<P>(self: &Self, scale_factor: f64) -> LogicalInsets<P>`
- `fn to_physical<P>(self: &Self, scale_factor: f64) -> PhysicalInsets<P>`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(insets: LogicalInsets<P>) -> Self`
- **From**
  - `fn from(insets: PhysicalInsets<P>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## dpi::LogicalInsets

*Struct*

The logical distance between the edges of two rectangles.

**Generic Parameters:**
- P

**Fields:**
- `top: P` - The distance to the top edge.
- `left: P` - The distance to the left edge.
- `bottom: P` - The distance to the bottom edge.
- `right: P` - The distance to the right edge.

**Methods:**

- `fn from_physical<T, X>(physical: T, scale_factor: f64) -> Self`
- `fn to_physical<X>(self: &Self, scale_factor: f64) -> PhysicalInsets<X>`
- `fn cast<X>(self: &Self) -> LogicalInsets<X>`
- `fn new(top: P, left: P, bottom: P, right: P) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## dpi::LogicalPosition

*Struct*

A position represented in logical pixels.

The position is stored as floats, so please be careful. Casting floats to integers truncates the
fractional part, which can cause noticeable issues. To help with that, an `Into<(i32, i32)>`
implementation is provided which does the rounding for you.

**Generic Parameters:**
- P

**Fields:**
- `x: P`
- `y: P`

**Methods:**

- `fn new(x: P, y: P) -> Self`
- `fn from_physical<T, X>(physical: T, scale_factor: f64) -> Self`
- `fn to_physical<X>(self: &Self, scale_factor: f64) -> PhysicalPosition<X>`
- `fn cast<X>(self: &Self) -> LogicalPosition<X>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from([x, y]: [X; 2]) -> LogicalPosition<P>`
- **From**
  - `fn from((x, y): (X, X)) -> LogicalPosition<P>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## dpi::LogicalSize

*Struct*

A size represented in logical pixels.

**Generic Parameters:**
- P

**Fields:**
- `width: P`
- `height: P`

**Methods:**

- `fn new(width: P, height: P) -> Self`
- `fn from_physical<T, X>(physical: T, scale_factor: f64) -> Self`
- `fn to_physical<X>(self: &Self, scale_factor: f64) -> PhysicalSize<X>`
- `fn cast<X>(self: &Self) -> LogicalSize<X>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from([x, y]: [X; 2]) -> LogicalSize<P>`
- **From**
  - `fn from((x, y): (X, X)) -> LogicalSize<P>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## dpi::LogicalUnit

*Struct*

A logical pixel unit.

**Generic Parameters:**
- P

**Tuple Struct**: `(P)`

**Methods:**

- `fn from_physical<T, X>(physical: T, scale_factor: f64) -> Self`
- `fn to_physical<X>(self: &Self, scale_factor: f64) -> PhysicalUnit<X>`
- `fn cast<X>(self: &Self) -> LogicalUnit<X>`
- `fn new(v: P) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(v: X) -> LogicalUnit<P>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## dpi::PhysicalInsets

*Struct*

The physical distance between the edges of two rectangles.

**Generic Parameters:**
- P

**Fields:**
- `top: P` - The distance to the top edge.
- `left: P` - The distance to the left edge.
- `bottom: P` - The distance to the bottom edge.
- `right: P` - The distance to the right edge.

**Methods:**

- `fn from_logical<T, X>(logical: T, scale_factor: f64) -> Self`
- `fn to_logical<X>(self: &Self, scale_factor: f64) -> LogicalInsets<X>`
- `fn cast<X>(self: &Self) -> PhysicalInsets<X>`
- `fn new(top: P, left: P, bottom: P, right: P) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## dpi::PhysicalPosition

*Struct*

A position represented in physical pixels.

**Generic Parameters:**
- P

**Fields:**
- `x: P`
- `y: P`

**Methods:**

- `fn from_logical<T, X>(logical: T, scale_factor: f64) -> Self`
- `fn to_logical<X>(self: &Self, scale_factor: f64) -> LogicalPosition<X>`
- `fn cast<X>(self: &Self) -> PhysicalPosition<X>`
- `fn new(x: P, y: P) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from([x, y]: [X; 2]) -> PhysicalPosition<P>`
- **From**
  - `fn from((x, y): (X, X)) -> PhysicalPosition<P>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## dpi::PhysicalSize

*Struct*

A size represented in physical pixels.

**Generic Parameters:**
- P

**Fields:**
- `width: P`
- `height: P`

**Methods:**

- `fn from_logical<T, X>(logical: T, scale_factor: f64) -> Self`
- `fn to_logical<X>(self: &Self, scale_factor: f64) -> LogicalSize<X>`
- `fn cast<X>(self: &Self) -> PhysicalSize<X>`
- `fn new(width: P, height: P) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from([x, y]: [X; 2]) -> PhysicalSize<P>`
- **From**
  - `fn from((x, y): (X, X)) -> PhysicalSize<P>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## dpi::PhysicalUnit

*Struct*

A physical pixel unit.

**Generic Parameters:**
- P

**Tuple Struct**: `(P)`

**Methods:**

- `fn from_logical<T, X>(logical: T, scale_factor: f64) -> Self`
- `fn to_logical<X>(self: &Self, scale_factor: f64) -> LogicalUnit<X>`
- `fn cast<X>(self: &Self) -> PhysicalUnit<X>`
- `fn new(v: P) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(v: X) -> PhysicalUnit<P>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## dpi::Pixel

*Trait*

**Methods:**

- `from_f64`
- `cast`



## dpi::PixelUnit

*Enum*

A pixel unit that's either physical or logical.

**Variants:**
- `Physical(PhysicalUnit<i32>)`
- `Logical(LogicalUnit<f64>)`

**Methods:**

- `fn new<S>(unit: S) -> PixelUnit`
- `fn to_logical<P>(self: &Self, scale_factor: f64) -> LogicalUnit<P>`
- `fn to_physical<P>(self: &Self, scale_factor: f64) -> PhysicalUnit<P>`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(unit: LogicalUnit<P>) -> PixelUnit`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(unit: PhysicalUnit<P>) -> PixelUnit`



## dpi::Position

*Enum*

A position that's either physical or logical.

**Variants:**
- `Physical(PhysicalPosition<i32>)`
- `Logical(LogicalPosition<f64>)`

**Methods:**

- `fn new<S>(position: S) -> Position`
- `fn to_logical<P>(self: &Self, scale_factor: f64) -> LogicalPosition<P>`
- `fn to_physical<P>(self: &Self, scale_factor: f64) -> PhysicalPosition<P>`

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(position: PhysicalPosition<P>) -> Position`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(position: LogicalPosition<P>) -> Position`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## dpi::Size

*Enum*

A size that's either physical or logical.

**Variants:**
- `Physical(PhysicalSize<u32>)`
- `Logical(LogicalSize<f64>)`

**Methods:**

- `fn new<S>(size: S) -> Size`
- `fn to_logical<P>(self: &Self, scale_factor: f64) -> LogicalSize<P>`
- `fn to_physical<P>(self: &Self, scale_factor: f64) -> PhysicalSize<P>`
- `fn clamp<S>(input: S, min: S, max: S, scale_factor: f64) -> Size`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(size: PhysicalSize<P>) -> Size`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(size: LogicalSize<P>) -> Size`



## dpi::validate_scale_factor

*Function*

Checks that the scale factor is a normal positive `f64`.

All functions that take a scale factor assert that this will return `true`. If you're sourcing
scale factors from anywhere other than winit, it's recommended to validate them using this
function before passing them to winit; otherwise, you risk panics.

```rust
fn validate_scale_factor(scale_factor: f64) -> bool
```




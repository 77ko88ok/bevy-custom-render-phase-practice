**euclid > box3d > Box3D**

# Module: box3d::Box3D

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if this [`Box3D`] contains the point `p`.
- [`contains_inclusive`](#contains_inclusive) - Returns `true` if this [`Box3D`] contains the point `p`.
- [`from_points`](#from_points) - Returns the smallest box enclosing all of the provided points.
- [`round`](#round) - Return a box3d with edges rounded to integer coordinates, such that
- [`round_in`](#round_in) - Return a box3d with faces/edges rounded to integer coordinates, such that
- [`round_out`](#round_out) - Return a box3d with faces/edges rounded to integer coordinates, such that

---

## euclid::box3d::Box3D::contains

*Function*

Returns `true` if this [`Box3D`] contains the point `p`.

Points on the front, left, and top faces are inside the box, whereas
points on the back, right, and bottom faces are outside the box.
See [`Box3D::contains_inclusive`] for a variant that also includes those
latter points.

# Examples

```
use euclid::default::{Box3D, Point3D};

let cube = Box3D::new(Point3D::origin(), Point3D::new(2, 2, 2));

assert!(cube.contains(Point3D::new(1, 1, 1)));

assert!(cube.contains(Point3D::new(0, 1, 1))); // front face
assert!(cube.contains(Point3D::new(1, 0, 1))); // left face
assert!(cube.contains(Point3D::new(1, 1, 0))); // top face
assert!(cube.contains(Point3D::new(0, 0, 0)));

assert!(!cube.contains(Point3D::new(2, 1, 1))); // back face
assert!(!cube.contains(Point3D::new(1, 2, 1))); // right face
assert!(!cube.contains(Point3D::new(1, 1, 2))); // bottom face
assert!(!cube.contains(Point3D::new(2, 2, 2)));
```

```rust
fn contains(self: &Self, other: Point3D<T, U>) -> bool
```



## euclid::box3d::Box3D::contains_inclusive

*Function*

Returns `true` if this [`Box3D`] contains the point `p`.

This is like [`Box3D::contains`], but points on the back, right,
and bottom faces are also inside the box.

# Examples

```
use euclid::default::{Box3D, Point3D};

let cube = Box3D::new(Point3D::origin(), Point3D::new(2, 2, 2));

assert!(cube.contains_inclusive(Point3D::new(1, 1, 1)));

assert!(cube.contains_inclusive(Point3D::new(0, 1, 1))); // front face
assert!(cube.contains_inclusive(Point3D::new(1, 0, 1))); // left face
assert!(cube.contains_inclusive(Point3D::new(1, 1, 0))); // top face
assert!(cube.contains_inclusive(Point3D::new(0, 0, 0))); // front-left-top corner

assert!(cube.contains_inclusive(Point3D::new(2, 1, 1))); // back face
assert!(cube.contains_inclusive(Point3D::new(1, 2, 1))); // right face
assert!(cube.contains_inclusive(Point3D::new(1, 1, 2))); // bottom face
assert!(cube.contains_inclusive(Point3D::new(2, 2, 2))); // back-right-bottom corner
```

```rust
fn contains_inclusive(self: &Self, other: Point3D<T, U>) -> bool
```



## euclid::box3d::Box3D::from_points

*Function*

Returns the smallest box enclosing all of the provided points.

The top/bottom/left/right/front/back-most points are exactly on the box's edges.
Since [`Box3D::contains`] excludes points that are on the right/bottom/back-most
faces, not all points passed to [`Box3D::from_points`] are
contained in the returned [`Box3D`] when probed with [`Box3D::contains`], but
are when probed with [`Box3D::contains_inclusive`].

For example:

```
use euclid::default::{Point3D, Box3D};

let a = Point3D::origin();
let b = Point3D::new(1, 2, 3);
let box3 = Box3D::from_points([a, b]);

assert_eq!(box3.width(), 1);
assert_eq!(box3.height(), 2);
assert_eq!(box3.depth(), 3);

assert!(box3.contains(a));
assert!(!box3.contains(b));
assert!(box3.contains_inclusive(b));
```

In particular, calling [`Box3D::from_points`] with a single point
results in an empty [`Box3D`]:

```
use euclid::default::{Point3D, Box3D};

let a = Point3D::new(1, 0, 1);
let box3 = Box3D::from_points([a]);

assert!(box3.is_empty());
assert!(!box3.contains(a));
assert!(box3.contains_inclusive(a));
```

The [`Box3D`] enclosing no points is also empty:

```
use euclid::default::{Box3D, Point3D};

let box3 = Box3D::from_points(std::iter::empty::<Point3D<i32>>());
assert!(box3.is_empty());
```

```rust
fn from_points<I>(points: I) -> Self
```



## euclid::box3d::Box3D::round

*Function*

Return a box3d with edges rounded to integer coordinates, such that
the returned box3d has the same set of pixel centers as the original
one.
Values equal to 0.5 round up.
Suitable for most places where integral device coordinates
are needed, but note that any translation should be applied first to
avoid pixel rounding errors.
Note that this is *not* rounding to nearest integer if the values are negative.
They are always rounding as floor(n + 0.5).

```rust
fn round(self: &Self) -> Self
```



## euclid::box3d::Box3D::round_in

*Function*

Return a box3d with faces/edges rounded to integer coordinates, such that
the original box3d contains the resulting box3d.

```rust
fn round_in(self: &Self) -> Self
```



## euclid::box3d::Box3D::round_out

*Function*

Return a box3d with faces/edges rounded to integer coordinates, such that
the original box3d is contained in the resulting box3d.

```rust
fn round_out(self: &Self) -> Self
```




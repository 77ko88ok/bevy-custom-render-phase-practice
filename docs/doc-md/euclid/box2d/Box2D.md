**euclid > box2d > Box2D**

# Module: box2d::Box2D

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if this [`Box2D`] contains the point `p`.
- [`contains_inclusive`](#contains_inclusive) - Returns `true` if this box contains the point `p`.
- [`from_points`](#from_points) - Returns the smallest box enclosing all of the provided points.
- [`intersection`](#intersection) - Computes the intersection of two boxes, returning `None` if the boxes do not intersect.
- [`is_empty`](#is_empty) - Returns `true` if the size is zero, negative or NaN.
- [`round`](#round) - Return a box with edges rounded to integer coordinates, such that
- [`round_in`](#round_in) - Return a box with faces/edges rounded to integer coordinates, such that
- [`round_out`](#round_out) - Return a box with faces/edges rounded to integer coordinates, such that
- [`size`](#size)
- [`union`](#union) - Computes the union of two boxes.

---

## euclid::box2d::Box2D::contains

*Function*

Returns `true` if this [`Box2D`] contains the point `p`.

Points on the top and left edges are inside the box, whereas
points on the bottom and right edges are outside the box.
See [`Box2D::contains_inclusive`] for a variant that also includes those
latter points.

# Examples

```
use euclid::default::{Box2D, Point2D};

let rect = Box2D::new(Point2D::origin(), Point2D::new(2, 2));

assert!(rect.contains(Point2D::new(1, 1)));

assert!(rect.contains(Point2D::new(0, 1))); // left edge
assert!(rect.contains(Point2D::new(1, 0))); // top edge
assert!(rect.contains(Point2D::origin()));

assert!(!rect.contains(Point2D::new(2, 1))); // right edge
assert!(!rect.contains(Point2D::new(1, 2))); // bottom edge
assert!(!rect.contains(Point2D::new(2, 2)));
```

```rust
fn contains(self: &Self, p: Point2D<T, U>) -> bool
```



## euclid::box2d::Box2D::contains_inclusive

*Function*

Returns `true` if this box contains the point `p`.

This is like [`Box2D::contains`], but points on the bottom and right
edges are also inside the box.

# Examples
```
use euclid::default::{Box2D, Point2D};

let rect = Box2D::new(Point2D::origin(), Point2D::new(2, 2));

assert!(rect.contains_inclusive(Point2D::new(1, 1)));

assert!(rect.contains_inclusive(Point2D::new(0, 1))); // left edge
assert!(rect.contains_inclusive(Point2D::new(1, 0))); // top edge
assert!(rect.contains_inclusive(Point2D::origin()));

assert!(rect.contains_inclusive(Point2D::new(2, 1))); // right edge
assert!(rect.contains_inclusive(Point2D::new(1, 2))); // bottom edge
assert!(rect.contains_inclusive(Point2D::new(2, 2)));
```

```rust
fn contains_inclusive(self: &Self, p: Point2D<T, U>) -> bool
```



## euclid::box2d::Box2D::from_points

*Function*

Returns the smallest box enclosing all of the provided points.

The top/bottom/left/right-most points are exactly on the box's edges.
Since [`Box2D::contains`] excludes points that are on the right-most and
bottom-most edges, not all points passed to [`Box2D::from_points`] are
contained in the returned [`Box2D`] when probed with [`Box2D::contains`], but
are when probed with [`Box2D::contains_inclusive`].

For example:

```
use euclid::default::{Point2D, Box2D};

let a = Point2D::origin();
let b = Point2D::new(1, 2);
let rect = Box2D::from_points([a, b]);

assert_eq!(rect.width(), 1);
assert_eq!(rect.height(), 2);

assert!(rect.contains(a));
assert!(!rect.contains(b));
assert!(rect.contains_inclusive(b));
```

In particular, calling [`Box2D::from_points`] with a single point
results in an empty [`Box2D`]:

```
use euclid::default::{Point2D, Box2D};

let a = Point2D::new(1, 0);
let rect = Box2D::from_points([a]);

assert!(rect.is_empty());
assert!(!rect.contains(a));
assert!(rect.contains_inclusive(a));
```

The [`Box2D`] enclosing no points is also empty:

```
use euclid::default::{Box2D, Point2D};

let rect = Box2D::from_points(std::iter::empty::<Point2D<i32>>());
assert!(rect.is_empty());
```

```rust
fn from_points<I>(points: I) -> Self
```



## euclid::box2d::Box2D::intersection

*Function*

Computes the intersection of two boxes, returning `None` if the boxes do not intersect.

```rust
fn intersection(self: &Self, other: &Self) -> Option<Self>
```



## euclid::box2d::Box2D::is_empty

*Function*

Returns `true` if the size is zero, negative or NaN.

```rust
fn is_empty(self: &Self) -> bool
```



## euclid::box2d::Box2D::round

*Function*

Return a box with edges rounded to integer coordinates, such that
the returned box has the same set of pixel centers as the original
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



## euclid::box2d::Box2D::round_in

*Function*

Return a box with faces/edges rounded to integer coordinates, such that
the original box contains the resulting box.

```rust
fn round_in(self: &Self) -> Self
```



## euclid::box2d::Box2D::round_out

*Function*

Return a box with faces/edges rounded to integer coordinates, such that
the original box is contained in the resulting box.

```rust
fn round_out(self: &Self) -> Self
```



## euclid::box2d::Box2D::size

*Function*

```rust
fn size(self: &Self) -> Size2D<T, U>
```



## euclid::box2d::Box2D::union

*Function*

Computes the union of two boxes.

If either of the boxes is empty, the other one is returned.

```rust
fn union(self: &Self, other: &Self) -> Self
```




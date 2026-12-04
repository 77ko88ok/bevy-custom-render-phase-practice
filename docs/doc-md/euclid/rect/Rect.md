**euclid > rect > Rect**

# Module: rect::Rect

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if this rectangle contains the point. Points are considered
- [`from_points`](#from_points) - Returns the smallest rectangle defined by the top/bottom/left/right-most
- [`is_empty`](#is_empty)
- [`round`](#round) - Return a rectangle with edges rounded to integer coordinates, such that
- [`round_in`](#round_in) - Return a rectangle with edges rounded to integer coordinates, such that
- [`round_out`](#round_out) - Return a rectangle with edges rounded to integer coordinates, such that

---

## euclid::rect::Rect::contains

*Function*

Returns `true` if this rectangle contains the point. Points are considered
in the rectangle if they are on the left or top edge, but outside if they
are on the right or bottom edge.

```rust
fn contains(self: &Self, p: Point2D<T, U>) -> bool
```



## euclid::rect::Rect::from_points

*Function*

Returns the smallest rectangle defined by the top/bottom/left/right-most
points provided as parameter.

Note: This function has a behavior that can be surprising because
the right-most and bottom-most points are exactly on the edge
of the rectangle while the [`Rect::contains`] function is has exclusive
semantic on these edges. This means that the right-most and bottom-most
points provided to [`Rect::from_points`] will count as not contained by the rect.
This behavior may change in the future.

See [`Box2D::from_points`] for more details.

```rust
fn from_points<I>(points: I) -> Self
```



## euclid::rect::Rect::is_empty

*Function*

```rust
fn is_empty(self: &Self) -> bool
```



## euclid::rect::Rect::round

*Function*

Return a rectangle with edges rounded to integer coordinates, such that
the returned rectangle has the same set of pixel centers as the original
one.
Edges at offset 0.5 round up.
Suitable for most places where integral device coordinates
are needed, but note that any translation should be applied first to
avoid pixel rounding errors.
Note that this is *not* rounding to nearest integer if the values are negative.
They are always rounding as floor(n + 0.5).

# Usage notes
Note, that when using with floating-point `T` types that method can significantly
lose precision for large values, so if you need to call this method very often it
is better to use [`Box2D`].

```rust
fn round(self: &Self) -> Self
```



## euclid::rect::Rect::round_in

*Function*

Return a rectangle with edges rounded to integer coordinates, such that
the original rectangle contains the resulting rectangle.

# Usage notes
Note, that when using with floating-point `T` types that method can significantly
lose precision for large values, so if you need to call this method very often it
is better to use [`Box2D`].

```rust
fn round_in(self: &Self) -> Self
```



## euclid::rect::Rect::round_out

*Function*

Return a rectangle with edges rounded to integer coordinates, such that
the original rectangle is contained in the resulting rectangle.

# Usage notes
Note, that when using with floating-point `T` types that method can significantly
lose precision for large values, so if you need to call this method very often it
is better to use [`Box2D`].

```rust
fn round_out(self: &Self) -> Self
```




**bevy_shape > dim2 > Arc2d**

# Module: dim2::Arc2d

## Contents

**Functions**

- [`apothem`](#apothem) - Get the length of the apothem of this arc, that is,
- [`chord_length`](#chord_length) - Get the distance between the endpoints (the length of the chord)
- [`chord_midpoint`](#chord_midpoint) - Get the midpoint of the two endpoints (the midpoint of the chord)
- [`half_chord_length`](#half_chord_length) - Get half the distance between the endpoints (half the length of the chord)
- [`is_major`](#is_major) - Produces true if the arc is at least half a circle.
- [`is_minor`](#is_minor) - Produces true if the arc is at most half a circle.
- [`sagitta`](#sagitta) - Get the length of the sagitta of this arc, that is,

---

## bevy_shape::dim2::Arc2d::apothem

*Function*

Get the length of the apothem of this arc, that is,
the distance from the center of the circle to the midpoint of the chord, in the direction of the midpoint of the arc.
Equivalently, the [`radius`](Self::radius) minus the [`sagitta`](Self::sagitta).

Note that for a [`major`](Self::is_major) arc, the apothem will be negative.

```rust
fn apothem(self: &Self) -> f32
```



## bevy_shape::dim2::Arc2d::chord_length

*Function*

Get the distance between the endpoints (the length of the chord)

```rust
fn chord_length(self: &Self) -> f32
```



## bevy_shape::dim2::Arc2d::chord_midpoint

*Function*

Get the midpoint of the two endpoints (the midpoint of the chord)

```rust
fn chord_midpoint(self: &Self) -> Vec2
```



## bevy_shape::dim2::Arc2d::half_chord_length

*Function*

Get half the distance between the endpoints (half the length of the chord)

```rust
fn half_chord_length(self: &Self) -> f32
```



## bevy_shape::dim2::Arc2d::is_major

*Function*

Produces true if the arc is at least half a circle.

**Note:** This is not the negation of [`is_minor`](Self::is_minor): an exact semicircle is both major and minor.

```rust
fn is_major(self: &Self) -> bool
```



## bevy_shape::dim2::Arc2d::is_minor

*Function*

Produces true if the arc is at most half a circle.

**Note:** This is not the negation of [`is_major`](Self::is_major): an exact semicircle is both major and minor.

```rust
fn is_minor(self: &Self) -> bool
```



## bevy_shape::dim2::Arc2d::sagitta

*Function*

Get the length of the sagitta of this arc, that is,
the length of the line between the midpoints of the arc and its chord.
Equivalently, the height of the triangle whose base is the chord and whose apex is the midpoint of the arc.

The sagitta is also the sum of the [`radius`](Self::radius) and the [`apothem`](Self::apothem).

```rust
fn sagitta(self: &Self) -> f32
```




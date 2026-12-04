**bevy_shape > dim2 > Segment2d**

# Module: dim2::Segment2d

## Contents

**Functions**

- [`try_direction`](#try_direction) - Try to compute the normalized direction pointing from the first endpoint to the second endpoint.
- [`try_left_normal`](#try_left_normal) - Try to compute the normalized counterclockwise normal on the left-hand side of the line segment.
- [`try_right_normal`](#try_right_normal) - Try to compute the normalized clockwise normal on the right-hand side of the line segment.

---

## bevy_shape::dim2::Segment2d::try_direction

*Function*

Try to compute the normalized direction pointing from the first endpoint to the second endpoint.

Returns [`Err(InvalidDirectionError)`](InvalidDirectionError) if a valid direction could not be computed,
for example when the endpoints are coincident, NaN, or infinite.

```rust
fn try_direction(self: &Self) -> Result<Dir2, InvalidDirectionError>
```



## bevy_shape::dim2::Segment2d::try_left_normal

*Function*

Try to compute the normalized counterclockwise normal on the left-hand side of the line segment.

Returns [`Err(InvalidDirectionError)`](InvalidDirectionError) if a valid normal could not be computed,
for example when the endpoints are coincident, NaN, or infinite.

```rust
fn try_left_normal(self: &Self) -> Result<Dir2, InvalidDirectionError>
```



## bevy_shape::dim2::Segment2d::try_right_normal

*Function*

Try to compute the normalized clockwise normal on the right-hand side of the line segment.

Returns [`Err(InvalidDirectionError)`](InvalidDirectionError) if a valid normal could not be computed,
for example when the endpoints are coincident, NaN, or infinite.

```rust
fn try_right_normal(self: &Self) -> Result<Dir2, InvalidDirectionError>
```




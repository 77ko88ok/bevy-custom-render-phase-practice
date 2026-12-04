**bevy_shape > dim3 > Segment3d**

# Module: dim3::Segment3d

## Contents

**Functions**

- [`try_direction`](#try_direction) - Try to compute the normalized direction pointing from the first endpoint to the second endpoint.

---

## bevy_shape::dim3::Segment3d::try_direction

*Function*

Try to compute the normalized direction pointing from the first endpoint to the second endpoint.

Returns [`Err(InvalidDirectionError)`](InvalidDirectionError) if a valid direction could not be computed,
for example when the endpoints are coincident, NaN, or infinite.

```rust
fn try_direction(self: &Self) -> Result<Dir3, InvalidDirectionError>
```




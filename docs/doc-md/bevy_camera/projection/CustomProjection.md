**bevy_camera > projection > CustomProjection**

# Module: projection::CustomProjection

## Contents

**Functions**

- [`get`](#get) - Returns a reference to the [`CameraProjection`] `P`.

---

## bevy_camera::projection::CustomProjection::get

*Function*

Returns a reference to the [`CameraProjection`] `P`.

Returns `None` if this dynamic object is not a projection of type `P`.

```
# use bevy_camera::{Projection, PerspectiveProjection};
// For simplicity's sake, use perspective as a custom projection:
let projection = Projection::custom(PerspectiveProjection::default());
let Projection::Custom(custom) = projection else { return };

// At this point the projection type is erased.
// We can use `get()` if we know what kind of projection we have.
let perspective = custom.get::<PerspectiveProjection>().unwrap();

assert_eq!(perspective.fov, PerspectiveProjection::default().fov);
```

```rust
fn get<P>(self: &Self) -> Option<&P>
```




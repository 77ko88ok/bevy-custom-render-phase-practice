**bevy_gizmos > global**

# Module: global

## Contents

**Functions**

- [`gizmo`](#gizmo) - A global gizmo context for use outside of bevy systems.

---

## bevy_gizmos::global::gizmo

*Function*

A global gizmo context for use outside of bevy systems.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::WHITE;
fn draw() {
    gizmo().sphere(Isometry3d::IDENTITY, 0.5, WHITE);
}
```

```rust
fn gizmo() -> impl Trait
```




**bevy_picking > window**

# Module: window

## Contents

**Functions**

- [`update_window_hits`](#update_window_hits) - Generates pointer hit events for window entities.

---

## bevy_picking::window::update_window_hits

*Function*

Generates pointer hit events for window entities.

A pointer is treated as hitting a window when it is located on that window. The order
of the hit event is negative infinity, meaning it should appear behind all other entities.

The depth of the hit will be listed as zero.

```rust
fn update_window_hits(pointer_locations: Query<&crate::PointerLocation>, pointer_hits_writer: MessageWriter<crate::PointerHits>, ray_map: Res<crate::ray::RayMap>, pointer_map: Res<crate::PointerMap>)
```




**bevy_picking > hover > PointerCaptureMap**

# Module: hover::PointerCaptureMap

## Contents

**Functions**

- [`capture`](#capture) - Lock `pointer` to `entity`. The provided `hit` is injected into the [`HoverMap`] for the
- [`release`](#release) - Remove the capture for `pointer`, returning the previously captured entity and hit data if

---

## bevy_picking::hover::PointerCaptureMap::capture

*Function*

Lock `pointer` to `entity`. The provided `hit` is injected into the [`HoverMap`] for the
duration of the capture so downstream systems see consistent hit data.

```rust
fn capture(self: & mut Self, pointer: PointerId, entity: Entity, hit: HitData)
```



## bevy_picking::hover::PointerCaptureMap::release

*Function*

Remove the capture for `pointer`, returning the previously captured entity and hit data if
one existed.

```rust
fn release(self: & mut Self, pointer: PointerId) -> Option<(Entity, HitData)>
```




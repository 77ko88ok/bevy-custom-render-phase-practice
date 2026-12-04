**bevy_transform > helper > TransformHelper**

# Module: helper::TransformHelper

## Contents

**Functions**

- [`compute_global_transform`](#compute_global_transform) - Computes the [`GlobalTransform`] of the given entity from the [`Transform`] component on it and its ancestors.

---

## bevy_transform::helper::TransformHelper::compute_global_transform

*Function*

Computes the [`GlobalTransform`] of the given entity from the [`Transform`] component on it and its ancestors.

```rust
fn compute_global_transform(self: &Self, entity: Entity) -> Result<GlobalTransform, ComputeGlobalTransformError>
```




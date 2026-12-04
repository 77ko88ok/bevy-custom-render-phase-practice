**bevy_transform > systems > parallel**

# Module: systems::parallel

## Contents

**Structs**

- [`WorkQueue`](#workqueue) - A queue shared between threads for transform propagation.

**Functions**

- [`propagate_parent_transforms`](#propagate_parent_transforms) - Update [`GlobalTransform`] component of entities based on entity hierarchy and [`Transform`]

---

## bevy_transform::systems::parallel::WorkQueue

*Struct*

A queue shared between threads for transform propagation.



## bevy_transform::systems::parallel::propagate_parent_transforms

*Function*

Update [`GlobalTransform`] component of entities based on entity hierarchy and [`Transform`]
component.

Third party plugins should ensure that this is used in concert with
[`sync_simple_transforms`](super::sync_simple_transforms) and
[`mark_dirty_trees`](super::mark_dirty_trees).

```rust
fn propagate_parent_transforms(queue: Local<WorkQueue>, roots: Query<(Entity, Ref<Transform>, & mut GlobalTransform, &Children, Ref<TransformTreeChanged>), Without<ChildOf>>, nodes: Query<(Entity, (Ref<'static, Transform>, Mut<'static, GlobalTransform>, Ref<'static, TransformTreeChanged>), (Option<bevy_ecs::system::lifetimeless::Read<Children>>, bevy_ecs::system::lifetimeless::Read<ChildOf>))>, static_optimizations: Res<crate::systems::StaticTransformOptimizations>)
```




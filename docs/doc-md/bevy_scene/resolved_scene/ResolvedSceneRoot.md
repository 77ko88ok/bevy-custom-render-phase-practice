**bevy_scene > resolved_scene > ResolvedSceneRoot**

# Module: resolved_scene::ResolvedSceneRoot

## Contents

**Functions**

- [`apply`](#apply) - Applies this scene to the given [`EntityWorldMut`].

---

## bevy_scene::resolved_scene::ResolvedSceneRoot::apply

*Function*

Applies this scene to the given [`EntityWorldMut`].

This will apply all of the [`Template`]s in this root [`ResolvedScene`] to the entity. It will also
spawn all of this [`ResolvedScene`]'s related entities.

If this root [`ResolvedScene`] includes a cached scene, that scene will be applied _first_.

```rust
fn apply(self: &Self, entity: & mut EntityWorldMut, bundle_scratch: & mut BundleScratch) -> Result<(), ApplySceneError>
```




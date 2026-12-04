**bevy_scene > scene_patch > ScenePatch**

# Module: scene_patch::ScenePatch

## Contents

**Functions**

- [`load`](#load) - Kicks off a load of the `scene`. This enumerates the scene's dependencies using [`Scene::register_dependencies`], loads
- [`resolve`](#resolve) - Resolves the current `scene` (using [`Scene::resolve`]). This should only be called after every dependency has loaded from the `scene`'s

---

## bevy_scene::scene_patch::ScenePatch::load

*Function*

Kicks off a load of the `scene`. This enumerates the scene's dependencies using [`Scene::register_dependencies`], loads
them using the given [`AssetServer`], and assigns the resulting asset handles to [`ScenePatch::dependencies`].

```rust
fn load<P>(assets: &AssetServer, scene: P) -> Self
```



## bevy_scene::scene_patch::ScenePatch::resolve

*Function*

Resolves the current `scene` (using [`Scene::resolve`]). This should only be called after every dependency has loaded from the `scene`'s
[`Scene::register_dependencies`]. If successful, it will store the resolved result in [`ScenePatch::resolved`].

```rust
fn resolve(self: & mut Self, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<(), ResolveSceneError>
```




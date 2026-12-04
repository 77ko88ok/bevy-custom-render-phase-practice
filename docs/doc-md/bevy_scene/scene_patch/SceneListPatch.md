**bevy_scene > scene_patch > SceneListPatch**

# Module: scene_patch::SceneListPatch

## Contents

**Functions**

- [`resolve`](#resolve) - Resolves the current `scene` (using [`SceneList::resolve_list`]). This should only be called after every dependency has loaded from the `scene_list`'s

---

## bevy_scene::scene_patch::SceneListPatch::resolve

*Function*

Resolves the current `scene` (using [`SceneList::resolve_list`]). This should only be called after every dependency has loaded from the `scene_list`'s
[`SceneList::register_dependencies`].

```rust
fn resolve(self: & mut Self, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<(), ResolveSceneError>
```




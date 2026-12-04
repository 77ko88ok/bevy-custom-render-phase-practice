**bevy_scene > resolved_scene > ResolvedScene**

# Module: resolved_scene::ResolvedScene

## Contents

**Functions**

- [`get_or_insert_template`](#get_or_insert_template) - This will get the [`Template`], if it already exists in this [`ResolvedScene`]. If it doesn't exist,
- [`include_cached`](#include_cached) - Configures this [`ResolvedScene`] to include the given [`ScenePatch`] cached.
- [`push_template`](#push_template) - Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).

---

## bevy_scene::resolved_scene::ResolvedScene::get_or_insert_template

*Function*

This will get the [`Template`], if it already exists in this [`ResolvedScene`]. If it doesn't exist,
it will use [`Default`] to create a new [`Template`].

This uses "copy-on-write" behavior for cached scenes. If a [`Template`] is requested which the cached scene has as well,
it will be cloned (using [`Template::clone_template`]), added to the current [`ResolvedScene`], and returned.

This will ignore [`Template`]s added to this scene using [`ResolvedScene::push_template`], as these are not registered as the "canonical"
[`Template`] for a given [`TypeId`].

```rust
fn get_or_insert_template<'a, T>(self: &'a  mut Self, context: & mut ResolveContext) -> &'a  mut T
```



## bevy_scene::resolved_scene::ResolvedScene::include_cached

*Function*

Configures this [`ResolvedScene`] to include the given [`ScenePatch`] cached.

If this [`ResolvedScene`] already includes a cached scene, it will return [`CachedSceneError::MultipleCached`].
If this [`ResolvedScene`] already has [`Template`]s or related scenes, it will return [`CachedSceneError::LateCached`].

```rust
fn include_cached(self: & mut Self, handle: Handle<ScenePatch>) -> Result<(), CachedSceneError>
```



## bevy_scene::resolved_scene::ResolvedScene::push_template

*Function*

Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).

```rust
fn push_template<T>(self: & mut Self, template: T)
```




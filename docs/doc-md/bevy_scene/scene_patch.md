**bevy_scene > scene_patch**

# Module: scene_patch

## Contents

**Structs**

- [`SceneListPatch`](#scenelistpatch) - An [`Asset`] that holds a [`SceneList`], tracks its dependencies, and holds a [`ResolvedSceneListRoot`] (after the [`SceneList`] has been loaded and resolved)
- [`ScenePatch`](#scenepatch) - An [`Asset`] that holds a [`Scene`], tracks its dependencies, and holds the [`ResolvedSceneRoot`] (after the [`Scene`] has been loaded and resolved).
- [`ScenePatchInstance`](#scenepatchinstance) - A component that, when added, will queue applying the given [`ScenePatch`] after the scene and its dependencies have been loaded and resolved.
- [`ScenePatchInstanceTemplate`](#scenepatchinstancetemplate)

**Enums**

- [`SpawnSceneError`](#spawnsceneerror) - An [`Error`] that occurs during scene spawning.

---

## bevy_scene::scene_patch::SceneListPatch

*Struct*

An [`Asset`] that holds a [`SceneList`], tracks its dependencies, and holds a [`ResolvedSceneListRoot`] (after the [`SceneList`] has been loaded and resolved)

**Fields:**
- `scene_list: Option<Box<dyn SceneList>>` - A [`SceneList`].
- `dependencies: Vec<bevy_asset::UntypedHandle>` - The dependencies of `scene_list` (populated using [`SceneList::register_dependencies`]). These are "asset dependencies" and will affect the load state.
- `resolved: Option<crate::ResolvedSceneListRoot>` - The [`ResolvedSceneListRoot`], if exists. This is populated after the scene list and its dependencies have been loaded and resolved.

**Methods:**

- `fn load<L>(assets: &AssetServer, scene_list: L) -> Self` - Kicks off a load of the `scene_list`. This enumerates the scene list's dependencies using [`SceneList::register_dependencies`], loads
- `fn resolve(self: & mut Self, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<(), ResolveSceneError>` - Resolves the current `scene` (using [`SceneList::resolve_list`]). This should only be called after every dependency has loaded from the `scene_list`'s
- `fn spawn<'w>(self: &Self, world: &'w  mut World) -> Result<Vec<Entity>, SpawnSceneError>` - Spawns the scene list in `world` as new entities. This should only be called after [`SceneListPatch::resolve`].

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_scene::scene_patch::ScenePatch

*Struct*

An [`Asset`] that holds a [`Scene`], tracks its dependencies, and holds the [`ResolvedSceneRoot`] (after the [`Scene`] has been loaded and resolved).

**Fields:**
- `scene: Option<Box<dyn Scene>>` - A [`Scene`].
- `dependencies: Vec<bevy_asset::UntypedHandle>` - The dependencies of `scene` (populated using [`Scene::register_dependencies`]). These are "asset dependencies" and will affect the load state.
- `resolved: Option<alloc::sync::Arc<crate::ResolvedSceneRoot>>` - The [`ResolvedSceneRoot`], if exists. This is populated after the [`Scene`] has been loaded and resolved

**Methods:**

- `fn load<P>(assets: &AssetServer, scene: P) -> Self` - Kicks off a load of the `scene`. This enumerates the scene's dependencies using [`Scene::register_dependencies`], loads
- `fn load_with<P, impl LoadFromPath>(load_from_path: & mut impl Trait, scene: P) -> Self` - Same as [`Self::load`], but allows passing in any [`LoadFromPath`] impl for more general
- `fn resolve(self: & mut Self, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<(), ResolveSceneError>` - Resolves the current `scene` (using [`Scene::resolve`]). This should only be called after every dependency has loaded from the `scene`'s
- `fn spawn<'w>(self: &Self, world: &'w  mut World) -> Result<EntityWorldMut<'w>, SpawnSceneError>` - Spawns the scene in `world` as a new entity. This should only be called after [`ScenePatch::resolve`].
- `fn apply<'w>(self: &Self, entity: &'w  mut EntityWorldMut) -> Result<(), SpawnSceneError>` - Applies the scene to the given `entity`. This should only be called after [`ScenePatch::resolve`]

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_scene::scene_patch::ScenePatchInstance

*Struct*

A component that, when added, will queue applying the given [`ScenePatch`] after the scene and its dependencies have been loaded and resolved.

**Tuple Struct**: `(bevy_asset::Handle<ScenePatch>)`

**Traits:** FromTemplate

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_scene::scene_patch::ScenePatchInstanceTemplate

*Struct*

**Tuple Struct**: `(<bevy_asset::Handle<ScenePatch> as bevy_ecs::template::FromTemplate>::Template)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_scene::scene_patch::SpawnSceneError

*Enum*

An [`Error`] that occurs during scene spawning.

**Variants:**
- `ApplySceneError(crate::ApplySceneError)` - Failed to apply a [`ResolvedScene`].
- `ResolveSceneError(crate::ResolveSceneError)` - Calling [`Scene::resolve`] failed.
- `UnresolvedSceneError` - Attempted to spawn a scene that has not been resolved yet.

**Trait Implementations:**

- **From**
  - `fn from(source: ApplySceneError) -> Self`
- **From**
  - `fn from(source: ResolveSceneError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`




**bevy_scene > resolved_scene**

# Module: resolved_scene

## Contents

**Structs**

- [`EmptySceneEffect`](#emptysceneeffect) - A scene effect that does nothing.
- [`RelatedResolvedScenes`](#relatedresolvedscenes) - A collection of [`ResolvedScene`]s that are related to a given [`ResolvedScene`] by a [`Relationship`].
- [`ResolvedScene`](#resolvedscene) - A final resolved scene (usually produced by calling [`Scene::resolve`]). This consists of:
- [`ResolvedSceneListRoot`](#resolvedscenelistroot) - A final "spawnable" root list of [`ResolvedScene`]s.
- [`ResolvedSceneRoot`](#resolvedsceneroot) - A final "spawnable" root [`ResolvedScene`].

**Enums**

- [`ApplySceneError`](#applysceneerror) - An error produced when applying a [`ResolvedScene`].
- [`CachedSceneError`](#cachedsceneerror) - The error returned by [`ResolvedScene::include_cached`].

**Traits**

- [`ErasedBundleTemplate`](#erasedbundletemplate) - A type-erased, object-safe, downcastable version of [`Template`] that produces a [`Bundle`], which will be added
- [`ErasedTemplate`](#erasedtemplate) - A type-erased, object-safe, downcastable version of [`Template`] that produces a [`Component`], which will be added to the
- [`SceneEffect`](#sceneeffect) - Something that has an effect on the final applied scene. This is usually a [`Component`].

---

## bevy_scene::resolved_scene::ApplySceneError

*Enum*

An error produced when applying a [`ResolvedScene`].

**Variants:**
- `TemplateBuildError(bevy_ecs::BevyError)` - Caused when a [`Template`] fails to build
- `CachedSceneApplyError{ cached: Option<bevy_asset::AssetPath<'static>>, error: Box<ApplySceneError> }` - Caused when the cached [`ResolvedScene`] fails to apply a [`ResolvedScene`].
- `MissingCachedScene{ path: Option<bevy_asset::AssetPath<'static>>, id: bevy_asset::AssetId<crate::ScenePatch> }` - Caused when an cached scene is not present.
- `UnresolvedCachedScene{ path: Option<bevy_asset::AssetPath<'static>>, id: bevy_asset::AssetId<crate::ScenePatch> }` - Caused when an cached scene has not been resolved yet.
- `RelatedSceneError{ relationship_type_name: &'static str, index: usize, error: Box<ApplySceneError> }` - Caused when a related [`ResolvedScene`] fails to apply.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_scene::resolved_scene::CachedSceneError

*Enum*

The error returned by [`ResolvedScene::include_cached`].

**Variants:**
- `MultipleCached{ id: bevy_asset::UntypedAssetId, path: Option<bevy_asset::AssetPath<'static>> }` - Caused when attempting to include a second cached scene.
- `LateCached{ id: bevy_asset::UntypedAssetId, path: Option<bevy_asset::AssetPath<'static>> }` - Caused when attempting to include a cached scene when a [`ResolvedScene`] already has [`Template`]s or related scenes.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_scene::resolved_scene::EmptySceneEffect

*Struct*

A scene effect that does nothing.

**Unit Struct**

**Trait Implementations:**

- **SceneEffect**
  - `fn apply(self: Self, _context: & mut TemplateContext, _bundle_writer: & mut BundleWriter)`



## bevy_scene::resolved_scene::ErasedBundleTemplate

*Trait*

A type-erased, object-safe, downcastable version of [`Template`] that produces a [`Bundle`], which will be added
immediately to a given `entity`.

**Methods:**

- `apply`: Applies this template to the given `entity`.
- `clone_template`: Clones this template. See [`Clone`].



## bevy_scene::resolved_scene::ErasedTemplate

*Trait*

A type-erased, object-safe, downcastable version of [`Template`] that produces a [`Component`], which will be added to the
given [`BundleWriter`].

**Methods:**

- `apply`: Applies this template to the given `entity`.
- `clone_template`: Clones this template. See [`Clone`].



## bevy_scene::resolved_scene::RelatedResolvedScenes

*Struct*

A collection of [`ResolvedScene`]s that are related to a given [`ResolvedScene`] by a [`Relationship`].
Each [`ResolvedScene`] added here will be spawned as a new [`Entity`] when the "parent" [`ResolvedScene`] is spawned.

**Fields:**
- `scenes: Vec<ResolvedScene>` - The related resolved scenes. Each entry in the list corresponds to a new related entity that will be spawned with the given scene.
- `insert_relationship: fn(...)` - The function that will be called to add the relationship to the spawned related scene.
- `insert_relationship_target: fn(...)` - The function that will be called to add the relationship target to the spawned scene with the given capacity.
- `relationship_name: &'static str` - The type name of the relationship. This is used for more helpful error message.

**Methods:**

- `fn new<R>() -> Self` - Creates a new empty [`RelatedResolvedScenes`] for the given relationship type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_scene::resolved_scene::ResolvedScene

*Struct*

A final resolved scene (usually produced by calling [`Scene::resolve`]). This consists of:
1. A collection of [`Template`]s to apply to a spawned [`Entity`], which are stored as [`ErasedTemplate`]s and [`ErasedBundleTemplate`]s.
2. A collection of [`RelatedResolvedScenes`], which will be spawned as "related" entities (ex: [`Children`] entities).
3. An optional cached [`ScenePatch`].

This uses "copy-on-write" behavior for cached scenes. If a [`Template`] is requested which the cached scene has as well,
it will be cloned (using [`Template::clone_template`]) and added to the current [`ResolvedScene`].

When applying this [`ResolvedScene`] to an [`Entity`], the cached scene (including its related scenes) is applied _first_. _Then_ this
[`ResolvedScene`] is applied.

[`Scene::resolve`]: crate::Scene::resolve
[`Children`]: bevy_ecs::hierarchy::Children

**Fields:**
- `entity_references: Vec<bevy_ecs::SceneEntityReference>` - A list of all [`SceneEntityReference`] values associated with this entity. There can be more than one if this scene uses

**Methods:**

- `fn get_or_insert_template<'a, T>(self: &'a  mut Self, context: & mut ResolveContext) -> &'a  mut T` - This will get the [`Template`], if it already exists in this [`ResolvedScene`]. If it doesn't exist,
- `fn get_or_insert_from_template<'a, T>(self: &'a  mut Self, context: & mut ResolveContext) -> &'a  mut <T as >::Template` - Like [`Self::get_or_insert_template`], but it takes a [`FromTemplate`] type, which is used to look
- `fn insert_template<T>(self: & mut Self, template: T)` - Inserts the given [`Template`]. This will overwrite the existing [`Template`] of that type if it already exists.
- `fn insert_erased_template(self: & mut Self, type_id: TypeId, template: Box<dyn ErasedTemplate>)` - Inserts the given [`Template`] with the given `type_id`. This will overwrite the existing [`Template`] of that type if it already exists.
- `fn get_or_insert_erased_template<'a>(self: &'a  mut Self, context: & mut ResolveContext, type_id: TypeId, default: fn(...)) -> &'a  mut dyn ErasedTemplate` - This will get the [`ErasedTemplate`] for the given [`TypeId`], if it already exists in this [`ResolvedScene`]. If it doesn't exist,
- `fn get_direct_erased_template(self: &Self, type_id: TypeId) -> Option<&dyn ErasedTemplate>` - Returns the [`ErasedTemplate`] for the given `type_id`, if it exists in this [`ResolvedScene`]. This ignores cached scenes.
- `fn push_template<T>(self: & mut Self, template: T)` - Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).
- `fn push_template_erased(self: & mut Self, template: Box<dyn ErasedTemplate>)` - Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).
- `fn push_bundle_template<T>(self: & mut Self, template: T)` - Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).
- `fn push_bundle_template_erased(self: & mut Self, template: Box<dyn ErasedBundleTemplate>)` - Adds the `template` to the "back" of the [`ResolvedScene`] (it will applied later than earlier [`Template`]s).
- `fn get_or_insert_related_resolved_scenes<R>(self: & mut Self) -> & mut RelatedResolvedScenes` - This will return the existing [`RelatedResolvedScenes`], if it exists. If not, a new empty [`RelatedResolvedScenes`] will be inserted and returned.
- `fn include_cached(self: & mut Self, handle: Handle<ScenePatch>) -> Result<(), CachedSceneError>` - Configures this [`ResolvedScene`] to include the given [`ScenePatch`] cached.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_scene::resolved_scene::ResolvedSceneListRoot

*Struct*

A final "spawnable" root list of [`ResolvedScene`]s.

**Fields:**
- `scenes: Vec<ResolvedScene>` - The root [`ResolvedScene`] list.

**Methods:**

- `fn resolve(scene_list: Box<dyn SceneList>, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<Self, ResolveSceneError>` - Resolves the current `scene_list` (using [`SceneList::resolve_list`]). This should only be
- `fn spawn<'w>(self: &Self, world: &'w  mut World) -> Result<Vec<Entity>, ApplySceneError>` - Spawns a new [`Entity`] for each [`ResolvedScene`] in the list, and applies that [`ResolvedScene`] to them.



## bevy_scene::resolved_scene::ResolvedSceneRoot

*Struct*

A final "spawnable" root [`ResolvedScene`].

**Fields:**
- `scene: ResolvedScene` - The root [`ResolvedScene`].

**Methods:**

- `fn resolve(scene: Box<dyn Scene>, assets: &AssetServer, patches: &Assets<ScenePatch>) -> Result<Self, ResolveSceneError>` - Resolves the current `scene` (using [`Scene::resolve`]). This should only be called after every dependency has loaded from the `scene`'s
- `fn spawn<'w>(self: &Self, world: &'w  mut World) -> Result<EntityWorldMut<'w>, ApplySceneError>` - This will spawn a new [`Entity`], then call [`ResolvedSceneRoot::apply`] on it.
- `fn apply(self: &Self, entity: & mut EntityWorldMut, bundle_scratch: & mut BundleScratch) -> Result<(), ApplySceneError>` - Applies this scene to the given [`EntityWorldMut`].



## bevy_scene::resolved_scene::SceneEffect

*Trait*

Something that has an effect on the final applied scene. This is usually a [`Component`].

**Methods:**

- `apply`: Applies the scene effect to the current context.




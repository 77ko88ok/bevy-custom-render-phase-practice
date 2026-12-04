**bevy_scene > scene**

# Module: scene

## Contents

**Structs**

- [`CachedSceneAsset`](#cachedsceneasset) - A [`Scene`] that will include the cached [`ScenePatch`] stored at the given [`AssetPath`].
- [`InitTemplate`](#inittemplate) - A [`Scene`] that initializes a template if it doesn't yet exist.
- [`InsertTemplate`](#inserttemplate) - A [`Scene`] that replaces the given template with the given value
- [`NameEntityReference`](#nameentityreference) - Sets up a given name as an "entity reference" for the current entity. This pairs the [`Self::name`] field
- [`OnTemplate`](#ontemplate) - A [`Template`] / [`Scene`] that will create an [`Observer`] of a given [`EntityEvent`] on the current [`Scene`] entity.
- [`RelatedScenes`](#relatedscenes) - A [`Scene`] that adds a [`SceneList`] as "related scenes", using the `R` [`RelationshipTarget`]
- [`ResolveContext`](#resolvecontext) - Context used by [`Scene`] implementations during [`Scene::resolve`].
- [`SceneDependencies`](#scenedependencies) - A collection of asset dependencies required by a [`Scene`].
- [`SceneDependency`](#scenedependency) - An asset dependency of a [`Scene`].
- [`SceneFunction`](#scenefunction) - A [`Scene`] that uses a function `F` to perform arbitrary [`Scene`] logic.
- [`SceneListScope`](#scenelistscope) - A [`SceneList`] that will create a new "entity scope" and fully resolve the given scene list `L` on top of the current [`Vec<ResolvedScene>`]
- [`SceneScope`](#scenescope) - A [`Scene`] that will create a new "entity scope" and fully resolve the given scene `S` on top of the current [`ResolvedScene`] (using that scope).
- [`TemplatePatch`](#templatepatch) - A [`Scene`] that patches a [`Template`] of type `T` with a given function `F`.

**Enums**

- [`ResolveSceneError`](#resolvesceneerror) - An [`Error`] that occurs during [`Scene::resolve`].

**Functions**

- [`on`](#on) - Returns an [`OnTemplate`] that will create an [`Observer`] of a given [`EntityEvent`] on the current [`Scene`] entity.
- [`template_value`](#template_value) - Returns a [`Scene`] that completely overwrites the current value of a [`Template`] `T` with the given `value`.

**Traits**

- [`PatchFromTemplate`](#patchfromtemplate) - A helper function that returns a [`TemplatePatch`] [`Scene`] for something that implements [`FromTemplate`].
- [`PatchTemplate`](#patchtemplate) - A helper function that returns a [`TemplatePatch`] [`Scene`] for something that implements [`Template`].
- [`Scene`](#scene) - Conceptually, a [`Scene`] describes what a spawned [`Entity`] should look like. This often describes what [`Component`]s the entity should have.
- [`SceneBox`](#scenebox) - Boxed version of [`Scene`], which enables implementing [`Scene`] for [`Box<dyn Scene>`]. Most

---

## bevy_scene::scene::CachedSceneAsset

*Struct*

A [`Scene`] that will include the cached [`ScenePatch`] stored at the given [`AssetPath`].
This will _not_ resolve the cached scene directly on top of this [`ResolvedScene`]. Instead
it will set [`ResolvedScene::include_cached`], which (when spawning the [`ResolvedScene`]) will apply the cached [`ResolvedScene`]
first. _Then_ the top-level [`ResolvedScene`] will be applied.

This also enables copy-on-write semantics for all future [`Template`] accesses. See [`ResolvedScene`] for more info on caching.

**Tuple Struct**: `(bevy_asset::AssetPath<'static>)`

**Trait Implementations:**

- **From**
  - `fn from(value: I) -> Self`
- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_scene::scene::InitTemplate

*Struct*

A [`Scene`] that initializes a template if it doesn't yet exist.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`



## bevy_scene::scene::InsertTemplate

*Struct*

A [`Scene`] that replaces the given template with the given value

**Fields:**
- `type_id: core::any::TypeId` - The type id of the [`Template`] in `template`.
- `template: Box<dyn ErasedTemplate>` - The template to insert.

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, _context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`



## bevy_scene::scene::NameEntityReference

*Struct*

Sets up a given name as an "entity reference" for the current entity. This pairs the [`Self::name`] field
to a given [`Self::reference`] field.

Usually the reference is not set manually by a user. Instead this is generally done by a macro (such as the [`bsn!`] macro) or an asset loader
(such as the BSN asset loader).

[`bsn!`]: crate::bsn

**Fields:**
- `name: bevy_ecs::name::Name` - The name to give this entity.
- `reference: bevy_ecs::SceneEntityReference` - A unique entity reference.

**Methods:**

- `fn resolve_inline(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene)` - Resolves this reference "inline" without going through a [`Scene`] impl.

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`



## bevy_scene::scene::OnTemplate

*Struct*

A [`Template`] / [`Scene`] that will create an [`Observer`] of a given [`EntityEvent`] on the current [`Scene`] entity.
This is typically initialized using the [`on()`] function, which returns an [`OnTemplate`].

[`Observer`]: bevy_ecs::observer::Observer

**Generic Parameters:**
- I
- E
- M

**Tuple Struct**: `(I, core::marker::PhantomData<fn(...)>)`

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, _context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`
- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_scene::scene::PatchFromTemplate

*Trait*

A helper function that returns a [`TemplatePatch`] [`Scene`] for something that implements [`FromTemplate`].
It will use [`FromTemplate::Template`] as the "patched template".

**Methods:**

- `Template`: The [`Template`] that will be patched.
- `patch`: Takes a "patch function" `func`, and turns it into a [`TemplatePatch`].



## bevy_scene::scene::PatchTemplate

*Trait*

A helper function that returns a [`TemplatePatch`] [`Scene`] for something that implements [`Template`].

**Methods:**

- `patch_template`: Takes a "patch function" `func` that patches this [`Template`], and turns it into a [`TemplatePatch`].



## bevy_scene::scene::RelatedScenes

*Struct*

A [`Scene`] that adds a [`SceneList`] as "related scenes", using the `R` [`RelationshipTarget`]

**Generic Parameters:**
- R

**Fields:**
- `related_template_list: Box<dyn SceneList>` - The related [`SceneList`]. Each entity described in the list will be spawned and added to the [`RelationshipTarget`],
- `marker: core::marker::PhantomData<R>` - Marker holding the `R` type.

**Methods:**

- `fn new<L>(list: L) -> Self` - Creates a new [`RelatedScenes`] with the given `list`.

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`



## bevy_scene::scene::ResolveContext

*Struct*

Context used by [`Scene`] implementations during [`Scene::resolve`].

**Generic Parameters:**
- 'a

**Fields:**
- `assets: &'a bevy_asset::AssetServer` - The current asset server
- `patches: &'a bevy_asset::Assets<crate::ScenePatch>` - The current [`ScenePatch`] asset collection
- `cached: Option<&'a crate::ScenePatch>` - The currently cached [`ScenePatch`], if there is one.



## bevy_scene::scene::ResolveSceneError

*Enum*

An [`Error`] that occurs during [`Scene::resolve`].

**Variants:**
- `MissingSceneDependency(bevy_asset::AssetPath<'static>)` - Caused when a dependency listed in [`Scene::register_dependencies`] is not available when calling [`Scene::resolve`]
- `CachedSceneError(crate::CachedSceneError)` - Caused when including a cached scene during [`Scene::resolve`] fails.
- `MissingScene` - Caused when a [`Scene`]/[`SceneList`] is not present on the scene asset.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: CachedSceneError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_scene::scene::Scene

*Trait*

Conceptually, a [`Scene`] describes what a spawned [`Entity`] should look like. This often describes what [`Component`]s the entity should have.

[`Scene`] is _always_ a single top level [`Entity`] / root entity.  For "lists of scenes" / multiple "root" entities, see [`SceneList`]. These are
separate traits for logical reasons: [`World::spawn`] is a "single entity" action. Additionally, "scene caching" only makes sense when both scenes
are "single root entities". A good way to think of this is [`Entity`] vs [`Vec<Entity>`]: these are different types with different APIs and semantics.

## Resolving Scenes

Functionally, a [`Scene`] is something that can contribute to a [`ResolvedScene`] by calling [`Scene::resolve`]. [`Scene`] is inherently composable.
A collection of [`Scene`]s is essentially a description of what a final [`ResolvedScene`] should look like. This is typically done with
tuples of [`Scene`]s (which also implement [`Scene`]).

A [`Scene`] generally does one or more of the following to a [`ResolvedScene`]:
- Adding a new [`Template`]
- Editing an existing [`Template`] (ex: "patching" [`Template`] fields)
- Adding one or more "related" [`ResolvedScene`]s, which will be spawned alongside the root [`ResolvedScene`] and "related" to it via a [`RelationshipTarget`].
- Editing an existing "related" [`ResolvedScene`].
- Setting a [`ScenePatch`] containing a cached [`ResolvedScene`] to apply first.

See [`ResolvedScene`] for more information on how it can be composed.

A [`Scene`] can have dependencies (defined in [`Scene::register_dependencies`]), which _must_ be loaded before calling [`Scene::resolve`], or it
might return a [`ResolveSceneError`].

You generally don't need to resolve [`Scene`]s yourself. Instead use APIs like [`World::spawn_scene`] or [`World::queue_spawn_scene`]

[`World::spawn`]: crate::World::spawn
[`World::spawn_scene`]: crate::WorldSceneExt::spawn_scene
[`World::queue_spawn_scene`]: crate::WorldSceneExt::queue_spawn_scene
[`Entity`]: bevy_ecs::entity::Entity
[`Component`]: bevy_ecs::component::Component

**Methods:**

- `resolve`: This will apply the changes described in this [`Scene`] to the given [`ResolvedScene`]. This should not be called until all of the dependencies
- `register_dependencies`: [`Scene`] can have [`Asset`] dependencies, which _must_ be loaded before calling [`Scene::resolve`] / [`SceneList::resolve_list`] or it might return a [`ResolveSceneError`]!



## bevy_scene::scene::SceneBox

*Trait*

Boxed version of [`Scene`], which enables implementing [`Scene`] for [`Box<dyn Scene>`]. Most
developers do not need to think about or use this trait.

Related: [`SceneListBox`].

## Why does this exist?

[`Scene::resolve`] consumes `self`, which by default is not something that [`Box<dyn Scene>`]
can do in Rust, as `dyn Scene` is "unsized". The "way out" is to have every [`Scene`] type
_also_ know how to resolve itself for `self: Box<Self>`. [`SceneBox`] has a blanket impl
for `Scene + Sized` (which can just rely on the [`Scene`] impl). Then [`Box<dyn Scene>`] has a
manual [`SceneBox`] impl that relies on the _stored_ [`SceneBox::resolve_box`] impl.

[`SceneListBox`]: crate::SceneListBox

**Methods:**

- `resolve_box`: See [`Scene::resolve`].
- `register_dependencies_box`: See [`Scene::register_dependencies`].



## bevy_scene::scene::SceneDependencies

*Struct*

A collection of asset dependencies required by a [`Scene`].

**Tuple Struct**: `()`

**Methods:**

- `fn register_erased(self: & mut Self, type_id: TypeId, path: AssetPath<'static>)` - Registers a new asset dependency with the given `type_id` and `path`. The `type_id` should match
- `fn register<A>(self: & mut Self, path: AssetPath<'static>)` - Registers a new asset dependency with the given `A` type and `path`. `A` should match
- `fn iter(self: &Self) -> impl Trait` - Iterates the current dependencies.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_scene::scene::SceneDependency

*Struct*

An asset dependency of a [`Scene`].

**Fields:**
- `path: bevy_asset::AssetPath<'static>` - The path of the asset.
- `type_id: core::any::TypeId` - The type of the asset.



## bevy_scene::scene::SceneFunction

*Struct*

A [`Scene`] that uses a function `F` to perform arbitrary [`Scene`] logic.

**Generic Parameters:**
- F

**Tuple Struct**: `(F)`

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`



## bevy_scene::scene::SceneListScope

*Struct*

A [`SceneList`] that will create a new "entity scope" and fully resolve the given scene list `L` on top of the current [`Vec<ResolvedScene>`]
(using that scope). It is not cached.

**Generic Parameters:**
- L

**Tuple Struct**: `(L)`

**Trait Implementations:**

- **SceneList**
  - `fn resolve_list(self: Self, context: & mut ResolveContext, scenes: & mut Vec<ResolvedScene>) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`



## bevy_scene::scene::SceneScope

*Struct*

A [`Scene`] that will create a new "entity scope" and fully resolve the given scene `S` on top of the current [`ResolvedScene`] (using that scope).
It is not cached.

**Generic Parameters:**
- S

**Tuple Struct**: `(S)`

**Trait Implementations:**

- **SceneList**
  - `fn resolve_list(self: Self, context: & mut ResolveContext, scenes: & mut Vec<ResolvedScene>) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`
- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`



## bevy_scene::scene::TemplatePatch

*Struct*

A [`Scene`] that patches a [`Template`] of type `T` with a given function `F`.

Functionally, a [`TemplatePatch`] scene will initialize a [`Default`] value of the patched
template if it does not already exist in the [`ResolvedScene`], then it will apply the patch on top
of the current [`Template`] in the [`ResolvedScene`].

This is usually created by the [`PatchTemplate`] or [`PatchFromTemplate`] traits.

This enables defining things like "field" patches, which set specific fields without overriding
any other fields:
```
# use bevy_ecs::prelude::*;
# use bevy_scene::PatchFromTemplate;
#[derive(FromTemplate)]
struct Position {
    x: usize,
    y: usize,
}

let patch = Position::patch(|position_template, context| {
    position_template.x = 10;
});

let position = Position { x: 0, y: 0};
// applying patch to position would result in { x: 10, y: 0 }
```

**Generic Parameters:**
- F
- T

**Tuple Struct**: `(F, core::marker::PhantomData<T>)`

**Trait Implementations:**

- **Scene**
  - `fn resolve(self: Self, context: & mut ResolveContext, scene: & mut ResolvedScene) -> Result<(), ResolveSceneError>`



## bevy_scene::scene::on

*Function*

Returns an [`OnTemplate`] that will create an [`Observer`] of a given [`EntityEvent`] on the current [`Scene`] entity.

[`Observer`]: bevy_ecs::observer::Observer

```rust
fn on<I, E, M>(observer: I) -> OnTemplate<I, E, M>
```



## bevy_scene::scene::template_value

*Function*

Returns a [`Scene`] that completely overwrites the current value of a [`Template`] `T` with the given `value`.
The `value` is cloned each time the [`Template`] is built.

```rust
fn template_value<T>(value: T) -> InsertTemplate
```




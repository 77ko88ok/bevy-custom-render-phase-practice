**bevy_scene > spawn**

# Module: spawn

## Contents

**Structs**

- [`QueuedScenes`](#queuedscenes) - A [`Resource`] that tracks entities / scenes that have been queued to spawn.
- [`WaitingScenes`](#waitingscenes) - A [`Resource`] that tracks entities / scenes that are waiting for an asset to load

**Functions**

- [`on_add_scene_patch_instance`](#on_add_scene_patch_instance) - An [`Observer`] system that queues newly added [`ScenePatchInstance`] entities.
- [`resolve_scene_patches`](#resolve_scene_patches) - A [`System`] that resolves [`ScenePatch`] and [`SceneListPatch`] assets whose dependencies have been fully loaded.
- [`spawn_queued`](#spawn_queued) - A system that spawns queued scenes when they are loaded.

**Traits**

- [`CommandsSceneExt`](#commandssceneext) - Adds scene spawning functionality to [`Commands`].
- [`EntityCommandsSceneExt`](#entitycommandssceneext) - Adds scene functionality to [`EntityWorldMut`].
- [`EntityWorldMutSceneExt`](#entityworldmutsceneext) - Adds scene functionality to [`EntityWorldMut`].
- [`WorldSceneExt`](#worldsceneext) - Adds scene spawning functionality to [`World`].

---

## bevy_scene::spawn::CommandsSceneExt

*Trait*

Adds scene spawning functionality to [`Commands`].

**Methods:**

- `spawn_scene`: Spawns the given [`Scene`] as soon as [`Commands`] are applied. This will resolve the Scene (using [`Scene::resolve`]). If that fails (for example, if there are dependencies that have not been
- `queue_spawn_scene`: Queues the `scene` to be spawned. This will evaluate the `scene`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved and spawned
- `spawn_scene_list`: Spawns the given [`SceneList`] as soon as [`Commands`] are applied. This will resolve the scene list (using [`SceneList::resolve_list`]). If that fails (for example, if there are dependencies that have not been
- `queue_spawn_scene_list`: Queues the `scene_list` to be spawned. This will evaluate the `scene_list`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved



## bevy_scene::spawn::EntityCommandsSceneExt

*Trait*

Adds scene functionality to [`EntityWorldMut`].

**Methods:**

- `queue_spawn_related_scenes`: Spawns a [`SceneList`], where each entity is related to the current entity using [`RelationshipTarget::Relationship`].
- `apply_scene`: Applies the given [`Scene`] to the current entity as soon as [`Commands`] are applied. This will resolve the Scene (using [`Scene::resolve`]). If that fails (for example, if there are dependencies that have not been
- `queue_apply_scene`: Queues the `scene` to be applied. This will evaluate the `scene`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved and spawned



## bevy_scene::spawn::EntityWorldMutSceneExt

*Trait*

Adds scene functionality to [`EntityWorldMut`].

**Methods:**

- `queue_spawn_related_scenes`: Spawns a [`SceneList`], where each entity is related to the current entity using [`RelationshipTarget::Relationship`].
- `apply_scene`: Applies the given [`Scene`] to the current entity immediately. This will resolve the Scene (using [`Scene::resolve`]). If that fails (for example, if there are dependencies that have not been
- `queue_apply_scene`: Queues the `scene` to be applied. This will evaluate the `scene`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved and spawned



## bevy_scene::spawn::QueuedScenes

*Struct*

A [`Resource`] that tracks entities / scenes that have been queued to spawn.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_scene::spawn::WaitingScenes

*Struct*

A [`Resource`] that tracks entities / scenes that are waiting for an asset to load

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_scene::spawn::WorldSceneExt

*Trait*

Adds scene spawning functionality to [`World`].

**Methods:**

- `spawn_scene`: Spawns the given [`Scene`] immediately. This will resolve the Scene (using [`Scene::resolve`]). If that fails (for example, if there are dependencies that have not been
- `queue_spawn_scene`: Queues the `scene` to be spawned. This will evaluate the `scene`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved and spawned
- `spawn_scene_list`: Spawns the given [`SceneList`] immediately. This will resolve the scene list (using [`SceneList::resolve_list`]). If that fails (for example, if there are dependencies that have not been
- `queue_spawn_scene_list`: Queues the `scene_list` to be spawned. This will evaluate the `scene_list`'s dependencies (via [`Scene::register_dependencies`]) and queue it to be resolved



## bevy_scene::spawn::on_add_scene_patch_instance

*Function*

An [`Observer`] system that queues newly added [`ScenePatchInstance`] entities.

```rust
fn on_add_scene_patch_instance(add: On<Add<crate::ScenePatchInstance>>, queued_scenes: ResMut<QueuedScenes>, instances: Query<&crate::ScenePatchInstance>)
```



## bevy_scene::spawn::resolve_scene_patches

*Function*

A [`System`] that resolves [`ScenePatch`] and [`SceneListPatch`] assets whose dependencies have been fully loaded.

```rust
fn resolve_scene_patches(events: MessageReader<bevy_asset::AssetEvent<crate::ScenePatch>>, list_events: MessageReader<bevy_asset::AssetEvent<crate::SceneListPatch>>, assets: Res<bevy_asset::AssetServer>, patches: ResMut<bevy_asset::Assets<crate::ScenePatch>>, list_patches: ResMut<bevy_asset::Assets<crate::SceneListPatch>>, waiting: ResMut<WaitingScenes>)
```



## bevy_scene::spawn::spawn_queued

*Function*

A system that spawns queued scenes when they are loaded.

```rust
fn spawn_queued(world: & mut World, scene_patch_instances: & mut QueryState<&crate::ScenePatchInstance>, queued: Local<QueuedScenes>, bundle_scratch: Local<bevy_ecs::bundle::BundleScratch>, reader: Local<bevy_ecs::message::MessageCursor<bevy_asset::AssetEvent<crate::ScenePatch>>>, list_reader: Local<bevy_ecs::message::MessageCursor<bevy_asset::AssetEvent<crate::SceneListPatch>>>)
```




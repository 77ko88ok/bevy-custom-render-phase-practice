**bevy_world_serialization > world_asset_spawner > WorldInstanceSpawner**

# Module: world_asset_spawner::WorldInstanceSpawner

## Contents

**Functions**

- [`despawn`](#despawn) - Schedule the despawn of all instances of the provided world asset.
- [`despawn_dynamic`](#despawn_dynamic) - Schedule the despawn of all instances of the provided dynamic world.
- [`despawn_dynamic_sync`](#despawn_dynamic_sync) - Immediately despawns all instances of a dynamic world.
- [`despawn_instance`](#despawn_instance) - Schedule the despawn of a world asset instance, removing all its entities from the world.
- [`despawn_instance_sync`](#despawn_instance_sync) - Immediately despawns a world asset instance, removing all its entities from the world.
- [`despawn_queued_dynamic_world_instances`](#despawn_queued_dynamic_world_instances) - Immediately despawns all world asset instances scheduled for despawn.
- [`despawn_queued_world_asset_instances`](#despawn_queued_world_asset_instances) - Immediately despawns all instances scheduled for despawn by despawning their instances.
- [`despawn_sync`](#despawn_sync) - Immediately despawns all instances of a world asset.
- [`instance_is_ready`](#instance_is_ready) - Check that a world asset instance spawned previously is ready to use
- [`spawn`](#spawn) - Schedule the spawn of a new instance of the provided world asset.
- [`spawn_as_child`](#spawn_as_child) - Schedule the spawn of a new instance of the provided world asset as a child of `parent`.
- [`spawn_dynamic`](#spawn_dynamic) - Schedule the spawn of a new instance of the provided dynamic world.
- [`spawn_dynamic_as_child`](#spawn_dynamic_as_child) - Schedule the spawn of a new instance of the provided dynamic world as a child of `parent`.
- [`spawn_dynamic_sync`](#spawn_dynamic_sync) - Immediately spawns a new instance of the provided dynamic world.
- [`spawn_queued_instances`](#spawn_queued_instances) - Immediately spawns all instances scheduled for spawn.
- [`spawn_sync`](#spawn_sync) - Immediately spawns a new instance of the provided world asset.
- [`update_spawned_dynamic_worlds`](#update_spawned_dynamic_worlds) - Iterate through all instances of the provided dynamic worlds and update those immediately.
- [`update_spawned_instances`](#update_spawned_instances) - Iterate through all instances of the provided worlds and update those immediately.

---

## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn

*Function*

Schedule the despawn of all instances of the provided world asset.

```rust
fn despawn<impl Into<AssetId<WorldAsset>>>(self: & mut Self, id: impl Trait)
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_dynamic

*Function*

Schedule the despawn of all instances of the provided dynamic world.

```rust
fn despawn_dynamic<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, id: impl Trait)
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_dynamic_sync

*Function*

Immediately despawns all instances of a dynamic world.

```rust
fn despawn_dynamic_sync<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<(), WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_instance

*Function*

Schedule the despawn of a world asset instance, removing all its entities from the world.

Note: this will despawn _all_ entities associated with this instance, including those
that have been removed from the hierarchy. To despawn _only_ entities still in the hierarchy,
despawn the relevant root entity directly.

```rust
fn despawn_instance(self: & mut Self, instance_id: InstanceId)
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_instance_sync

*Function*

Immediately despawns a world asset instance, removing all its entities from the world.

```rust
fn despawn_instance_sync(self: & mut Self, world: & mut World, instance_id: &InstanceId)
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_queued_dynamic_world_instances

*Function*

Immediately despawns all world asset instances scheduled for despawn.

```rust
fn despawn_queued_dynamic_world_instances(self: & mut Self, world: & mut World)
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_queued_world_asset_instances

*Function*

Immediately despawns all instances scheduled for despawn by despawning their instances.

```rust
fn despawn_queued_world_asset_instances(self: & mut Self, world: & mut World) -> Result<(), WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::despawn_sync

*Function*

Immediately despawns all instances of a world asset.

```rust
fn despawn_sync<impl Into<AssetId<WorldAsset>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<(), WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::instance_is_ready

*Function*

Check that a world asset instance spawned previously is ready to use

```rust
fn instance_is_ready(self: &Self, instance_id: InstanceId) -> bool
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn

*Function*

Schedule the spawn of a new instance of the provided world asset.

```rust
fn spawn<impl Into<Handle<WorldAsset>>>(self: & mut Self, id: impl Trait) -> InstanceId
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_as_child

*Function*

Schedule the spawn of a new instance of the provided world asset as a child of `parent`.

```rust
fn spawn_as_child<impl Into<Handle<WorldAsset>>>(self: & mut Self, id: impl Trait, parent: Entity) -> InstanceId
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_dynamic

*Function*

Schedule the spawn of a new instance of the provided dynamic world.

```rust
fn spawn_dynamic<impl Into<Handle<DynamicWorld>>>(self: & mut Self, id: impl Trait) -> InstanceId
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_dynamic_as_child

*Function*

Schedule the spawn of a new instance of the provided dynamic world as a child of `parent`.

```rust
fn spawn_dynamic_as_child<impl Into<Handle<DynamicWorld>>>(self: & mut Self, id: impl Trait, parent: Entity) -> InstanceId
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_dynamic_sync

*Function*

Immediately spawns a new instance of the provided dynamic world.

```rust
fn spawn_dynamic_sync<impl Into<AssetId<DynamicWorld>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<InstanceId, WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_queued_instances

*Function*

Immediately spawns all instances scheduled for spawn.

```rust
fn spawn_queued_instances(self: & mut Self, world: & mut World) -> Result<(), WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::spawn_sync

*Function*

Immediately spawns a new instance of the provided world asset.

```rust
fn spawn_sync<impl Into<AssetId<WorldAsset>>>(self: & mut Self, world: & mut World, id: impl Trait) -> Result<InstanceId, WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::update_spawned_dynamic_worlds

*Function*

Iterate through all instances of the provided dynamic worlds and update those immediately.

Useful for updating already spawned world asset instances after their corresponding dynamic world
has been modified.

```rust
fn update_spawned_dynamic_worlds(self: & mut Self, world: & mut World, dynamic_world_ids: &[AssetId<DynamicWorld>]) -> Result<(), WorldInstanceSpawnError>
```



## bevy_world_serialization::world_asset_spawner::WorldInstanceSpawner::update_spawned_instances

*Function*

Iterate through all instances of the provided worlds and update those immediately.

Useful for updating already spawned world asset instances after their corresponding world asset has been
modified.

```rust
fn update_spawned_instances(self: & mut Self, world: & mut World, world_asset_ids: &[AssetId<WorldAsset>]) -> Result<(), WorldInstanceSpawnError>
```




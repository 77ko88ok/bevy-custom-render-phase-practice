**bevy_ecs > relationship > related_methods**

# Module: relationship::related_methods

## Contents

**Structs**

- [`RelatedSpawner`](#relatedspawner) - Directly spawns related "source" entities with the given [`Relationship`], targeting
- [`RelatedSpawnerCommands`](#relatedspawnercommands) - Uses commands to spawn related "source" entities with the given [`Relationship`], targeting

---

## bevy_ecs::relationship::related_methods::RelatedSpawner

*Struct*

Directly spawns related "source" entities with the given [`Relationship`], targeting
a specific entity.

**Generic Parameters:**
- 'w
- R

**Methods:**

- `fn new(world: &'w  mut World, target: Entity) -> Self` - Creates a new instance that will spawn entities targeting the `target` entity.
- `fn spawn<impl Bundle>(self: & mut Self, bundle: impl Trait) -> EntityWorldMut` - Spawns an entity with the given `bundle` and an `R` relationship targeting the `target`
- `fn spawn_empty(self: & mut Self) -> EntityWorldMut` - Spawns an entity with an `R` relationship targeting the `target`
- `fn target_entity(self: &Self) -> Entity` - Returns the "target entity" used when spawning entities with an `R` [`Relationship`].
- `fn world(self: &Self) -> &World` - Returns a reference to the underlying [`World`].
- `fn world_mut(self: & mut Self) -> & mut World` - Returns a mutable reference to the underlying [`World`].



## bevy_ecs::relationship::related_methods::RelatedSpawnerCommands

*Struct*

Uses commands to spawn related "source" entities with the given [`Relationship`], targeting
a specific entity.

**Generic Parameters:**
- 'w
- R

**Methods:**

- `fn new(commands: Commands<'w, 'w>, target: Entity) -> Self` - Creates a new instance that will spawn entities targeting the `target` entity.
- `fn reborrow(self: & mut Self) -> RelatedSpawnerCommands<R>` - Returns a [`RelatedSpawnerCommands`] with a smaller lifetime.
- `fn spawn<impl Bundle>(self: & mut Self, bundle: impl Trait) -> EntityCommands` - Spawns an entity with the given `bundle` and an `R` relationship targeting the `target`
- `fn spawn_empty(self: & mut Self) -> EntityCommands` - Spawns an entity with an `R` relationship targeting the `target`
- `fn target_entity(self: &Self) -> Entity` - Returns the "target entity" used when spawning entities with an `R` [`Relationship`].
- `fn commands(self: & mut Self) -> Commands` - Returns the underlying [`Commands`].
- `fn commands_mut(self: & mut Self) -> & mut Commands<'w, 'w>` - Returns a mutable reference to the underlying [`Commands`].




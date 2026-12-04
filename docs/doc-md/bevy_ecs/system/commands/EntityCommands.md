**bevy_ecs > system > commands > EntityCommands**

# Module: system::commands::EntityCommands

## Contents

**Functions**

- [`add_one_related`](#add_one_related) - Relates the given entity to this with the relation `R`.
- [`add_related`](#add_related) - Relates the given entities to this entity with the relation `R`.
- [`clone_and_spawn_with_opt_out`](#clone_and_spawn_with_opt_out) - Spawns a clone of this entity and allows configuring cloning behavior
- [`despawn`](#despawn) - Despawns the entity.
- [`despawn_related`](#despawn_related) - Despawns entities that relate to this one via the given [`RelationshipTarget`].
- [`detach_all_related`](#detach_all_related) - Removes the relation `R` between this entity and all its related entities.
- [`entry`](#entry) - Get an [`EntityEntryCommands`] for the [`Component`] `T`,
- [`id`](#id) - Returns the [`Entity`] id of the entity.
- [`insert`](#insert) - Adds a [`Bundle`] of components to the entity.
- [`insert_if`](#insert_if) - Adds a [`Bundle`] of components to the entity if the predicate returns true.
- [`insert_if_new`](#insert_if_new) - Adds a [`Bundle`] of components to the entity without overwriting.
- [`insert_recursive`](#insert_recursive) - Inserts a component or bundle of components into the entity and all related entities,
- [`insert_related`](#insert_related) - Relates the given entities to this entity with the relation `R`, starting at this particular index.
- [`observe`](#observe) - Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
- [`queue`](#queue) - Pushes an [`EntityCommand`] to the queue,
- [`queue_handled`](#queue_handled) - Pushes an [`EntityCommand`] to the queue,
- [`remove`](#remove) - Removes a [`Bundle`] of components from the entity.
- [`retain`](#retain) - Removes all components except the given [`Bundle`] from the entity.
- [`trigger`](#trigger) - Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.
- [`try_insert`](#try_insert) - Adds a [`Bundle`] of components to the entity.
- [`try_insert_if`](#try_insert_if) - Adds a [`Bundle`] of components to the entity if the predicate returns true.
- [`with_children`](#with_children) - Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].

---

## bevy_ecs::system::commands::EntityCommands::add_one_related

*Function*

Relates the given entity to this with the relation `R`.

See [`add_related`](Self::add_related) if you want to relate more than one entity.

```rust
fn add_one_related<R>(self: & mut Self, entity: Entity) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::add_related

*Function*

Relates the given entities to this entity with the relation `R`.

See [`add_one_related`](Self::add_one_related) if you want relate only one entity.

```rust
fn add_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::clone_and_spawn_with_opt_out

*Function*

Spawns a clone of this entity and allows configuring cloning behavior
using [`EntityClonerBuilder`], returning the [`EntityCommands`] of the clone.

The clone will receive all the components of the original that implement
[`Clone`] or [`Reflect`](bevy_reflect::Reflect) except those that are
[denied](EntityClonerBuilder::deny) in the `config`.

See the methods on [`EntityClonerBuilder<OptOut>`] for more options.

# Note

If the original entity does not exist when this command is applied,
the returned entity will have no components.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component, Clone)]
struct ComponentA(u32);
#[derive(Component, Clone)]
struct ComponentB(u32);

fn example_system(mut commands: Commands) {
    // Create a new entity and store its EntityCommands.
    let mut entity = commands.spawn((ComponentA(10), ComponentB(20)));

    // Create a clone of the entity with ComponentA but without ComponentB.
    let mut entity_clone = entity.clone_and_spawn_with_opt_out(|builder| {
        builder.deny::<ComponentB>();
    });
}
# bevy_ecs::system::assert_is_system(example_system);

```rust
fn clone_and_spawn_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> EntityCommands
```



## bevy_ecs::system::commands::EntityCommands::despawn

*Function*

Despawns the entity.

This will emit a warning if the entity does not exist.

# Note

This will also despawn the entities in any [`RelationshipTarget`](crate::relationship::RelationshipTarget)
that is configured to despawn descendants.

For example, this will recursively despawn [`Children`](crate::hierarchy::Children).

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct CharacterToRemove { entity: Entity }
#
fn remove_character_system(
    mut commands: Commands,
    character_to_remove: Res<CharacterToRemove>
) {
    commands.entity(character_to_remove.entity).despawn();
}
# bevy_ecs::system::assert_is_system(remove_character_system);
```

```rust
fn despawn(self: & mut Self)
```



## bevy_ecs::system::commands::EntityCommands::despawn_related

*Function*

Despawns entities that relate to this one via the given [`RelationshipTarget`].
This entity will not be despawned.

```rust
fn despawn_related<S>(self: & mut Self) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::detach_all_related

*Function*

Removes the relation `R` between this entity and all its related entities.

```rust
fn detach_all_related<R>(self: & mut Self) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::entry

*Function*

Get an [`EntityEntryCommands`] for the [`Component`] `T`,
allowing you to modify it or insert it if it isn't already present.

See also [`insert_if_new`](Self::insert_if_new),
which lets you insert a [`Bundle`] without overwriting it.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
#[derive(Component)]
struct Level(u32);


#[derive(Component, Default)]
struct Mana {
    max: u32,
    current: u32,
}

fn level_up_system(mut commands: Commands, player: Res<PlayerEntity>) {
    // If a component already exists then modify it, otherwise insert a default value
    commands
        .entity(player.entity)
        .entry::<Level>()
        .and_modify(|mut lvl| lvl.0 += 1)
        .or_insert(Level(0));

    // Add a default value if none exists, and then modify the existing or new value
    commands
        .entity(player.entity)
        .entry::<Mana>()
        .or_default()
        .and_modify(|mut mana| {
            mana.max += 10;
            mana.current = mana.max;
    });
}

# bevy_ecs::system::assert_is_system(level_up_system);
```

```rust
fn entry<T>(self: & mut Self) -> EntityEntryCommands<T>
```



## bevy_ecs::system::commands::EntityCommands::id

*Function*

Returns the [`Entity`] id of the entity.

# Example

```
# use bevy_ecs::prelude::*;
#
fn my_system(mut commands: Commands) {
    let entity_id = commands.spawn_empty().id();
}
# bevy_ecs::system::assert_is_system(my_system);
```

```rust
fn id(self: &Self) -> Entity
```



## bevy_ecs::system::commands::EntityCommands::insert

*Function*

Adds a [`Bundle`] of components to the entity.

This will overwrite any previous value(s) of the same component type.
See [`EntityCommands::insert_if_new`] to keep the old value instead.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
#[derive(Component)]
struct Health(u32);
#[derive(Component)]
struct Strength(u32);
#[derive(Component)]
struct Defense(u32);

#[derive(Bundle)]
struct CombatBundle {
    health: Health,
    strength: Strength,
}

fn add_combat_stats_system(mut commands: Commands, player: Res<PlayerEntity>) {
    commands
        .entity(player.entity)
        // You can insert individual components:
        .insert(Defense(10))
        // You can also insert pre-defined bundles of components:
        .insert(CombatBundle {
            health: Health(100),
            strength: Strength(40),
        })
        // You can also insert tuples of components and bundles.
        // This is equivalent to the calls above:
        .insert((
            Defense(10),
            CombatBundle {
                health: Health(100),
                strength: Strength(40),
            },
        ));
}
# bevy_ecs::system::assert_is_system(add_combat_stats_system);
```

```rust
fn insert<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::insert_if

*Function*

Adds a [`Bundle`] of components to the entity if the predicate returns true.

This is useful for chaining method calls.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
# impl PlayerEntity { fn is_spectator(&self) -> bool { true } }
#[derive(Component)]
struct StillLoadingStats;
#[derive(Component)]
struct Health(u32);

fn add_health_system(mut commands: Commands, player: Res<PlayerEntity>) {
    commands
        .entity(player.entity)
        .insert_if(Health(10), || !player.is_spectator())
        .remove::<StillLoadingStats>();
}
# bevy_ecs::system::assert_is_system(add_health_system);
```

```rust
fn insert_if<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::insert_if_new

*Function*

Adds a [`Bundle`] of components to the entity without overwriting.

This is the same as [`EntityCommands::insert`], but in case of duplicate
components will leave the old values instead of replacing them with new ones.

See also [`entry`](Self::entry), which lets you modify a [`Component`] if it's present,
as well as initialize it with a default value.

```rust
fn insert_if_new<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::insert_recursive

*Function*

Inserts a component or bundle of components into the entity and all related entities,
traversing the relationship tracked in `S` in a breadth-first manner.

# Warning

This method should only be called on relationships that form a tree-like structure.
Any cycles will cause this method to loop infinitely.

```rust
fn insert_recursive<S, impl Bundle + Clone>(self: & mut Self, bundle: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::insert_related

*Function*

Relates the given entities to this entity with the relation `R`, starting at this particular index.

If the `related` has duplicates, a related entity will take the index of its last occurrence in `related`.
If the indices go out of bounds, they will be clamped into bounds.
This will not re-order existing related entities unless they are in `related`.

```rust
fn insert_related<R>(self: & mut Self, index: usize, related: &[Entity]) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::observe

*Function*

Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
targets this entity.

```rust
fn observe<M, impl IntoEntityObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::queue

*Function*

Pushes an [`EntityCommand`] to the queue,
which will get executed for the current [`Entity`].

The [fallback error handler](crate::error::FallbackErrorHandler)
will be used to handle error cases.
Every [`EntityCommand`] checks whether the entity exists at the time of execution
and returns an error if it does not.

To use a custom error handler, see [`EntityCommands::queue_handled`].

The command can be:
- A custom struct that implements [`EntityCommand`].
- A closure or function that matches the following signature:
  - [`(EntityWorldMut)`](EntityWorldMut)
  - [`(EntityWorldMut)`](EntityWorldMut) `->` [`Result`]
- A built-in command from the [`entity_command`] module.

# Example

```
# use bevy_ecs::prelude::*;
# fn my_system(mut commands: Commands) {
commands
    .spawn_empty()
    // Closures with this signature implement `EntityCommand`.
    .queue(|entity: EntityWorldMut| {
        println!("Executed an EntityCommand for {}", entity.id());
    });
# }
# bevy_ecs::system::assert_is_system(my_system);
```

```rust
fn queue<impl EntityCommand>(self: & mut Self, command: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::queue_handled

*Function*

Pushes an [`EntityCommand`] to the queue,
which will get executed for the current [`Entity`].

The given `error_handler` will be used to handle error cases.
Every [`EntityCommand`] checks whether the entity exists at the time of execution
and returns an error if it does not.

To implicitly use the fallback error handler, see [`EntityCommands::queue`].

The command can be:
- A custom struct that implements [`EntityCommand`].
- A closure or function that matches the following signature:
  - [`(EntityWorldMut)`](EntityWorldMut)
  - [`(EntityWorldMut)`](EntityWorldMut) `->` [`Result`]
- A built-in command from the [`entity_command`] module.

# Example

```
# use bevy_ecs::prelude::*;
# fn my_system(mut commands: Commands) {
use bevy_ecs::error::warn;

commands
    .spawn_empty()
    // Closures with this signature implement `EntityCommand`.
    .queue_handled(
        |entity: EntityWorldMut| -> Result {
            let value: usize = "100".parse()?;
            println!("Successfully parsed the value {} for entity {}", value, entity.id());
            Ok(())
        },
        warn
    );
# }
# bevy_ecs::system::assert_is_system(my_system);
```

```rust
fn queue_handled<impl EntityCommand, impl FnOnce(BevyError, ErrorContext) + Send + 'static>(self: & mut Self, command: impl Trait, error_handler: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::remove

*Function*

Removes a [`Bundle`] of components from the entity.

This will remove all components that intersect with the provided bundle;
the entity does not need to have all the components in the bundle.

This will emit a warning if the entity does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
#[derive(Component)]
struct Health(u32);
#[derive(Component)]
struct Strength(u32);
#[derive(Component)]
struct Defense(u32);

#[derive(Bundle)]
struct CombatBundle {
    health: Health,
    strength: Strength,
}

fn remove_combat_stats_system(mut commands: Commands, player: Res<PlayerEntity>) {
    commands
        .entity(player.entity)
        // You can remove individual components:
        .remove::<Defense>()
        // You can also remove pre-defined bundles of components:
        .remove::<CombatBundle>()
        // You can also remove tuples of components and bundles.
        // This is equivalent to the calls above:
        .remove::<(Defense, CombatBundle)>();
}
# bevy_ecs::system::assert_is_system(remove_combat_stats_system);
```

```rust
fn remove<B>(self: & mut Self) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::retain

*Function*

Removes all components except the given [`Bundle`] from the entity.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
#[derive(Component)]
struct Health(u32);
#[derive(Component)]
struct Strength(u32);
#[derive(Component)]
struct Defense(u32);

#[derive(Bundle)]
struct CombatBundle {
    health: Health,
    strength: Strength,
}

fn remove_combat_stats_system(mut commands: Commands, player: Res<PlayerEntity>) {
    commands
        .entity(player.entity)
        // You can retain a pre-defined Bundle of components,
        // with this removing only the Defense component.
        .retain::<CombatBundle>()
        // You can also retain only a single component.
        .retain::<Health>();
}
# bevy_ecs::system::assert_is_system(remove_combat_stats_system);
```

```rust
fn retain<B>(self: & mut Self) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::trigger

*Function*

Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.

# Example

A surprising number of functions meet the trait bounds for `event_fn`:

```rust
# use bevy_ecs::prelude::*;

#[derive(EntityEvent)]
struct Explode(Entity);

impl From<Entity> for Explode {
   fn from(entity: Entity) -> Self {
      Explode(entity)
   }
}


fn trigger_via_constructor(mut commands: Commands) {
    // The fact that `Explode` is a single-field tuple struct
    // ensures that `Explode(entity)` is a function that generates
    // an EntityEvent, meeting the trait bounds for `event_fn`.
    commands.spawn_empty().trigger(Explode);

}


fn trigger_via_from_trait(mut commands: Commands) {
    // This variant also works for events like `struct Explode { entity: Entity }`
    commands.spawn_empty().trigger(Explode::from);
}

fn trigger_via_closure(mut commands: Commands) {
    commands.spawn_empty().trigger(|entity| Explode(entity));
}
```

```rust
fn trigger<'t, E, impl FnOnce(Entity) -> E>(self: & mut Self, event_fn: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::try_insert

*Function*

Adds a [`Bundle`] of components to the entity.

This will overwrite any previous value(s) of the same component type.

# Note

If the entity does not exist when this command is executed,
the resulting error will be ignored.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct PlayerEntity { entity: Entity }
#[derive(Component)]
struct Health(u32);
#[derive(Component)]
struct Strength(u32);
#[derive(Component)]
struct Defense(u32);

#[derive(Bundle)]
struct CombatBundle {
    health: Health,
    strength: Strength,
}

fn add_combat_stats_system(mut commands: Commands, player: Res<PlayerEntity>) {
    commands.entity(player.entity)
        // You can insert individual components:
        .try_insert(Defense(10))
        // You can also insert tuples of components:
        .try_insert(CombatBundle {
            health: Health(100),
            strength: Strength(40),
        });

    // Suppose this occurs in a parallel adjacent system or process.
    commands.entity(player.entity).despawn();

    // This will not panic nor will it add the component.
    commands.entity(player.entity).try_insert(Defense(5));
}
# bevy_ecs::system::assert_is_system(add_combat_stats_system);
```

```rust
fn try_insert<impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::try_insert_if

*Function*

Adds a [`Bundle`] of components to the entity if the predicate returns true.

This is useful for chaining method calls.

# Note

If the entity does not exist when this command is executed,
the resulting error will be ignored.

```rust
fn try_insert_if<F, impl Bundle>(self: & mut Self, bundle: impl Trait, condition: F) -> & mut Self
```



## bevy_ecs::system::commands::EntityCommands::with_children

*Function*

Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].

```rust
fn with_children<impl FnOnce(&mut RelatedSpawnerCommands<ChildOf>)>(self: & mut Self, func: impl Trait) -> & mut Self
```




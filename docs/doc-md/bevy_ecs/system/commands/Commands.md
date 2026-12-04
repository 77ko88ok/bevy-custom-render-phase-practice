**bevy_ecs > system > commands > Commands**

# Module: system::commands::Commands

## Contents

**Functions**

- [`append`](#append) - Take all commands from `other` and append them to `self`, leaving `other` empty.
- [`entity`](#entity) - Returns the [`EntityCommands`] for the given [`Entity`].
- [`get_entity`](#get_entity) - Returns the [`EntityCommands`] for the requested [`Entity`] if it is valid.
- [`get_spawned_entity`](#get_spawned_entity) - Returns the [`EntityCommands`] for the requested [`Entity`] if it spawned in the world *now*.
- [`insert_batch`](#insert_batch) - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- [`insert_batch_if_new`](#insert_batch_if_new) - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- [`queue`](#queue) - Pushes a generic [`Command`] to the command queue.
- [`queue_handled`](#queue_handled) - Pushes a generic [`Command`] to the command queue.
- [`register_system`](#register_system) - Registers a system and returns its [`SystemId`] so it can later be called by
- [`run_system`](#run_system) - Runs the system corresponding to the given [`SystemId`].
- [`run_system_cached`](#run_system_cached) - Runs a cached system, registering it if necessary.
- [`run_system_cached_with`](#run_system_cached_with) - Runs a cached system with an input, registering it if necessary.
- [`run_system_with`](#run_system_with) - Runs the system corresponding to the given [`SystemId`] with input.
- [`spawn`](#spawn) - Spawns a new [`Entity`] with the given components
- [`spawn_batch`](#spawn_batch) - Spawns multiple entities with the same combination of components,
- [`spawn_empty`](#spawn_empty) - Spawns a new empty [`Entity`] and returns its corresponding [`EntityCommands`].
- [`trigger`](#trigger) - Triggers the given [`Event`], which will run any [`Observer`]s watching for it.
- [`try_insert_batch`](#try_insert_batch) - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
- [`try_insert_batch_if_new`](#try_insert_batch_if_new) - Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,

---

## bevy_ecs::system::commands::Commands::append

*Function*

Take all commands from `other` and append them to `self`, leaving `other` empty.

```rust
fn append(self: & mut Self, other: & mut CommandQueue)
```



## bevy_ecs::system::commands::Commands::entity

*Function*

Returns the [`EntityCommands`] for the given [`Entity`].

This method does not guarantee that commands queued by the returned `EntityCommands`
will be successful, since the entity could be despawned before they are executed.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Resource)]
struct PlayerEntity {
    entity: Entity
}

#[derive(Component)]
struct Label(&'static str);

fn example_system(mut commands: Commands, player: Res<PlayerEntity>) {
    // Get the entity and add a component.
    commands.entity(player.entity).insert(Label("hello world"));
}
# bevy_ecs::system::assert_is_system(example_system);
```

# See also

- [`get_entity`](Self::get_entity) for the fallible version.

```rust
fn entity(self: & mut Self, entity: Entity) -> EntityCommands
```



## bevy_ecs::system::commands::Commands::get_entity

*Function*

Returns the [`EntityCommands`] for the requested [`Entity`] if it is valid.
This method does not guarantee that commands queued by the returned `EntityCommands`
will be successful, since the entity could be despawned before they are executed.
This also does not error when the entity has not been spawned.
For that behavior, see [`get_spawned_entity`](Self::get_spawned_entity),
which should be preferred for accessing entities you expect to already be spawned, like those found from a query.
For details on entity spawning vs validity, see [`entity`](crate::entity) module docs.

# Errors

Returns [`InvalidEntityError`] if the requested entity does not exist.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Resource)]
struct PlayerEntity {
    entity: Entity
}

#[derive(Component)]
struct Label(&'static str);

fn example_system(mut commands: Commands, player: Res<PlayerEntity>) -> Result {
    // Get the entity if it still exists and store the `EntityCommands`.
    // If it doesn't exist, the `?` operator will propagate the returned error
    // to the system, and the system will pass it to an error handler.
    let mut entity_commands = commands.get_entity(player.entity)?;

    // Add a component to the entity.
    entity_commands.insert(Label("hello world"));

    // Return from the system successfully.
    Ok(())
}
# bevy_ecs::system::assert_is_system::<(), (), _>(example_system);
```

# See also

- [`entity`](Self::entity) for the infallible version.

```rust
fn get_entity(self: & mut Self, entity: Entity) -> Result<EntityCommands, InvalidEntityError>
```



## bevy_ecs::system::commands::Commands::get_spawned_entity

*Function*

Returns the [`EntityCommands`] for the requested [`Entity`] if it spawned in the world *now*.
Note that for entities that have not been spawned *yet*, like ones from [`spawn`](Self::spawn), this will error.
If that is not desired, try [`get_entity`](Self::get_entity).
This should be used over [`get_entity`](Self::get_entity) when you expect the entity to already be spawned in the world.
If the entity is valid but not yet spawned, this will error that information, where [`get_entity`](Self::get_entity) would succeed, leading to potentially surprising results.
For details on entity spawning vs validity, see [`entity`](crate::entity) module docs.

This method does not guarantee that commands queued by the returned `EntityCommands`
will be successful, since the entity could be despawned before they are executed.

# Errors

Returns [`EntityNotSpawnedError`] if the requested entity does not exist.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Resource)]
struct PlayerEntity {
    entity: Entity
}

#[derive(Component)]
struct Label(&'static str);

fn example_system(mut commands: Commands, player: Res<PlayerEntity>) -> Result {
    // Get the entity if it still exists and store the `EntityCommands`.
    // If it doesn't exist, the `?` operator will propagate the returned error
    // to the system, and the system will pass it to an error handler.
    let mut entity_commands = commands.get_spawned_entity(player.entity)?;

    // Add a component to the entity.
    entity_commands.insert(Label("hello world"));

    // Return from the system successfully.
    Ok(())
}
# bevy_ecs::system::assert_is_system::<(), (), _>(example_system);
```

# See also

- [`entity`](Self::entity) for the infallible version.

```rust
fn get_spawned_entity(self: & mut Self, entity: Entity) -> Result<EntityCommands, EntityNotSpawnedError>
```



## bevy_ecs::system::commands::Commands::insert_batch

*Function*

Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
based on a batch of `(Entity, Bundle)` pairs.

A batch can be any type that implements [`IntoIterator`]
and contains `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`](alloc::vec::Vec)
or an array `[(Entity, Bundle); N]`.

This will overwrite any pre-existing components shared by the [`Bundle`] type.
Use [`Commands::insert_batch_if_new`] to keep the pre-existing components instead.

This method is equivalent to iterating the batch
and calling [`insert`](EntityCommands::insert) for each pair,
but is faster by caching data that is shared between entities.

# Fallible

This command will fail if any of the given entities do not exist.

It will internally return a [`TryInsertBatchError`](crate::world::error::TryInsertBatchError),
which will be handled by the [fallback error handler](crate::error::FallbackErrorHandler).

```rust
fn insert_batch<I, B>(self: & mut Self, batch: I)
```



## bevy_ecs::system::commands::Commands::insert_batch_if_new

*Function*

Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
based on a batch of `(Entity, Bundle)` pairs.

A batch can be any type that implements [`IntoIterator`]
and contains `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`](alloc::vec::Vec)
or an array `[(Entity, Bundle); N]`.

This will keep any pre-existing components shared by the [`Bundle`] type
and discard the new values.
Use [`Commands::insert_batch`] to overwrite the pre-existing components instead.

This method is equivalent to iterating the batch
and calling [`insert_if_new`](EntityCommands::insert_if_new) for each pair,
but is faster by caching data that is shared between entities.

# Fallible

This command will fail if any of the given entities do not exist.

It will internally return a [`TryInsertBatchError`](crate::world::error::TryInsertBatchError),
which will be handled by the [fallback error handler](crate::error::FallbackErrorHandler).

```rust
fn insert_batch_if_new<I, B>(self: & mut Self, batch: I)
```



## bevy_ecs::system::commands::Commands::queue

*Function*

Pushes a generic [`Command`] to the command queue.

If the [`Command`] returns a [`Result`],
it will be handled using the [fallback error handler](crate::error::FallbackErrorHandler).

To use a custom error handler, see [`Commands::queue_handled`].

The command can be:
- A custom struct that implements [`Command`].
- A closure or function that matches one of the following signatures:
  - [`(&mut World)`](World)
- A built-in command from the [`command`] module.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Resource, Default)]
struct Counter(u64);

struct AddToCounter(String);

impl Command for AddToCounter {
    type Out = Result;

    fn apply(self, world: &mut World) -> Result {
        let mut counter = world.get_resource_or_insert_with(Counter::default);
        let amount: u64 = self.0.parse()?;
        counter.0 += amount;
        Ok(())
    }
}

fn add_three_to_counter_system(mut commands: Commands) {
    commands.queue(AddToCounter("3".to_string()));
}

fn add_twenty_five_to_counter_system(mut commands: Commands) {
    commands.queue(|world: &mut World| {
        let mut counter = world.get_resource_or_insert_with(Counter::default);
        counter.0 += 25;
    });
}
# bevy_ecs::system::assert_is_system(add_three_to_counter_system);
# bevy_ecs::system::assert_is_system(add_twenty_five_to_counter_system);
```

```rust
fn queue<impl Command>(self: & mut Self, command: impl Trait)
```



## bevy_ecs::system::commands::Commands::queue_handled

*Function*

Pushes a generic [`Command`] to the command queue.

If the [`Command`] returns a [`Result`],
the given `error_handler` will be used to handle error cases.

To implicitly use the fallback error handler, see [`Commands::queue`].

The command can be:
- A custom struct that implements [`Command`].
- A closure or function that matches one of the following signatures:
  - [`(&mut World)`](World)
  - [`(&mut World)`](World) `->` [`Result`]
- A built-in command from the [`command`] module.

# Example

```
# use bevy_ecs::prelude::*;
use bevy_ecs::error::warn;

#[derive(Resource, Default)]
struct Counter(u64);

struct AddToCounter(String);

impl Command for AddToCounter {
    type Out = Result;

    fn apply(self, world: &mut World) -> Result {
        let mut counter = world.get_resource_or_insert_with(Counter::default);
        let amount: u64 = self.0.parse()?;
        counter.0 += amount;
        Ok(())
    }
}

fn add_three_to_counter_system(mut commands: Commands) {
    commands.queue_handled(AddToCounter("3".to_string()), warn);
}

fn add_twenty_five_to_counter_system(mut commands: Commands) {
    commands.queue(|world: &mut World| {
        let mut counter = world.get_resource_or_insert_with(Counter::default);
        counter.0 += 25;
    });
}
# bevy_ecs::system::assert_is_system(add_three_to_counter_system);
# bevy_ecs::system::assert_is_system(add_twenty_five_to_counter_system);
```

```rust
fn queue_handled<impl Command, impl FnOnce(BevyError, ErrorContext) + Send + 'static>(self: & mut Self, command: impl Trait, error_handler: impl Trait)
```



## bevy_ecs::system::commands::Commands::register_system

*Function*

Registers a system and returns its [`SystemId`] so it can later be called by
[`Commands::run_system`] or [`World::run_system`].

This is different from adding systems to a [`Schedule`](crate::schedule::Schedule),
because the [`SystemId`] that is returned can be used anywhere in the [`World`] to run the associated system.

Using a [`Schedule`](crate::schedule::Schedule) is still preferred for most cases
due to its better performance and ability to run non-conflicting systems simultaneously.

# Note

If the same system is registered more than once,
each registration will be considered a different system,
and they will each be given their own [`SystemId`].

If you want to avoid registering the same system multiple times,
consider using [`Commands::run_system_cached`] or storing the [`SystemId`]
in a [`Local`](crate::system::Local).

# Example

```
# use bevy_ecs::{prelude::*, world::CommandQueue, system::SystemId};
#[derive(Resource)]
struct Counter(i32);

fn register_system(
    mut commands: Commands,
    mut local_system: Local<Option<SystemId>>,
) {
    if let Some(system) = *local_system {
        commands.run_system(system);
    } else {
        *local_system = Some(commands.register_system(increment_counter));
    }
}

fn increment_counter(mut value: ResMut<Counter>) {
    value.0 += 1;
}

# let mut world = World::default();
# world.insert_resource(Counter(0));
# let mut queue_1 = CommandQueue::default();
# let systemid = {
#   let mut commands = Commands::new(&mut queue_1, &world);
#   commands.register_system(increment_counter)
# };
# let mut queue_2 = CommandQueue::default();
# {
#   let mut commands = Commands::new(&mut queue_2, &world);
#   commands.run_system(systemid);
# }
# queue_1.append(&mut queue_2);
# queue_1.apply(&mut world);
# assert_eq!(1, world.resource::<Counter>().0);
# bevy_ecs::system::assert_is_system(register_system);
```

```rust
fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>
```



## bevy_ecs::system::commands::Commands::run_system

*Function*

Runs the system corresponding to the given [`SystemId`].
Before running a system, it must first be registered via
[`Commands::register_system`] or [`World::register_system`].

The system is run in an exclusive and single-threaded way.
Running slow systems can become a bottleneck.

There is no way to get the output of a system when run as a command, because the
execution of the system happens later. To get the output of a system, use
[`World::run_system`] or [`World::run_system_with`] instead of running the system as a command.

# Fallible

This command will fail if the given [`SystemId`]
does not correspond to a [`System`](crate::system::System).

It will internally return a [`RegisteredSystemError`](crate::system::system_registry::RegisteredSystemError),
which will be handled by [logging the error at the `warn` level](warn).

```rust
fn run_system<impl Into<SystemId> + Send>(self: & mut Self, id: impl Trait)
```



## bevy_ecs::system::commands::Commands::run_system_cached

*Function*

Runs a cached system, registering it if necessary.

Unlike [`Commands::run_system`], this method does not require manual registration.

The first time this method is called for a particular system,
it will register the system and store its [`SystemId`] in a
[`CachedSystemId`](crate::system::CachedSystemId) resource for later.

If you would rather manage the [`SystemId`] yourself,
or register multiple copies of the same system,
use [`Commands::register_system`] instead.

# Limitations

This method only accepts ZST (zero-sized) systems to guarantee that any two systems of
the same type must be equal. This means that closures that capture the environment, and
function pointers, are not accepted.

If you want to access values from the environment within a system,
consider passing them in as inputs via [`Commands::run_system_cached_with`].

If that's not an option, consider [`Commands::register_system`] instead.

```rust
fn run_system_cached<M, S>(self: & mut Self, system: S)
```



## bevy_ecs::system::commands::Commands::run_system_cached_with

*Function*

Runs a cached system with an input, registering it if necessary.

Unlike [`Commands::run_system_with`], this method does not require manual registration.

To use the supplied input, the system should have a [`SystemInput`] as the first parameter.

The first time this method is called for a particular system,
it will register the system and store its [`SystemId`] in a
[`CachedSystemId`](crate::system::CachedSystemId) resource for later.

If you would rather manage the [`SystemId`] yourself,
or register multiple copies of the same system,
use [`Commands::register_system`] instead.

# Limitations

This method only accepts ZST (zero-sized) systems to guarantee that any two systems of
the same type must be equal. This means that closures that capture the environment, and
function pointers, are not accepted.

If you want to access values from the environment within a system,
consider passing them in as inputs.

If that's not an option, consider [`Commands::register_system`] instead.

```rust
fn run_system_cached_with<I, M, S>(self: & mut Self, system: S, input: <I as >::Inner)
```



## bevy_ecs::system::commands::Commands::run_system_with

*Function*

Runs the system corresponding to the given [`SystemId`] with input.
Before running a system, it must first be registered via
[`Commands::register_system`] or [`World::register_system`].

The system is run in an exclusive and single-threaded way.
Running slow systems can become a bottleneck.

There is no way to get the output of a system when run as a command, because the
execution of the system happens later. To get the output of a system, use
[`World::run_system`] or [`World::run_system_with`] instead of running the system as a command.

# Fallible

This command will fail if the given [`SystemId`]
does not correspond to a [`System`](crate::system::System).

It will internally return a [`RegisteredSystemError`](crate::system::system_registry::RegisteredSystemError),
which will be handled by [logging the error at the `warn` level](warn).

```rust
fn run_system_with<I, impl Into<SystemId<I>> + Send>(self: & mut Self, id: impl Trait, input: <I as >::Inner)
```



## bevy_ecs::system::commands::Commands::spawn

*Function*

Spawns a new [`Entity`] with the given components
and returns the entity's corresponding [`EntityCommands`].

To spawn many entities with the same combination of components,
[`spawn_batch`](Self::spawn_batch) can be used for better performance.

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct ComponentA(u32);
#[derive(Component)]
struct ComponentB(u32);

#[derive(Bundle)]
struct ExampleBundle {
    a: ComponentA,
    b: ComponentB,
}

fn example_system(mut commands: Commands) {
    // Create a new entity with a single component.
    commands.spawn(ComponentA(1));

    // Create a new entity with two components using a "tuple bundle".
    commands.spawn((ComponentA(2), ComponentB(1)));

    // Create a new entity with a component bundle.
    commands.spawn(ExampleBundle {
        a: ComponentA(3),
        b: ComponentB(2),
    });
}
# bevy_ecs::system::assert_is_system(example_system);
```

# See also

- [`spawn_empty`](Self::spawn_empty) to spawn an entity without any components.
- [`spawn_batch`](Self::spawn_batch) to spawn many entities
  with the same combination of components.

```rust
fn spawn<T>(self: & mut Self, bundle: T) -> EntityCommands
```



## bevy_ecs::system::commands::Commands::spawn_batch

*Function*

Spawns multiple entities with the same combination of components,
based on a batch of [`Bundles`](Bundle).

A batch can be any type that implements [`IntoIterator`] and contains bundles,
such as a [`Vec<Bundle>`](alloc::vec::Vec) or an array `[Bundle; N]`.

This method is equivalent to iterating the batch
and calling [`spawn`](Self::spawn) for each bundle,
but is faster by pre-allocating memory and having exclusive [`World`] access.

# Example

```
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Score(u32);

fn example_system(mut commands: Commands) {
    commands.spawn_batch([
        (Name::new("Alice"), Score(0)),
        (Name::new("Bob"), Score(0)),
    ]);
}
# bevy_ecs::system::assert_is_system(example_system);
```

# See also

- [`spawn`](Self::spawn) to spawn an entity with components.
- [`spawn_empty`](Self::spawn_empty) to spawn an entity without components.

```rust
fn spawn_batch<I>(self: & mut Self, batch: I)
```



## bevy_ecs::system::commands::Commands::spawn_empty

*Function*

Spawns a new empty [`Entity`] and returns its corresponding [`EntityCommands`].

# Example

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Label(&'static str);
#[derive(Component)]
struct Strength(u32);
#[derive(Component)]
struct Agility(u32);

fn example_system(mut commands: Commands) {
    // Create a new empty entity.
    commands.spawn_empty();

    // Create another empty entity.
    commands.spawn_empty()
        // Add a new component bundle to the entity.
        .insert((Strength(1), Agility(2)))
        // Add a single component to the entity.
        .insert(Label("hello world"));
}
# bevy_ecs::system::assert_is_system(example_system);
```

# See also

- [`spawn`](Self::spawn) to spawn an entity with components.
- [`spawn_batch`](Self::spawn_batch) to spawn many entities
  with the same combination of components.

```rust
fn spawn_empty(self: & mut Self) -> EntityCommands
```



## bevy_ecs::system::commands::Commands::trigger

*Function*

Triggers the given [`Event`], which will run any [`Observer`]s watching for it.

[`Observer`]: crate::observer::Observer

```rust
fn trigger<'a, impl Event<Trigger<'a> : Default>>(self: & mut Self, event: impl Trait)
```



## bevy_ecs::system::commands::Commands::try_insert_batch

*Function*

Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
based on a batch of `(Entity, Bundle)` pairs.

A batch can be any type that implements [`IntoIterator`]
and contains `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`](alloc::vec::Vec)
or an array `[(Entity, Bundle); N]`.

This will overwrite any pre-existing components shared by the [`Bundle`] type.
Use [`Commands::try_insert_batch_if_new`] to keep the pre-existing components instead.

This method is equivalent to iterating the batch
and calling [`insert`](EntityCommands::insert) for each pair,
but is faster by caching data that is shared between entities.

# Fallible

This command will fail if any of the given entities do not exist.

It will internally return a [`TryInsertBatchError`](crate::world::error::TryInsertBatchError),
which will be handled by [logging the error at the `warn` level](warn).

```rust
fn try_insert_batch<I, B>(self: & mut Self, batch: I)
```



## bevy_ecs::system::commands::Commands::try_insert_batch_if_new

*Function*

Adds a series of [`Bundles`](Bundle) to each [`Entity`] they are paired with,
based on a batch of `(Entity, Bundle)` pairs.

A batch can be any type that implements [`IntoIterator`]
and contains `(Entity, Bundle)` tuples,
such as a [`Vec<(Entity, Bundle)>`](alloc::vec::Vec)
or an array `[(Entity, Bundle); N]`.

This will keep any pre-existing components shared by the [`Bundle`] type
and discard the new values.
Use [`Commands::try_insert_batch`] to overwrite the pre-existing components instead.

This method is equivalent to iterating the batch
and calling [`insert_if_new`](EntityCommands::insert_if_new) for each pair,
but is faster by caching data that is shared between entities.

# Fallible

This command will fail if any of the given entities do not exist.

It will internally return a [`TryInsertBatchError`](crate::world::error::TryInsertBatchError),
which will be handled by [logging the error at the `warn` level](warn).

```rust
fn try_insert_batch_if_new<I, B>(self: & mut Self, batch: I)
```




**bevy_ecs > system > commands > command**

# Module: system::commands::command

## Contents

**Functions**

- [`despawn_all`](#despawn_all) - A [`Command`] that [despawns](crate::system::entity_command::despawn) all entities matching a specific [`QueryFilter`].
- [`despawn_all_where`](#despawn_all_where) - A [`Command`] that [despawns](crate::system::entity_command::despawn) all entities matching a specific [`QueryFilter`] and condition.
- [`init_resource`](#init_resource) - A [`Command`] that inserts a [`Resource`] into the world using a value
- [`insert_batch`](#insert_batch) - A [`Command`] that consumes an iterator to add a series of [`Bundles`](Bundle) to a set of entities.
- [`insert_resource`](#insert_resource) - A [`Command`] that inserts a [`Resource`] into the world.
- [`remove_resource`](#remove_resource) - A [`Command`] that removes a [`Resource`] from the world.
- [`run_schedule`](#run_schedule) - A [`Command`] that runs the schedule corresponding to the given [`ScheduleLabel`].
- [`run_system`](#run_system) - A [`Command`] that runs the system corresponding to the given [`SystemId`].
- [`run_system_cached`](#run_system_cached) - A [`Command`] that runs the given system,
- [`run_system_cached_with`](#run_system_cached_with) - A [`Command`] that runs the given system with the given input value,
- [`run_system_with`](#run_system_with) - A [`Command`] that runs the system corresponding to the given [`SystemId`]
- [`spawn_batch`](#spawn_batch) - A [`Command`] that consumes an iterator of [`Bundles`](Bundle) to spawn a series of entities.
- [`trigger`](#trigger) - Triggers the given [`Event`], which will run any [`Observer`]s watching for it.
- [`trigger_with`](#trigger_with) - Triggers the given [`Event`] using the given [`Trigger`], which will run any [`Observer`]s watching for it.
- [`unregister_system`](#unregister_system) - A [`Command`] that removes a system previously registered with
- [`unregister_system_cached`](#unregister_system_cached) - A [`Command`] that removes a system previously registered with one of the following:
- [`write_message`](#write_message) - A [`Command`] that writes an arbitrary [`Message`].

**Traits**

- [`Command`](#command) - A [`World`] mutation.

---

## bevy_ecs::system::commands::command::Command

*Trait*

A [`World`] mutation.

Should be used with [`Commands::queue`](crate::system::Commands::queue).

The `Out` generic parameter is the returned "output" of the command.

# Usage

```
# use bevy_ecs::prelude::*;
// Our world resource
#[derive(Resource, Default)]
struct Counter(u64);

// Our custom command
struct AddToCounter(u64);

impl Command for AddToCounter {
    type Out = ();

    fn apply(self, world: &mut World) {
        let mut counter = world.get_resource_or_insert_with(Counter::default);
        counter.0 += self.0;
    }
}

fn some_system(mut commands: Commands) {
    commands.queue(AddToCounter(42));
}
```

**Methods:**

- `Out`: The return type of [`apply`](Command::apply).
- `apply`: Applies this command, causing it to mutate the provided `world`.
- `handle_error_with`: Takes a [`Command`] that returns a Result and uses a given error handler function to convert it into
- `handle_error`: Takes a [`Command`] that returns a Result and uses the fallback error handler function to convert it into
- `ignore_error`: Takes a [`Command`] that returns a Result and ignores any error that occurs.



## bevy_ecs::system::commands::command::despawn_all

*Function*

A [`Command`] that [despawns](crate::system::entity_command::despawn) all entities matching a specific [`QueryFilter`].

```rust
fn despawn_all<F>() -> impl Trait
```



## bevy_ecs::system::commands::command::despawn_all_where

*Function*

A [`Command`] that [despawns](crate::system::entity_command::despawn) all entities matching a specific [`QueryFilter`] and condition.

```rust
fn despawn_all_where<D, F, impl FnMut(D::Item<'_, '_>) -> bool + Send + 'static>(cond: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::command::init_resource

*Function*

A [`Command`] that inserts a [`Resource`] into the world using a value
created with the [`FromWorld`] trait.

```rust
fn init_resource<R>() -> impl Trait
```



## bevy_ecs::system::commands::command::insert_batch

*Function*

A [`Command`] that consumes an iterator to add a series of [`Bundles`](Bundle) to a set of entities.

If any entities do not exist in the world, this command will return a
[`TryInsertBatchError`](crate::world::error::TryInsertBatchError).

This is more efficient than inserting the bundles individually.

```rust
fn insert_batch<I, B>(batch: I, insert_mode: crate::InsertMode) -> impl Trait
```



## bevy_ecs::system::commands::command::insert_resource

*Function*

A [`Command`] that inserts a [`Resource`] into the world.

```rust
fn insert_resource<R>(resource: R) -> impl Trait
```



## bevy_ecs::system::commands::command::remove_resource

*Function*

A [`Command`] that removes a [`Resource`] from the world.

```rust
fn remove_resource<R>() -> impl Trait
```



## bevy_ecs::system::commands::command::run_schedule

*Function*

A [`Command`] that runs the schedule corresponding to the given [`ScheduleLabel`].

```rust
fn run_schedule<impl ScheduleLabel>(label: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::command::run_system

*Function*

A [`Command`] that runs the system corresponding to the given [`SystemId`].

```rust
fn run_system<O, impl Into<SystemId<(), O>> + Send>(id: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::command::run_system_cached

*Function*

A [`Command`] that runs the given system,
caching its [`SystemId`] in a [`CachedSystemId`](crate::system::CachedSystemId) resource.

```rust
fn run_system_cached<M, S>(system: S) -> impl Trait
```



## bevy_ecs::system::commands::command::run_system_cached_with

*Function*

A [`Command`] that runs the given system with the given input value,
caching its [`SystemId`] in a [`CachedSystemId`](crate::system::CachedSystemId) resource.

To use the supplied input, the system should have a [`SystemInput`] as the first parameter.

```rust
fn run_system_cached_with<I, M, S>(system: S, input: <I as >::Inner) -> impl Trait
```



## bevy_ecs::system::commands::command::run_system_with

*Function*

A [`Command`] that runs the system corresponding to the given [`SystemId`]
and provides the given input value.

```rust
fn run_system_with<I, impl Into<SystemId<I>> + Send>(id: impl Trait, input: <I as >::Inner) -> impl Trait
```



## bevy_ecs::system::commands::command::spawn_batch

*Function*

A [`Command`] that consumes an iterator of [`Bundles`](Bundle) to spawn a series of entities.

This is more efficient than spawning the entities individually.

```rust
fn spawn_batch<I>(bundles_iter: I) -> impl Trait
```



## bevy_ecs::system::commands::command::trigger

*Function*

Triggers the given [`Event`], which will run any [`Observer`]s watching for it.

[`Observer`]: crate::observer::Observer

```rust
fn trigger<'a, E>(event: E) -> impl Trait
```



## bevy_ecs::system::commands::command::trigger_with

*Function*

Triggers the given [`Event`] using the given [`Trigger`], which will run any [`Observer`]s watching for it.

[`Trigger`]: crate::event::Trigger
[`Observer`]: crate::observer::Observer

```rust
fn trigger_with<E>(event: E, trigger: <E as >::Trigger) -> impl Trait
```



## bevy_ecs::system::commands::command::unregister_system

*Function*

A [`Command`] that removes a system previously registered with
[`Commands::register_system`](crate::system::Commands::register_system) or
[`World::register_system`].

```rust
fn unregister_system<I, O>(system_id: crate::SystemId<I, O>) -> impl Trait
```



## bevy_ecs::system::commands::command::unregister_system_cached

*Function*

A [`Command`] that removes a system previously registered with one of the following:
- [`Commands::run_system_cached`](crate::system::Commands::run_system_cached)
- [`World::run_system_cached`]
- [`World::register_system_cached`]

```rust
fn unregister_system_cached<I, O, M, S>(system: S) -> impl Trait
```



## bevy_ecs::system::commands::command::write_message

*Function*

A [`Command`] that writes an arbitrary [`Message`].

```rust
fn write_message<M>(message: M) -> impl Trait
```




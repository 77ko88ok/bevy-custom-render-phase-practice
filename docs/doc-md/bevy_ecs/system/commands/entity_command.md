**bevy_ecs > system > commands > entity_command**

# Module: system::commands::entity_command

## Contents

**Enums**

- [`EntityCommandError`](#entitycommanderror) - An error that occurs when running an [`EntityCommand`] on a specific entity.

**Functions**

- [`clear`](#clear) - An [`EntityCommand`] that removes all components from an entity.
- [`clone_components`](#clone_components) - An [`EntityCommand`] that clones the specified components of an entity
- [`clone_with_opt_in`](#clone_with_opt_in) - An [`EntityCommand`] that clones parts of an entity onto another entity,
- [`clone_with_opt_out`](#clone_with_opt_out) - An [`EntityCommand`] that clones parts of an entity onto another entity,
- [`despawn`](#despawn) - An [`EntityCommand`] that despawns an entity.
- [`insert`](#insert) - An [`EntityCommand`] that adds the components in a [`Bundle`] to an entity.
- [`insert_by_id`](#insert_by_id) - An [`EntityCommand`] that adds a dynamic component to an entity.
- [`insert_from_world`](#insert_from_world) - An [`EntityCommand`] that adds a component to an entity using
- [`insert_with`](#insert_with) - An [`EntityCommand`] that adds a component to an entity using
- [`log_components`](#log_components) - An [`EntityCommand`] that logs the components of an entity.
- [`move_components`](#move_components) - An [`EntityCommand`] moves the specified components of this entity into another entity.
- [`observe`](#observe) - An [`EntityCommand`] that creates an [`Observer`](crate::observer::Observer)
- [`remove`](#remove) - An [`EntityCommand`] that removes the components in a [`Bundle`] from an entity.
- [`remove_by_id`](#remove_by_id) - An [`EntityCommand`] that removes a dynamic component from an entity.
- [`remove_with_requires`](#remove_with_requires) - An [`EntityCommand`] that removes the components in a [`Bundle`] from an entity,
- [`retain`](#retain) - An [`EntityCommand`] that removes all components from an entity,

**Traits**

- [`EntityCommand`](#entitycommand) - A command which gets executed for a given [`Entity`].

---

## bevy_ecs::system::commands::entity_command::EntityCommand

*Trait*

A command which gets executed for a given [`Entity`].

Should be used with [`EntityCommands::queue`](crate::system::EntityCommands::queue).

The `Out` generic parameter is the returned "output" of the command.

# Examples

```
# use std::collections::HashSet;
# use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommand;
#
# #[derive(Component, PartialEq)]
# struct Name(String);
# impl Name {
#   fn new(s: String) -> Self { Name(s) }
#   fn as_str(&self) -> &str { &self.0 }
# }

#[derive(Resource, Default)]
struct Counter(i64);

/// A `Command` which names an entity based on a global counter.
fn count_name(mut entity: EntityWorldMut) {
    // Get the current value of the counter, and increment it for next time.
    let i = {
        let mut counter = entity.resource_mut::<Counter>();
        let i = counter.0;
        counter.0 += 1;
        i
    };
    // Name the entity after the value of the counter.
    entity.insert(Name::new(format!("Entity #{i}")));
}

// App creation boilerplate omitted...
# let mut world = World::new();
# world.init_resource::<Counter>();
#
# let mut setup_schedule = Schedule::default();
# setup_schedule.add_systems(setup);
# let mut assert_schedule = Schedule::default();
# assert_schedule.add_systems(assert_names);
#
# setup_schedule.run(&mut world);
# assert_schedule.run(&mut world);

fn setup(mut commands: Commands) {
    commands.spawn_empty().queue(count_name);
    commands.spawn_empty().queue(count_name);
}

fn assert_names(named: Query<&Name>) {
    // We use a HashSet because we do not care about the order.
    let names: HashSet<_> = named.iter().map(Name::as_str).collect();
    assert_eq!(names, HashSet::from_iter(["Entity #0", "Entity #1"]));
}
```

**Methods:**

- `Out`: The return type of [`apply`](EntityCommand::apply).
- `apply`: Executes this command for the given [`Entity`].
- `with_entity`: Passes in a specific entity to an [`EntityCommand`], resulting in a [`Command`] that



## bevy_ecs::system::commands::entity_command::EntityCommandError

*Enum*

An error that occurs when running an [`EntityCommand`] on a specific entity.

**Generic Parameters:**
- E

**Variants:**
- `EntityFetchError(crate::error::EntityMutableFetchError)` - The entity this [`EntityCommand`] tried to run on could not be fetched.
- `CommandFailed(E)` - An error that occurred while running the [`EntityCommand`].

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: EntityMutableFetchError) -> Self`



## bevy_ecs::system::commands::entity_command::clear

*Function*

An [`EntityCommand`] that removes all components from an entity.

```rust
fn clear() -> impl Trait
```



## bevy_ecs::system::commands::entity_command::clone_components

*Function*

An [`EntityCommand`] that clones the specified components of an entity
and inserts them into another entity.

```rust
fn clone_components<B>(target: crate::Entity) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::clone_with_opt_in

*Function*

An [`EntityCommand`] that clones parts of an entity onto another entity,
configured through [`EntityClonerBuilder`].

This builder tries to clone every component that was explicitly allowed
from the source entity, for example by using the
[`allow`](EntityClonerBuilder<OptIn>::allow) method.

Required components are also cloned when the target entity does not contain them.

```rust
fn clone_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(target: crate::Entity, config: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::clone_with_opt_out

*Function*

An [`EntityCommand`] that clones parts of an entity onto another entity,
configured through [`EntityClonerBuilder`].

This builder tries to clone every component from the source entity except
for components that were explicitly denied, for example by using the
[`deny`](EntityClonerBuilder<OptOut>::deny) method.

Required components are not considered by denied components and must be
explicitly denied as well if desired.

```rust
fn clone_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(target: crate::Entity, config: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::despawn

*Function*

An [`EntityCommand`] that despawns an entity.

# Note

This will also despawn the entities in any [`RelationshipTarget`](crate::relationship::RelationshipTarget)
that is configured to despawn descendants.

For example, this will recursively despawn [`Children`](crate::hierarchy::Children).

```rust
fn despawn() -> impl Trait
```



## bevy_ecs::system::commands::entity_command::insert

*Function*

An [`EntityCommand`] that adds the components in a [`Bundle`] to an entity.

```rust
fn insert<impl Bundle>(bundle: impl Trait, mode: crate::InsertMode) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::insert_by_id

*Function*

An [`EntityCommand`] that adds a dynamic component to an entity.

# Safety

- [`ComponentId`] must be from the same world as the target entity.
- `T` must have the same layout as the one passed during `component_id` creation.

```rust
fn insert_by_id<T>(component_id: crate::ComponentId, value: T, mode: crate::InsertMode) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::insert_from_world

*Function*

An [`EntityCommand`] that adds a component to an entity using
the component's [`FromWorld`] implementation.

`T::from_world` will only be invoked if the component will actually be inserted.
In other words, `T::from_world` will *not* be invoked if `mode` is [`InsertMode::Keep`]
and the entity already has the component.

```rust
fn insert_from_world<T>(mode: crate::InsertMode) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::insert_with

*Function*

An [`EntityCommand`] that adds a component to an entity using
some function that returns the component.

The function will only be invoked if the component will actually be inserted.
In other words, the function will *not* be invoked if `mode` is [`InsertMode::Keep`]
and the entity already has the component.

```rust
fn insert_with<T, F>(component_fn: F, mode: crate::InsertMode) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::log_components

*Function*

An [`EntityCommand`] that logs the components of an entity.

```rust
fn log_components() -> impl Trait
```



## bevy_ecs::system::commands::entity_command::move_components

*Function*

An [`EntityCommand`] moves the specified components of this entity into another entity.

Components with [`Ignore`] clone behavior will not be moved, while components that
have a [`Custom`] clone behavior will be cloned using it and then removed from the source entity.
All other components will be moved without any other special handling.

Note that this will trigger `on_remove` hooks/observers on this entity and `on_insert`/`on_add` hooks/observers on the target entity.

# Panics

The command will panic when applied if the target entity does not exist.

[`Ignore`]: crate::component::ComponentCloneBehavior::Ignore
[`Custom`]: crate::component::ComponentCloneBehavior::Custom

```rust
fn move_components<B>(target: crate::Entity) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::observe

*Function*

An [`EntityCommand`] that creates an [`Observer`](crate::observer::Observer)
watching for an [`EntityEvent`](crate::event::EntityEvent) of type `E` whose
[`event_target`](crate::event::EntityEvent::event_target) targets this entity.

Accepts any type that implements [`IntoEntityObserver`], including:
- Observer systems (closures or functions implementing [`IntoObserverSystem`](crate::system::IntoObserverSystem))
- Observer systems with run conditions (via `.run_if()`)

```rust
fn observe<M, impl IntoEntityObserver<M>>(observer: impl Trait) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::remove

*Function*

An [`EntityCommand`] that removes the components in a [`Bundle`] from an entity.

```rust
fn remove<T>() -> impl Trait
```



## bevy_ecs::system::commands::entity_command::remove_by_id

*Function*

An [`EntityCommand`] that removes a dynamic component from an entity.

```rust
fn remove_by_id(component_id: crate::ComponentId) -> impl Trait
```



## bevy_ecs::system::commands::entity_command::remove_with_requires

*Function*

An [`EntityCommand`] that removes the components in a [`Bundle`] from an entity,
as well as the required components for each component removed.

```rust
fn remove_with_requires<T>() -> impl Trait
```



## bevy_ecs::system::commands::entity_command::retain

*Function*

An [`EntityCommand`] that removes all components from an entity,
except for those in the given [`Bundle`].

```rust
fn retain<T>() -> impl Trait
```




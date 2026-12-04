**bevy_ecs**

# Module: bevy_ecs

## Contents

**Modules**

- [`archetype`](#archetype) - Types for defining [`Archetype`]s, collections of entities that have the same set of
- [`batching`](#batching) - Types for controlling batching behavior during parallel processing.
- [`bundle`](#bundle) - Types for handling [`Bundle`]s.
- [`change_detection`](#change_detection) - Types that detect when their internal data mutate.
- [`component`](#component) - Types for declaring and storing [`Component`]s.
- [`entity`](#entity) - This module contains all entity types and utilities for interacting with their ids.
- [`entity_disabling`](#entity_disabling) - Disabled entities do not show up in queries unless the query explicitly mentions them.
- [`error`](#error) - Error handling for Bevy systems, commands, and observers.
- [`event`](#event) - [`Event`] functionality.
- [`hierarchy`](#hierarchy) - The canonical "parent-child" [`Relationship`] for entities, driven by
- [`intern`](#intern) - Provides types used to statically intern immutable values.
- [`label`](#label) - Traits used by label implementations
- [`lifecycle`](#lifecycle) - This module contains various tools to allow you to react to component insertion or removal,
- [`message`](#message) - [`Message`] functionality.
- [`name`](#name) - Provides the [`Name`] [`Component`], used for identifying an [`Entity`].
- [`never`](#never) - A workaround for the `!` type in stable Rust.
- [`observer`](#observer) - Observers are a push-based tool for responding to [`Event`]s. The [`Observer`] component holds a [`System`] that runs whenever a matching [`Event`]
- [`prelude`](#prelude) - The ECS prelude.
- [`query`](#query) - Contains APIs for retrieving component data from the world.
- [`reflect`](#reflect) - Types that enable reflection support.
- [`relationship`](#relationship) - This module provides functionality to link entities to each other using specialized components called "relationships". See the [`Relationship`] trait for more info.
- [`resource`](#resource) - Resources are unique, singleton-like data types that can be accessed from systems and stored in the [`World`](crate::world::World).
- [`schedule`](#schedule) - Contains APIs for ordering systems and executing them on a [`World`](crate::world::World)
- [`spawn`](#spawn) - Entity spawning abstractions, largely focused on spawning related hierarchies of entities. See [`related`](crate::related) and [`SpawnRelated`]
- [`storage`](#storage) - Storage layouts for ECS data.
- [`system`](#system) - Tools for controlling behavior in an ECS application.
- [`template`](#template) - Functionality that relates to the [`Template`] trait.
- [`traversal`](#traversal) - A trait for components that let you traverse the ECS.
- [`world`](#world) - Defines the [`World`] and APIs for accessing it directly.

**Macros**

- [`bail`](#bail) - Returns early with an error.
- [`bevy_error`](#bevy_error) - Creates a new [`BevyError`] from a string.
- [`children`](#children) - Returns a [`SpawnRelatedBundle`] that will insert the [`Children`] component, spawn a [`SpawnableList`] of entities with given bundles that
- [`define_label`](#define_label) - Macro to define a new label trait.
- [`ensure`](#ensure) - Returns early with an error if a condition is false.
- [`related`](#related) - Returns a [`SpawnRelatedBundle`] that will insert the given [`RelationshipTarget`], spawn a [`SpawnableList`] of entities with given bundles that

---

## Module: archetype

Types for defining [`Archetype`]s, collections of entities that have the same set of
components.

An archetype uniquely describes a group of entities that share the same components:
a world only has one archetype for each unique combination of components, and all
entities that have those components and only those components belong to that
archetype.

Archetypes are not to be confused with [`Table`]s. Each archetype stores its table
components in one table, and each archetype uniquely points to one table, but multiple
archetypes may store their table components in the same table. These archetypes
differ only by the [`SparseSet`] components.

Like tables, archetypes can be created but are never cleaned up. Empty archetypes are
not removed, and persist until the world is dropped.

Archetypes can be fetched from [`Archetypes`], which is accessible via [`World::archetypes`].

[`Table`]: crate::storage::Table
[`World::archetypes`]: crate::world::World::archetypes



## bevy_ecs::bail

*Declarative Macro*

Returns early with an error.

Equivalent to <code>return Err([bevy_error!(\...)](bevy_error!))</code>
As a result the returned error defaults to [`Severity::Panic`]. As with
`bevy_error!` the severity can be changed by providing a severity as the
first argument. To return early only when a condition is false, use
[`ensure!`](crate::ensure!).

# Example
```
use bevy_ecs::{bail, error::{BevyError, Severity}};

fn do_some_stuff(val: i32) -> Result<(), BevyError> {
    if val < 0 {
        bail!(Severity::Warning, "Something is broken: {}", val);
    } else if val == 0 {
        bail!("Value really can't be zero");
    }

    // ...
    Ok(())
}
```

```rust
macro_rules! bail {
    ($($args:tt)+) => { ... };
}
```



## Module: batching

Types for controlling batching behavior during parallel processing.



## bevy_ecs::bevy_error

*Declarative Macro*

Creates a new [`BevyError`] from a string.

Strings can be formatted like the [`format!`](std::format!) macro. Severity
can optionally be provided to change it from the default [`Severity::Panic`].
This can be done by adding the severity as the fist argument.

# Example
```
use bevy_ecs::{bevy_error, error::{BevyError, Severity}};

fn this_will_fail(value: u32) -> Result<(), BevyError> {
    if value == 0 {
        return Err(bevy_error!(Severity::Debug, "A debug message"));
    } else {
        return Err(bevy_error!("We can even do formatting {value}, {}", "hello"));
    }
}
```

```rust
macro_rules! bevy_error {
    ($fmt:literal) => { ... };
    ($fmt:literal, $($arg:tt)*) => { ... };
    ($severity:expr, $fmt:literal) => { ... };
    ($severity:expr, $fmt:literal, $($arg:tt)*) => { ... };
    ($severity:expr) => { ... };
}
```



## Module: bundle

Types for handling [`Bundle`]s.

This module contains the [`Bundle`] trait and some other helper types.



## Module: change_detection

Types that detect when their internal data mutate.



## bevy_ecs::children

*Declarative Macro*

Returns a [`SpawnRelatedBundle`] that will insert the [`Children`] component, spawn a [`SpawnableList`] of entities with given bundles that
relate to the [`Children`] entity via the [`ChildOf`] component, and reserve space in the [`Children`] for each spawned entity.

Any additional arguments will be interpreted as bundles to be spawned.

Also see [`related`](crate::related) for a version of this that works with any [`RelationshipTarget`] type.

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
# use bevy_ecs::children;
let mut world = World::new();
world.spawn((
    Name::new("Root"),
    children![
        Name::new("Child1"),
        (
            Name::new("Child2"),
            children![Name::new("Grandchild")]
        )
    ]
));
```

[`RelationshipTarget`]: crate::relationship::RelationshipTarget
[`SpawnRelatedBundle`]: crate::spawn::SpawnRelatedBundle
[`SpawnableList`]: crate::spawn::SpawnableList

```rust
macro_rules! children {
    [$($child:expr),*$(,)?] => { ... };
}
```



## Module: component

Types for declaring and storing [`Component`]s.



## bevy_ecs::define_label

*Declarative Macro*

Macro to define a new label trait.

Each label trait has an associated [`Interner<dyn YourLabelTraitHere>`][crate::intern::Interner]
The trait has an `intern(&self)` method which uses that interner to
produce [`Interned<dyn YourLabelTraitHere>`][crate::intern::Interned] values,
and a `dyn_clone(&self)` method which must be implemented for the system to work.

# Examples

Minimal working example:

```
# use bevy_ecs::define_label;
// Defines `trait MyNewLabelTrait` and `static MY_NEW_LABEL_TRAIT_INTERNER`.
// You don’t need to use the interner for anything; just give it a unique name.
define_label!(
    /// Documentation of label trait
    MyNewLabelTrait,
);

/// A new label type implementing the new label trait.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MyLabel;

impl MyNewLabelTrait for MyLabel {
    // Implementations of the trait must implement the `dyn_clone()` method in this way
    // to enable cloning the trait object because `Clone` is not `dyn` compatible.
    fn dyn_clone(&self) -> Box<dyn MyNewLabelTrait> {
        Box::new(self.clone())
    }
}

assert_eq!(MyLabel.intern(), MyLabel.intern());
```

A label trait defined by this macro can also be given additional methods:

```
# use bevy_ecs::define_label;
define_label!(
    /// Documentation of another label trait
    MyNewExtendedLabelTrait,
    extra_methods: {
        // Extra methods for the trait can be defined here
        fn additional_method(&self) -> i32;
    },
    extra_methods_impl: {
        // Implementation of the extra methods for Interned<dyn MyNewExtendedLabelTrait>,
        // which should usually forward to the contained value.
        fn additional_method(&self) -> i32 {
            (**self).additional_method()
        }
    }
);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MyLabel;

impl MyNewExtendedLabelTrait for MyLabel {
    fn dyn_clone(&self) -> Box<dyn MyNewExtendedLabelTrait> {
        Box::new(self.clone())
    }

    fn additional_method(&self) -> i32 {
        42
    }
}

let interned_label = MyLabel.intern();
assert_eq!(interned_label.additional_method(), 42);
```

In order to minimize boilerplate for each new label type, you may wish to define a macro to
generate labels. In Bevy’s own traits, this is done by derive macros (e.g.
`derive(ScheduleLabel)`), but it is often sufficient to write a simple, less general
`macro_rules!` macro:

```
# use bevy_ecs::define_label;
define_label!(Team);

macro_rules! define_team {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, Hash, PartialEq)]
        pub struct $name;

        impl Team for $name {
            fn dyn_clone(&self) -> Box<dyn Team> {
                Box::new(self.clone())
            }
        }
    }
}

define_team!(Home);
define_team!(Away);

assert_eq!(Home.intern(), Home.intern());
assert_ne!(Home.intern(), Away.intern());
```


```rust
macro_rules! define_label {
    (
        $(#[$label_attr:meta])*
        $label_trait_name:ident $(,)?
    ) => { ... };
    (
        $(#[$label_attr:meta])*
        $label_trait_name:ident,
        extra_methods: { $($trait_extra_methods:tt)* },
        extra_methods_impl: { $($interned_extra_methods_impl:tt)* }  $(,)?
    ) => { ... };
}
```



## bevy_ecs::ensure

*Declarative Macro*

Returns early with an error if a condition is false.

Equivalent to <code>if !condition { [bail!](bail!)(\...) }</code>. As with
[`bail!`], the returned error defaults to [`Severity::Panic`], and the
severity can be changed by providing it after the condition.

# Example
```
use bevy_ecs::{ensure, error::{BevyError, Severity}};

fn validate_score(score: i32) -> Result<(), BevyError> {
    ensure!(score >= 0, "score must not be negative: {}", score);
    ensure!(score <= 100, Severity::Warning, "score is too high: {}", score);
    Ok(())
}
```

```rust
macro_rules! ensure {
    ($condition:expr, $($args:tt)+) => { ... };
}
```



## Module: entity

This module contains all entity types and utilities for interacting with their ids.

# What is an Entity?

The ecs [docs](crate) give an overview of what entities are and generally how to use them.
These docs provide more detail into how they actually work.
In these docs [`Entity`] and "entity id" are synonymous and refer to the [`Entity`] type, which identifies an entity.
The term "entity" used on its own refers to the "thing"/"game object" that id references.

# In this Module

This module contains four main things:

 - Core ECS types like [`Entity`], [`Entities`], and [`EntityAllocator`].
 - Utilities for [`Entity`] ids like [`MapEntities`], [`EntityHash`], and [`UniqueEntityVec`].
 - Helpers for entity tasks like [`EntityCloner`].
 - Entity-related error types like [`EntityNotSpawnedError`].

# Entity Life Cycle

Entities have life cycles.
They are created, used for a while, and eventually destroyed.
Let's start from the top:

**Spawn:** An entity is created.
In bevy, this is called spawning.
Most commonly, this is done through [`World::spawn`](crate::world::World::spawn) or [`Commands::spawn`](crate::system::Commands::spawn).
This creates a fresh entity in the world and returns its [`Entity`] id, which can be used to interact with the entity it identifies.
These methods initialize the entity with a [`Bundle`], a group of [components](crate::component::Component) that it starts with.
It is also possible to use [`World::spawn_empty`](crate::world::World::spawn_empty) or [`Commands::spawn_empty`](crate::system::Commands::spawn_empty), which are similar but do not add any components to the entity.
In either case, the returned [`Entity`] id is used to further interact with the entity.

**Update:** Once an entity is created, you will need its [`Entity`] id to perform further actions on it.
This can be done through [`World::entity_mut`](crate::world::World::entity_mut) and [`Commands::entity`](crate::system::Commands::entity).
Even if you don't store the id, you can still find the entity you spawned by searching for it in a [`Query`].
Queries are also the primary way of interacting with an entity's components.
You can use [`EntityWorldMut::remove`](crate::world::EntityWorldMut::remove) and [`EntityCommands::remove`](crate::system::EntityCommands::remove) to remove components,
and you can use [`EntityWorldMut::insert`](crate::world::EntityWorldMut::insert) and [`EntityCommands::insert`](crate::system::EntityCommands::insert) to insert more components.
Be aware that each entity can only have 0 or 1 values for each kind of component, so inserting a bundle may overwrite existing component values.
This can also be further configured based on the insert method.

**Despawn:** Despawn an entity when it is no longer needed.
This destroys it and all its components.
The entity is no longer reachable through the [`World`], [`Commands`], or [`Query`]s.
Note that this means an [`Entity`] id may refer to an entity that has since been despawned!
Not all [`Entity`] ids refer to active entities.
If an [`Entity`] id is used when its entity has been despawned, an [`EntityNotSpawnedError`] is emitted.
Any [`System`](crate::system) could despawn any entity; even if you never share its id, it could still be despawned unexpectedly.
Your code should do its best to handle these errors gracefully.

In short:

- Entities are spawned through methods like [`World::spawn`](crate::world::World::spawn), which return an [`Entity`] id for the new entity.
- Once spawned, they can be accessed and modified through [`Query`]s and other apis.
- You can get the [`Entity`] id of an entity through [`Query`]s, so losing an [`Entity`] id is not a problem.
- Entities can have components inserted and removed via [`World::entity_mut`](crate::world::World::entity_mut) and [`Commands::entity`](crate::system::Commands::entity).
- Entities are eventually despawned, destroying the entity and causing its [`Entity`] id to no longer refer to an entity.
- Not all [`Entity`] ids point to actual entities, which makes many entity methods fallible.

# [`Entity`] Allocation

Entity spawning is actually done in two stages:
1. Allocate: We generate a new valid / unique [`Entity`].
2. Spawn: We make the entity "exist" in the [`World`]. It will show up in queries, it can have components, etc.

The reason for this split is that we need to be able to _allocate_ entity ids concurrently,
whereas spawning requires unique (non-concurrent) access to the world.

An [`Entity`] therefore goes through the following lifecycle:
1. Unallocated (and "valid"): Only the allocator has any knowledge of this [`Entity`], but it _could_ be spawned, theoretically.
2. Allocated (and "valid"): The allocator has handed out the [`Entity`], but it is not yet spawned.
3. Spawned: The entity now "exists" in the [`World`]. It will show up in queries, it can have components, etc.
4. Despawned: The entity no longer "exist" in the [`World`].
5. Freed (and "invalid"): The [`Entity`] is returned to the allocator. The [`Entity::generation`] is bumped, which makes all existing [`Entity`] references with the previous generation "invalid".

Note that by default, most spawn and despawn APIs handle the [`Entity`] allocation and freeing process for developers.

[`World`]: crate::world::World
[`Query`]: crate::system::Query
[`Bundle`]: crate::bundle::Bundle
[`Component`]: crate::component::Component
[`Commands`]: crate::system::Commands



## Module: entity_disabling

Disabled entities do not show up in queries unless the query explicitly mentions them.

Entities which are disabled in this way are not removed from the [`World`],
and their relationships remain intact.
In many cases, you may want to disable entire trees of entities at once,
using [`EntityCommands::insert_recursive`](crate::prelude::EntityCommands::insert_recursive).

While Bevy ships with a built-in [`Disabled`] component, you can also create your own
disabling components, which will operate in the same way but can have distinct semantics.

```
use bevy_ecs::prelude::*;

// Our custom disabling component!
#[derive(Component, Clone)]
struct Prefab;

#[derive(Component)]
struct A;

let mut world = World::new();
world.register_disabling_component::<Prefab>();
world.spawn((A, Prefab));
world.spawn((A,));
world.spawn((A,));

let mut normal_query = world.query::<&A>();
assert_eq!(2, normal_query.iter(&world).count());

let mut prefab_query = world.query_filtered::<&A, With<Prefab>>();
assert_eq!(1, prefab_query.iter(&world).count());

let mut maybe_prefab_query = world.query::<(&A, Has<Prefab>)>();
assert_eq!(3, maybe_prefab_query.iter(&world).count());
```

## Default query filters

In Bevy, entity disabling is implemented through the construction of a global "default query filter" resource.
Queries which do not explicitly mention the disabled component will not include entities with that component.
If an entity has multiple disabling components, it will only be included in queries that mention all of them.

For example, `Query<&Position>` will not include entities with the [`Disabled`] component,
even if they have a `Position` component,
but `Query<&Position, With<Disabled>>` or `Query<(&Position, Has<Disabled>)>` will see them.

The [`Allow`](crate::query::Allow) query filter is designed to be used with default query filters,
and ensures that the query will include entities both with and without the specified disabling component.

Entities with disabling components are still present in the [`World`] and can be accessed directly,
using methods on [`World`] or [`Commands`](crate::prelude::Commands).

As default query filters are implemented through a resource,
it's possible to temporarily ignore any default filters by using [`World::resource_scope`](crate::prelude::World).

```
use bevy_ecs::prelude::*;
use bevy_ecs::entity_disabling::{DefaultQueryFilters, Disabled};

let mut world = World::default();

#[derive(Component)]
struct CustomDisabled;

world.register_disabling_component::<CustomDisabled>();

world.spawn(Disabled);
world.spawn(CustomDisabled);

// resource_scope removes DefaultQueryFilters temporarily before re-inserting into the world.
world.resource_scope(|world: &mut World, _: Mut<DefaultQueryFilters>| {
    // within this scope, we can query like no components are disabled.
    assert_eq!(world.query::<&Disabled>().query(&world).count(), 1);
    assert_eq!(world.query::<&CustomDisabled>().query(&world).count(), 1);
    assert_eq!(world.query::<()>().query(&world).count(), world.entities().count_spawned() as usize);
})
```

### Warnings

Currently, only queries for which the cache is built after enabling a default query filter will have entities
with those components filtered. As a result, they should generally only be modified before the
app starts.

Because filters are applied to all queries they can have performance implication for
the entire [`World`], especially when they cause queries to mix sparse and table components.
See [`Query` performance] for more info.

Custom disabling components can cause significant interoperability issues within the ecosystem,
as users must be aware of each disabling component in use.
Libraries should think carefully about whether they need to use a new disabling component,
and clearly communicate their presence to their users to avoid the new for library compatibility flags.

[`With`]: crate::prelude::With
[`Has`]: crate::prelude::Has
[`World`]: crate::prelude::World
[`Query` performance]: crate::prelude::Query#performance



## Module: error

Error handling for Bevy systems, commands, and observers.

When a system is added to a [`Schedule`], and its return type is that of [`Result`], then Bevy
considers those systems to be "fallible", and the ECS scheduler will special-case the [`Err`]
variant of the returned `Result`.

All [`BevyError`]s returned by a system, observer or command are handled by an "error handler". By default, the
[`match_severity`] error handler function is used, which defers to an error's [`Severity`].

You can change the default behavior by registering a custom error handler:
Use [`FallbackErrorHandler`] to set a custom error handler function for a world,
or `App::set_error_handler` for a whole app.
In practice, this is generally feature-flagged: panicking or loudly logging errors in development,
and quietly logging or ignoring them in production to avoid crashing the app.

Bevy provides a number of pre-built error-handlers for you to use:

- [`match_severity`] defers to an error's [`Severity`], using one of the handlers listed below.
- [`panic`] – panics with the system error
- [`error`] – logs the system error at the `error` level
- [`warn`] – logs the system error at the `warn` level
- [`info`] – logs the system error at the `info` level
- [`debug`] – logs the system error at the `debug` level
- [`trace`] – logs the system error at the `trace` level
- [`ignore`] – ignores the system error

However, you can use any custom error handler logic by providing your own function (or
non-capturing closure that coerces to the function signature) as long as it matches the
signature:

```rust,ignore
fn(BevyError, ErrorContext)
```

The [`ErrorContext`] allows you to access additional details relevant to providing
context surrounding the error – such as the system's [`name`] – in your error messages.

```rust, ignore
use bevy_ecs::error::{BevyError, ErrorContext, FallbackErrorHandler};
use log::trace;

fn my_error_handler(error: BevyError, ctx: ErrorContext) {
   if ctx.name().ends_with("plz_ignore") {
      trace!("Nothing to see here, move along.");
      return;
  }
  bevy_ecs::error::error(error, ctx);
}

fn main() {
    let mut world = World::new();
    world.insert_resource(FallbackErrorHandler(my_error_handler));
    // Use your world here
}
```

If you need special handling of individual fallible systems, you can use Bevy's [`system piping
feature`] to capture the [`Result`] output of the system and handle it accordingly.

When working with commands, you can handle the result of each command separately
using the [`Command::handle_error_with`] method.

[`Schedule`]: crate::schedule::Schedule
[`panic`]: panic()
[`World`]: crate::world::World
[`System`]: crate::system::System
[`name`]: crate::system::System::name
[`system piping feature`]: crate::system::In
[`Command::handle_error_with`]: crate::system::Command::handle_error_with



## Module: event

[`Event`] functionality.



## Module: hierarchy

The canonical "parent-child" [`Relationship`] for entities, driven by
the [`ChildOf`] [`Relationship`] and the [`Children`] [`RelationshipTarget`].

See [`ChildOf`] for a full description of the relationship and how to use it.

[`Relationship`]: crate::relationship::Relationship
[`RelationshipTarget`]: crate::relationship::RelationshipTarget



## Module: intern

Provides types used to statically intern immutable values.

Interning is a pattern used to save memory by deduplicating identical values,
speed up code by shrinking the stack size of large types,
and make comparisons for any type as fast as integers.



## Module: label

Traits used by label implementations



## Module: lifecycle

This module contains various tools to allow you to react to component insertion or removal,
as well as entity spawning and despawning.

There are four main ways to react to these lifecycle events:

1. Using component hooks, which act as inherent constructors and destructors for components.
2. Using [observers], which are a user-extensible way to respond to events, including component lifecycle events.
3. Using the [`RemovedComponents`] system parameter, which offers an event-style interface.
4. Using the [`Added`] query filter, which checks each component to see if it has been added since the last time a system ran.

[observers]: crate::observer
[`Added`]: crate::query::Added

# Types of lifecycle events

There are five types of lifecycle events, split into two categories. First, we have lifecycle events that are triggered
when a component is added to an entity:

- [`Add`]: Triggered when a component is added to an entity that did not already have it.
- [`Insert`]: Triggered when a component is added to an entity, regardless of whether it already had it.

When both events occur, [`Add`] hooks are evaluated before [`Insert`].

Next, we have lifecycle events that are triggered when a component is removed from an entity:

- [`Discard`]: Triggered when a component is removed from an entity, regardless if it is then replaced with a new value.
- [`Remove`]: Triggered when a component is removed from an entity and not replaced, before the component is removed.
- [`Despawn`]: Triggered for each component on an entity when it is despawned.

[`Discard`] hooks are evaluated before [`Remove`] hooks. When an entity is despawned,
[`Despawn`] hooks are evaluated first, followed by [`Discard`] and then [`Remove`] hooks.

[`Add`] and [`Remove`] are counterparts: they are only triggered when a component is added or removed
from an entity in such a way as to cause a change in the component's presence on that entity.
Similarly, [`Insert`] and [`Discard`] are counterparts: they are triggered when a component is added or overwritten
on an entity, regardless of whether this results in a change in the component's presence on that entity.

To reliably synchronize data structures using with component lifecycle events,
you can combine [`Insert`] and [`Discard`] to fully capture any changes to the data.
This is particularly useful in combination with immutable components,
to avoid any lifecycle-bypassing mutations.

## Lifecycle events and component types

Despite the absence of generics, each lifecycle event is associated with a specific component.
When defining a component hook for a [`Component`] type, that component is used.
When observers watch lifecycle events, the `B: Bundle` generic is used.

Each of these lifecycle events also corresponds to a fixed [`ComponentId`],
which are assigned during [`World`] initialization.
For example, [`Add`] corresponds to [`ADD`].
This is used to skip [`TypeId`](core::any::TypeId) lookups in hot paths.



## Module: message

[`Message`] functionality.



## Module: name

Provides the [`Name`] [`Component`], used for identifying an [`Entity`].



## Module: never

A workaround for the `!` type in stable Rust.

This approach is taken from the [`never_say_never`] crate,
reimplemented here to avoid adding a new dependency.

This module exists due to a change in [never type fallback inference] in the Rust 2024 edition.
This caused failures in `bevy_ecs`'s traits which are implemented for functions
(like [`System`](crate::system::System)) when working with panicking closures.

Note that using this hack is not recommended in general;
by doing so you are knowingly opting out of rustc's stability guarantees.
Code that compiles due to this hack may break in future versions of Rust.

Please read [issue #18778](https://github.com/bevyengine/bevy/issues/18778) for an explanation of why
Bevy has chosen to use this workaround.

[`never_say_never`]: https://crates.io/crates/never_say_never
[never type fallback inference]: https://doc.rust-lang.org/edition-guide/rust-2024/never-type-fallback.html



## Module: observer

Observers are a push-based tool for responding to [`Event`]s. The [`Observer`] component holds a [`System`] that runs whenever a matching [`Event`]
is triggered.

See [`Event`] and [`Observer`] for in-depth documentation and usage examples.



## Module: prelude

The ECS prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: query

Contains APIs for retrieving component data from the world.



## Module: reflect

Types that enable reflection support.



## bevy_ecs::related

*Declarative Macro*

Returns a [`SpawnRelatedBundle`] that will insert the given [`RelationshipTarget`], spawn a [`SpawnableList`] of entities with given bundles that
relate to the [`RelationshipTarget`] entity via the [`RelationshipTarget::Relationship`] component, and reserve space in the [`RelationshipTarget`] for each spawned entity.

The first argument is the [`RelationshipTarget`] type. Any additional arguments will be interpreted as bundles to be spawned.

Also see [`children`](crate::children) for a [`Children`](crate::hierarchy::Children)-specific equivalent.

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
# use bevy_ecs::related;
let mut world = World::new();
world.spawn((
    Name::new("Root"),
    related!(Children[
        Name::new("Child1"),
        (
            Name::new("Child2"),
            related!(Children[
                Name::new("Grandchild"),
            ])
        )
    ])
));
```

```rust
macro_rules! related {
    ($relationship_target:ty [$($child:expr),*$(,)?]) => { ... };
}
```



## Module: relationship

This module provides functionality to link entities to each other using specialized components called "relationships". See the [`Relationship`] trait for more info.



## Module: resource

Resources are unique, singleton-like data types that can be accessed from systems and stored in the [`World`](crate::world::World).



## Module: schedule

Contains APIs for ordering systems and executing them on a [`World`](crate::world::World)



## Module: spawn

Entity spawning abstractions, largely focused on spawning related hierarchies of entities. See [`related`](crate::related) and [`SpawnRelated`]
for the best entry points into these APIs and examples of how to use them.



## Module: storage

Storage layouts for ECS data.

This module implements the low-level collections that store data in a [`World`]. These all offer minimal and often
unsafe APIs, and have been made `pub` primarily for debugging and monitoring purposes.

# Fetching Storages
Each of the below data stores can be fetched via [`Storages`], which can be fetched from a
[`World`] via [`World::storages`]. It exposes a top level container for each class of storage within
ECS:

 - [`Tables`] - columnar contiguous blocks of memory, optimized for fast iteration.
 - [`SparseSets`] - sparse `HashMap`-like mappings from entities to components, optimized for random
   lookup and regular insertion/removal of components.
 - [`NonSends`] - singleton storage for non send data in the world.

# Safety
To avoid trivially unsound use of the APIs in this module, it is explicitly impossible to get a mutable
reference to [`Storages`] from [`World`], and none of the types publicly expose a mutable interface.

[`World`]: crate::world::World
[`World::storages`]: crate::world::World::storages



## Module: system

Tools for controlling behavior in an ECS application.

Systems define how an ECS based application behaves.
Systems are added to a [`Schedule`](crate::schedule::Schedule), which is then run.
A system is usually written as a normal function, which is automatically converted into a system.

System functions can have parameters, through which one can query and mutate Bevy ECS state.
Only types that implement [`SystemParam`] can be used, automatically fetching data from
the [`World`].

System functions often look like this:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Player { alive: bool }
# #[derive(Component)]
# struct Score(u32);
# #[derive(Resource)]
# struct Round(u32);
#
fn update_score_system(
    mut query: Query<(&Player, &mut Score)>,
    mut round: ResMut<Round>,
) {
    for (player, mut score) in &mut query {
        if player.alive {
            score.0 += round.0;
        }
    }
    round.0 += 1;
}
# bevy_ecs::system::assert_is_system(update_score_system);
```

# System ordering

By default, the execution of systems is parallel and not deterministic.
Not all systems can run together: if a system mutably accesses data,
no other system that reads or writes that data can be run at the same time.
These systems are said to be **incompatible**.

The relative order in which incompatible systems are run matters.
When this is not specified, a **system order ambiguity** exists in your schedule.
You can **explicitly order** systems:

- by calling the `.before(this_system)` or `.after(that_system)` methods when adding them to your schedule
- by adding them to a [`SystemSet`], and then using `.configure_sets(ThisSet.before(ThatSet))` syntax to configure many systems at once
- through the use of `.add_systems((system_a, system_b, system_c).chain())`

[`SystemSet`]: crate::schedule::SystemSet

## Example

```
# use bevy_ecs::prelude::*;
# let mut schedule = Schedule::default();
# let mut world = World::new();
// Configure these systems to run in order using `chain()`.
schedule.add_systems((print_first, print_last).chain());
// Prints "HelloWorld!"
schedule.run(&mut world);

// Configure this system to run in between the other two systems
// using explicit dependencies.
schedule.add_systems(print_mid.after(print_first).before(print_last));
// Prints "Hello, World!"
schedule.run(&mut world);

fn print_first() {
    print!("Hello");
}
fn print_mid() {
    print!(", ");
}
fn print_last() {
    println!("World!");
}
```

# System return type

Systems added to a schedule through [`add_systems`](crate::schedule::Schedule) may either return
empty `()` or a [`Result`](crate::error::Result). Other contexts (like one shot systems) allow
systems to return arbitrary values.

# System parameter list
Following is the complete list of accepted types as system parameters:

- [`Query`]
- [`Res`] and `Option<Res>`
- [`ResMut`] and `Option<ResMut>`
- [`Commands`]
- [`Local`]
- [`MessageReader`](crate::message::MessageReader)
- [`MessageWriter`](crate::message::MessageWriter)
- [`NonSend`] and `Option<NonSend>`
- [`NonSendMut`] and `Option<NonSendMut>`
- [`RemovedComponents`](crate::lifecycle::RemovedComponents)
- [`SystemName`]
- [`SystemChangeTick`]
- [`Archetypes`](crate::archetype::Archetypes) (Provides Archetype metadata)
- [`Bundles`](crate::bundle::Bundles) (Provides Bundles metadata)
- [`Components`](crate::component::Components) (Provides Components metadata)
- [`Entities`](crate::entity::Entities) (Provides Entities metadata)
- All tuples between 1 to 16 elements where each element implements [`SystemParam`]
- [`ParamSet`]
- [`()` (unit primitive type)](https://doc.rust-lang.org/stable/std/primitive.unit.html)

In addition, the following parameters can be used when constructing a dynamic system with [`SystemParamBuilder`],
but will only provide an empty value when used with an ordinary system:

- [`FilteredResources`](crate::world::FilteredResources)
- [`FilteredResourcesMut`](crate::world::FilteredResourcesMut)
- [`DynSystemParam`]
- [`Vec<P>`] and [`SmallVec<[P, N]>`](smallvec::SmallVec) where `P: SystemParam`
- [`ParamSet<Vec<P>>`] where `P: SystemParam`

[`Vec<P>`]: alloc::vec::Vec



## Module: template

Functionality that relates to the [`Template`] trait.



## Module: traversal

A trait for components that let you traverse the ECS.



## Module: world

Defines the [`World`] and APIs for accessing it directly.




**bevy_ecs > observer > distributed_storage**

# Module: observer::distributed_storage

## Contents

**Structs**

- [`ObservedBy`](#observedby) - Tracks a list of entity observers for the [`Entity`] [`ObservedBy`] is added to.
- [`Observer`](#observer) - An [`Observer`] system. Add this [`Component`] to an [`Entity`] to turn it into an "observer".
- [`ObserverDescriptor`](#observerdescriptor) - Store information about what an [`Observer`] observes.

**Traits**

- [`IntoEntityObserver`](#intoentityobserver) - Trait for types that can be converted into an entity-targeting [`Observer`].
- [`IntoObserver`](#intoobserver) - Trait for types that can be converted into an [`Observer`].
- [`ObserverSystemExt`](#observersystemext) - Extension trait for adding run conditions to observer systems.

---

## bevy_ecs::observer::distributed_storage::IntoEntityObserver

*Trait*

Trait for types that can be converted into an entity-targeting [`Observer`].

This trait enforces that the event type implements [`EntityEvent`].

**Methods:**

- `into_observer_for_entity`: Converts this type into an [`Observer`] that watches the given entity.



## bevy_ecs::observer::distributed_storage::IntoObserver

*Trait*

Trait for types that can be converted into an [`Observer`].

**Methods:**

- `into_observer`: Converts this type into an [`Observer`].



## bevy_ecs::observer::distributed_storage::ObservedBy

*Struct*

Tracks a list of entity observers for the [`Entity`] [`ObservedBy`] is added to.

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: &Self) -> &[Entity]` - Provides a read-only reference to the list of entities observing this entity.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn on_remove() -> Option<ComponentHook>`
  - `fn clone_behavior() -> ComponentCloneBehavior`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`



## bevy_ecs::observer::distributed_storage::Observer

*Struct*

An [`Observer`] system. Add this [`Component`] to an [`Entity`] to turn it into an "observer".

Observers watch for a "trigger" of a specific [`Event`]. An event can be triggered on the [`World`]
by calling [`World::trigger`]. It can also be queued up as a [`Command`] using [`Commands::trigger`].

When a [`World`] triggers an [`Event`], it will immediately run every [`Observer`] that watches for that [`Event`].

# Usage

The simplest usage of the observer pattern looks like this:

```
# use bevy_ecs::prelude::*;
# let mut world = World::default();
#[derive(Event)]
struct Speak {
    message: String,
}

world.add_observer(|event: On<Speak>| {
    println!("{}", event.message);
});

world.trigger(Speak {
    message: "Hello!".into(),
});
```

Notice that we used [`World::add_observer`]. This is just a shorthand for spawning an [`Entity`] with an [`Observer`] manually:

```
# use bevy_ecs::prelude::*;
# let mut world = World::default();
# #[derive(Event)]
# struct Speak;
// These are functionally the same:
world.add_observer(|event: On<Speak>| {});
world.spawn(Observer::new(|event: On<Speak>| {}));
```

Observers are a specialized [`System`] called an [`ObserverSystem`]. The first parameter must be [`On`], which provides access
to the [`Event`], the [`Trigger`], and some additional execution context.

Because they are systems, they can access arbitrary [`World`] data by adding [`SystemParam`]s:

```
# use bevy_ecs::prelude::*;
# let mut world = World::default();
# #[derive(Event)]
# struct PrintNames;
# #[derive(Component, Debug)]
# struct Name;
world.add_observer(|event: On<PrintNames>, names: Query<&Name>| {
    for name in &names {
        println!("{name:?}");
    }
});
```

You can also add [`Commands`], which means you can spawn new entities, insert new components, etc:

```
# use bevy_ecs::prelude::*;
# let mut world = World::default();
# #[derive(Event)]
# struct SpawnThing;
# #[derive(Component, Debug)]
# struct Thing;
world.add_observer(|event: On<SpawnThing>, mut commands: Commands| {
    commands.spawn(Thing);
});
```

Observers can also trigger new events:

```
# use bevy_ecs::prelude::*;
# let mut world = World::default();
# #[derive(Event)]
# struct A;
# #[derive(Event)]
# struct B;
world.add_observer(|event: On<A>, mut commands: Commands| {
    commands.trigger(B);
});
```

When the commands are flushed (including these "nested triggers") they will be
recursively evaluated until there are no commands left, meaning nested triggers all
evaluate at the same time!

## Event [`Trigger`] behavior

Each [`Event`] defines a [`Trigger`] behavior, which determines _which_ observers will run for the given [`Event`] and _how_ they will be run.

[`Event`] by default (when derived) uses [`GlobalTrigger`](crate::event::GlobalTrigger). When it is triggered any [`Observer`] watching for it will be run.

## Event sub-types

There are some built-in specialized [`Event`] types with custom [`Trigger`] logic:

- [`EntityEvent`] / [`EntityTrigger`](crate::event::EntityTrigger): An [`Event`] that targets a _specific_ entity. This also has opt-in support for
  "event bubbling" behavior. See [`EntityEvent`] for details.
- [`EntityComponentsTrigger`](crate::event::EntityComponentsTrigger): An [`Event`] that targets an entity _and_ one or more components on that entity.
  This is used for [component lifecycle events](crate::lifecycle).

You can also define your own!

## Observer execution timing

Observers triggered via [`World::trigger`] are evaluated immediately, as are all commands they queue up.

Observers triggered via [`Commands::trigger`] are evaluated at the next sync point in the ECS schedule, just like any other [`Command`].

To control the relative ordering of observer trigger commands sent from different systems,
order the systems in the schedule relative to each other.

Currently, Bevy does not provide [a way to specify the relative ordering of observers](https://github.com/bevyengine/bevy/issues/14890)
watching for the same event. Their ordering is considered to be arbitrary. It is recommended to make no
assumptions about their execution order.

Commands sent by observers are [currently not immediately applied](https://github.com/bevyengine/bevy/issues/19569).
Instead, all queued observers will run, and then all of the commands from those observers will be applied.

## [`ObservedBy`]

When entities are observed, they will receive an [`ObservedBy`] component,
which will be updated to track the observers that are currently observing them.

## Manual [`Observer`] target configuration

You can manually control the targets that an observer is watching by calling builder methods like [`Observer::with_entity`]
_before_ inserting the [`Observer`] component.

In general, it is better to use the [`EntityWorldMut::observe`] or [`EntityCommands::observe`] methods,
which spawns a new observer, and configures it to watch the entity it is called on.

## Cleaning up observers

If an [`EntityEvent`] [`Observer`] targets specific entities, and all of those entities are despawned, the [`Observer`] entity will also be despawned.
This protects against observer "garbage" building up over time.

## Component lifecycle events: Observers vs Hooks

It is important to note that observers, just like [hooks](crate::lifecycle::ComponentHooks),
can watch for and respond to [lifecycle](crate::lifecycle) events.
Unlike hooks, observers are not treated as an "innate" part of component behavior:
they can be added or removed at runtime, and multiple observers
can be registered for the same lifecycle event for the same component.

The ordering of hooks versus observers differs based on the lifecycle event in question:

- when adding components, hooks are evaluated first, then observers
- when removing components, observers are evaluated first, then hooks

This allows hooks to act as constructors and destructors for components,
as they always have the first and final say in the component's lifecycle.

## Observer re-targeting

Currently, [observers cannot be retargeted after spawning](https://github.com/bevyengine/bevy/issues/19587):
despawn and respawn an observer as a workaround.

## Internal observer cache

For more efficient observer triggering, Observers make use of the internal [`CachedObservers`](crate::observer::CachedObservers) storage.
In general, this is an implementation detail developers don't need to worry about, but it can be used when implementing custom [`Trigger`](crate::event::Trigger)
types, or to add "dynamic" observers for cases like scripting / modding.

[`SystemParam`]: crate::system::SystemParam
[`Trigger`]: crate::event::Trigger

**Methods:**

- `fn new<E, M, I>(system: I) -> Self` - Creates a new [`Observer`], which defaults to a "global" observer. This means it will run _whenever_ an event of type `E` is triggered.
- `fn with_dynamic_runner(runner: ObserverRunner) -> Self` - Creates a new [`Observer`] with custom runner, this is mostly used for dynamic event observers
- `fn with_entity(self: Self, entity: Entity) -> Self` - Observes the given `entity` (in addition to any entity already being observed).
- `fn with_entities<I>(self: Self, entities: I) -> Self` - Observes the given `entities` (in addition to any entity already being observed).
- `fn watch_entity(self: & mut Self, entity: Entity)` - Observes the given `entity` (in addition to any entity already being observed).
- `fn watch_entities<I>(self: & mut Self, entities: I)` - Observes the given `entity` (in addition to any entity already being observed).
- `fn with_component(self: Self, component: ComponentId) -> Self` - Observes the given `component`. This will cause the [`Observer`] to run whenever the [`Event`] has
- `fn with_components<I>(self: Self, components: I) -> Self` - Observes the given `components`. This will cause the [`Observer`] to run whenever the [`Event`] has
- `fn with_event_key(self: Self, event_key: EventKey) -> Self` - Observes the given `event_key`. This will cause the [`Observer`] to run whenever an event with the given [`EventKey`]
- `fn with_error_handler(self: Self, error_handler: fn(...)) -> Self` - Sets the error handler to use for this observer.
- `fn run_if<M, impl SystemCondition<M>>(self: Self, condition: impl Trait) -> Self` - Adds a run condition to this observer.
- `fn descriptor(self: &Self) -> &ObserverDescriptor` - Returns the [`ObserverDescriptor`] for this [`Observer`].
- `fn system_name(self: &Self) -> DebugName` - Returns the name of the [`Observer`]'s system .

**Trait Implementations:**

- **Component**
  - `fn on_add() -> Option<ComponentHook>`
  - `fn on_remove() -> Option<ComponentHook>`
- **IntoObserver**
  - `fn into_observer(self: Self) -> Observer`



## bevy_ecs::observer::distributed_storage::ObserverDescriptor

*Struct*

Store information about what an [`Observer`] observes.

This information is stored inside of the [`Observer`] component,

**Methods:**

- `fn with_event_keys(self: Self, event_keys: Vec<EventKey>) -> Self` - Add the given `event_keys` to the descriptor.
- `fn with_components(self: Self, components: Vec<ComponentId>) -> Self` - Add the given `components` to the descriptor.
- `fn with_entities(self: Self, entities: Vec<Entity>) -> Self` - Add the given `entities` to the descriptor.
- `fn event_keys(self: &Self) -> &[EventKey]` - Returns the `event_keys` that the observer is watching.
- `fn components(self: &Self) -> &[ComponentId]` - Returns the `components` that the observer is watching.
- `fn entities(self: &Self) -> &[Entity]` - Returns the `entities` that the observer is watching.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::observer::distributed_storage::ObserverSystemExt

*Trait*

Extension trait for adding run conditions to observer systems.

**Methods:**

- `run_if`: Adds a run condition to this observer system.




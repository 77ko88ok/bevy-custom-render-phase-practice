**bevy_ecs > event > trigger**

# Module: event::trigger

## Contents

**Structs**

- [`EntityComponentsTrigger`](#entitycomponentstrigger) - An [`EntityEvent`] [`Trigger`] that, in addition to behaving like a normal [`EntityTrigger`], _also_ runs observers
- [`EntityTrigger`](#entitytrigger) - An [`EntityEvent`] [`Trigger`] that does two things:
- [`GlobalTrigger`](#globaltrigger) - A [`Trigger`] that runs _every_ "global" [`Observer`](crate::observer::Observer) (ex: registered via [`World::add_observer`](crate::world::World::add_observer))
- [`PropagateEntityTrigger`](#propagateentitytrigger) - An [`EntityEvent`] [`Trigger`] that behaves like [`EntityTrigger`], but "propagates" the event

**Functions**

- [`trigger_entity_internal`](#trigger_entity_internal) - Trigger observers watching for the given entity event.

**Traits**

- [`Trigger`](#trigger) - [`Trigger`] determines _how_ an [`Event`] is triggered when [`World::trigger`](crate::world::World::trigger) is called.

**Type Aliases**

- [`EventPatternTrigger`](#eventpatterntrigger) - Shorthand for accessing an [`EventPattern`]s [`Trigger`] via its [`Event`].

---

## bevy_ecs::event::trigger::EntityComponentsTrigger

*Struct*

An [`EntityEvent`] [`Trigger`] that, in addition to behaving like a normal [`EntityTrigger`], _also_ runs observers
that watch for components that match the slice of [`ComponentId`]s referenced in [`EntityComponentsTrigger`]. This includes
both _global_ observers of those components and "entity scoped" observers that watch the [`EntityEvent::event_target`].

This is used by Bevy's built-in [lifecycle events](crate::lifecycle).

**Generic Parameters:**
- 'a

**Fields:**
- `components: &'a [crate::component::ComponentId]` - All of the components whose observers were triggered together for the target entity. For example,
- `old_archetype: Option<&'a crate::archetype::Archetype>` - The [`Archetype`] of the target entity before this change, or `None` if the entity was just spawned.
- `new_archetype: Option<&'a crate::archetype::Archetype>` - The [`Archetype`] of the target entity after this change, or `None` if the entity will be despawned.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Trigger**
  - `fn trigger(self: & mut Self, world: DeferredWorld, observers: &CachedObservers, trigger_context: &TriggerContext, event: & mut E)`



## bevy_ecs::event::trigger::EntityTrigger

*Struct*

An [`EntityEvent`] [`Trigger`] that does two things:
- Runs all "global" [`Observer`] (ex: registered via [`World::add_observer`](crate::world::World::add_observer))
  that matches the given [`Event`]. This is the same behavior as [`GlobalTrigger`].
- Runs every "entity scoped" [`Observer`] that watches the given [`EntityEvent::event_target`] entity.

The [`EntityEvent`] derive defaults to using this [`Trigger`], and it is usable for any [`EntityEvent`] type.

[`Observer`]: crate::observer::Observer

**Unit Struct**

**Trait Implementations:**

- **Trigger**
  - `fn trigger(self: & mut Self, world: DeferredWorld, observers: &CachedObservers, trigger_context: &TriggerContext, event: & mut E)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::event::trigger::EventPatternTrigger

*Type Alias*: `<<E as EventPattern>::Event as Event>::Trigger`

Shorthand for accessing an [`EventPattern`]s [`Trigger`] via its [`Event`].



## bevy_ecs::event::trigger::GlobalTrigger

*Struct*

A [`Trigger`] that runs _every_ "global" [`Observer`](crate::observer::Observer) (ex: registered via [`World::add_observer`](crate::world::World::add_observer))
that matches the given [`Event`].

The [`Event`] derive defaults to using this [`Trigger`], and it is usable for any [`Event`] type.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Trigger**
  - `fn trigger(self: & mut Self, world: DeferredWorld, observers: &CachedObservers, trigger_context: &TriggerContext, event: & mut E)`



## bevy_ecs::event::trigger::PropagateEntityTrigger

*Struct*

An [`EntityEvent`] [`Trigger`] that behaves like [`EntityTrigger`], but "propagates" the event
using an [`Entity`] [`Traversal`]. At each step in the propagation, the [`EntityTrigger`] logic will
be run, until [`PropagateEntityTrigger::propagate`] is false, or there are no entities left to traverse.

This is used by the [`EntityEvent`] derive when `#[entity_event(propagate)]` is enabled. It is usable by every
[`EntityEvent`] type.

If `AUTO_PROPAGATE` is `true`, [`PropagateEntityTrigger::propagate`] will default to `true`.

**Generic Parameters:**
- const AUTO_PROPAGATE
- E
- T

**Fields:**
- `original_event_target: crate::entity::Entity` - The original [`Entity`] the [`Event`] was _first_ triggered for.
- `propagate: bool` - Whether or not to continue propagating using the `T` [`Traversal`]. If this is false,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Trigger**
  - `fn trigger(self: & mut Self, world: DeferredWorld, observers: &CachedObservers, trigger_context: &TriggerContext, event: & mut E)`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::event::trigger::Trigger

*Trait*

[`Trigger`] determines _how_ an [`Event`] is triggered when [`World::trigger`](crate::world::World::trigger) is called.
This decides which [`Observer`](crate::observer::Observer)s will run, what data gets passed to them, and the order they will
be executed in.

Implementing [`Trigger`] is "advanced-level" territory, and is generally unnecessary unless you are developing highly specialized
[`Event`] trigger logic.

Bevy comes with a number of built-in [`Trigger`] implementations (see their documentation for more info):
- [`GlobalTrigger`]: The [`Event`] derive defaults to using this
- [`EntityTrigger`]: The [`EntityEvent`] derive defaults to using this
- [`PropagateEntityTrigger`]: The [`EntityEvent`] derive uses this when propagation is enabled.
- [`EntityComponentsTrigger`]: Used by Bevy's [component lifecycle events](crate::lifecycle).

# Safety

Implementing this properly is _advanced_ soundness territory! Implementers must abide by the following:

- The `E`' [`Event::Trigger`] must be constrained to the implemented [`Trigger`] type, as part of the implementation.
  This prevents other [`Trigger`] implementations from directly deferring to your implementation, which is a very easy
  soundness misstep, as most [`Trigger`] implementations will invoke observers that are developed _for their specific [`Trigger`] type_.
  Without this constraint, something like [`GlobalTrigger`] could be called for _any_ [`Event`] type, even one that expects a different
  [`Trigger`] type. This would result in an unsound cast of [`GlobalTrigger`] reference.
  This is not expressed as an explicit type constraint,, as the `for<'a> Event::Trigger<'a>` lifetime can mismatch explicit lifetimes in
  some impls.

**Methods:**

- `trigger`: Trigger the given `event`, running every [`Observer`](crate::observer::Observer) that matches the `event`, as defined by this



## bevy_ecs::event::trigger::trigger_entity_internal

*Function*

Trigger observers watching for the given entity event.
The `target_entity` should match the [`EntityEvent::event_target`] on `event` for logical correctness.

# Safety
- `observers` must come from the `world` [`DeferredWorld`], and correspond to observers that match the `event` type
- `event` must point to an [`Event`]
- `trigger` must correspond to the [`Event::Trigger`] type expected by the `event`
- `trigger_context`'s [`TriggerContext::event_key`] must correspond to the `event` type.
- Read, understand, and abide by the [`Trigger`] safety documentation

```rust
fn trigger_entity_internal(world: crate::world::DeferredWorld, observers: &crate::CachedObservers, event: bevy_ptr::PtrMut, trigger: bevy_ptr::PtrMut, target_entity: crate::entity::Entity, trigger_context: &crate::TriggerContext)
```




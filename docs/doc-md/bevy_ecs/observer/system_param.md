**bevy_ecs > observer > system_param**

# Module: observer::system_param

## Contents

**Structs**

- [`On`](#on) - A [system parameter] used by an observer to process events. See [`Observer`] and [`Event`] for examples.
- [`TriggerContext`](#triggercontext) - Metadata about a specific [`Event`] that triggered an observer.

---

## bevy_ecs::observer::system_param::On

*Struct*

A [system parameter] used by an observer to process events. See [`Observer`] and [`Event`] for examples.

`On` contains the triggered [`Event`] data for a given run of an `Observer`. It also provides access to the
[`Trigger`](crate::event::Trigger), which for things like [`EntityEvent`] with a [`PropagateEntityTrigger`],
includes control over event propagation.

[system parameter]: crate::system::SystemParam

**Generic Parameters:**
- 'w
- 't
- E

**Methods:**

- `fn original_event_target(self: &Self) -> Entity` - Returns the original [`Entity`] that this [`EntityEvent`] targeted via [`EntityEvent::event_target`] when it was _first_ triggered,
- `fn propagate(self: & mut Self, should_propagate: bool)` - Enables or disables event propagation, allowing the same event to trigger observers on a chain of different entities.
- `fn get_propagate(self: &Self) -> bool` - Returns the value of the flag that controls event propagation. See [`propagate`] for more information.
- `fn new(event: &'w  mut <E as >::Event, observer: Entity, trigger: &'w  mut EventPatternTrigger<'t, E>, trigger_context: &'w TriggerContext) -> Self` - Creates a new instance of [`On`] for the given triggered event.
- `fn event_key(self: &Self) -> EventKey` - Returns the event type of this [`On`] instance.
- `fn event(self: &Self) -> &<E as >::Event` - Returns a reference to the triggered event.
- `fn event_mut(self: & mut Self) -> & mut <E as >::Event` - Returns a mutable reference to the triggered event.
- `fn event_ptr(self: &Self) -> Ptr` - Returns a pointer to the triggered event.
- `fn trigger(self: &Self) -> &EventPatternTrigger<'t, E>` - Returns the [`Trigger`](crate::event::Trigger) context for this event.
- `fn trigger_mut(self: & mut Self) -> & mut EventPatternTrigger<'t, E>` - Returns the mutable [`Trigger`](crate::event::Trigger) context for this event.
- `fn observer(self: &Self) -> Entity` - Returns the [`Entity`] of the [`Observer`] of the triggered event.
- `fn caller(self: &Self) -> MaybeLocation` - Returns the source code location that triggered this observer, if the `track_location` cargo feature is enabled.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **SystemInput**
  - `fn wrap(this: <Self as >::Inner) -> <Self as >::Param`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_ecs::observer::system_param::TriggerContext

*Struct*

Metadata about a specific [`Event`] that triggered an observer.

This information is exposed via methods on [`On`].

**Fields:**
- `event_key: crate::EventKey` - The [`EventKey`] the trigger targeted.
- `caller: crate::change_detection::MaybeLocation` - The location of the source code that triggered the observer.




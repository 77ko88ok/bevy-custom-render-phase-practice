**bevy_ecs > observer > centralized_storage**

# Module: observer::centralized_storage

## Contents

**Structs**

- [`CachedComponentObservers`](#cachedcomponentobservers) - Collection of [`ObserverRunner`] for [`Observer`](crate::observer::Observer) registered to a particular event targeted at a specific component.
- [`CachedObservers`](#cachedobservers) - Collection of [`ObserverRunner`] for [`Observer`](crate::observer::Observer) registered to a particular event.
- [`Observers`](#observers) - An internal lookup table tracking all of the observers in the world.

**Type Aliases**

- [`ObserverMap`](#observermap) - Map between an observer entity and its [`ObserverRunner`]

---

## bevy_ecs::observer::centralized_storage::CachedComponentObservers

*Struct*

Collection of [`ObserverRunner`] for [`Observer`](crate::observer::Observer) registered to a particular event targeted at a specific component.

This is stored inside of [`CachedObservers`].

**Methods:**

- `fn global_observers(self: &Self) -> &ObserverMap` - Returns observers watching for events targeting this component, but not a specific entity
- `fn entity_component_observers(self: &Self) -> &EntityHashMap<ObserverMap>` - Returns observers watching for events targeting this component on a specific entity

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::observer::centralized_storage::CachedObservers

*Struct*

Collection of [`ObserverRunner`] for [`Observer`](crate::observer::Observer) registered to a particular event.

This is stored inside of [`Observers`], specialized for each kind of observer.

**Methods:**

- `fn global_observers(self: &Self) -> &ObserverMap` - Observers watching for any time this event is triggered, regardless of target.
- `fn component_observers(self: &Self) -> &HashMap<ComponentId, CachedComponentObservers>` - Returns observers watching for triggers of events for a specific component.
- `fn entity_observers(self: &Self) -> &EntityHashMap<ObserverMap>` - Returns observers watching for triggers of events for a specific entity.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::observer::centralized_storage::ObserverMap

*Type Alias*: `crate::entity::EntityHashMap<crate::observer::ObserverRunner>`

Map between an observer entity and its [`ObserverRunner`]



## bevy_ecs::observer::centralized_storage::Observers

*Struct*

An internal lookup table tracking all of the observers in the world.

Stores a cache mapping event ids to their registered observers.
Some observer kinds (like [lifecycle](crate::lifecycle) observers) have a dedicated field,
saving lookups for the most common triggers.

This can be accessed via [`World::observers`](crate::world::World::observers).

**Methods:**

- `fn try_get_observers(self: &Self, event_key: EventKey) -> Option<&CachedObservers>` - Attempts to get the observers for the given `event_key`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




**bevy_ecs > reflect > event > ReflectEvent**

# Module: reflect::event::ReflectEvent

## Contents

**Functions**

- [`create_observer`](#create_observer) - Creates an [`Observer`] for this [`Event`] that calls the given callback.
- [`new`](#new) - Create a custom implementation of [`ReflectEvent`].
- [`register_event_key`](#register_event_key) - Generates the [`EventKey`] for this [`Event`].
- [`trigger`](#trigger) - Triggers a reflected [`Event`] like [`trigger()`](World::trigger).

---

## bevy_ecs::reflect::event::ReflectEvent::create_observer

*Function*

Creates an [`Observer`] for this [`Event`] that calls the given callback.

```rust
fn create_observer(self: &Self, callback: Box<dyn Fn>) -> Observer
```



## bevy_ecs::reflect::event::ReflectEvent::new

*Function*

Create a custom implementation of [`ReflectEvent`].

This is an advanced feature,
useful for scripting implementations,
that should not be used by most users
unless you know what you are doing.

Usually you should derive [`Reflect`] and add the `#[reflect(Event)]`
attribute to generate a [`ReflectEvent`] implementation automatically.

See [`ReflectEventFns`] for more information.

```rust
fn new(fns: ReflectEventFns) -> Self
```



## bevy_ecs::reflect::event::ReflectEvent::register_event_key

*Function*

Generates the [`EventKey`] for this [`Event`].

This is used by various dynamically typed observer APIs,
such as [`Observer::with_event_key`].

```rust
fn register_event_key(self: &Self, world: & mut World) -> EventKey
```



## bevy_ecs::reflect::event::ReflectEvent::trigger

*Function*

Triggers a reflected [`Event`] like [`trigger()`](World::trigger).

```rust
fn trigger(self: &Self, world: & mut World, event: &dyn PartialReflect, registry: &TypeRegistry)
```




**bevy_ecs > reflect > event**

# Module: reflect::event

## Contents

**Structs**

- [`ReflectEvent`](#reflectevent) - A struct used to operate on reflected [`Event`] trait of a type.
- [`ReflectEventFns`](#reflecteventfns) - The raw function pointers needed to make up a [`ReflectEvent`].

---

## bevy_ecs::reflect::event::ReflectEvent

*Struct*

A struct used to operate on reflected [`Event`] trait of a type.

A [`ReflectEvent`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn trigger(self: &Self, world: & mut World, event: &dyn PartialReflect, registry: &TypeRegistry)` - Triggers a reflected [`Event`] like [`trigger()`](World::trigger).
- `fn create_observer(self: &Self, callback: Box<dyn Fn>) -> Observer` - Creates an [`Observer`] for this [`Event`] that calls the given callback.
- `fn register_event_key(self: &Self, world: & mut World) -> EventKey` - Generates the [`EventKey`] for this [`Event`].
- `fn new(fns: ReflectEventFns) -> Self` - Create a custom implementation of [`ReflectEvent`].
- `fn fn_pointers(self: &Self) -> &ReflectEventFns` - The underlying function pointers implementing methods on [`ReflectEvent`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_ecs::reflect::event::ReflectEventFns

*Struct*

The raw function pointers needed to make up a [`ReflectEvent`].

This is used when creating custom implementations of [`ReflectEvent`] with
[`ReflectEvent::new()`].

> **Note:**
> Creating custom implementations of [`ReflectEvent`] is an advanced feature
> that most users will not need. Usually a [`ReflectEvent`] is created for a
> type by deriving [`Reflect`] and adding the `#[reflect(Event)]` attribute.
> After adding the event to the [`TypeRegistry`], its [`ReflectEvent`] can
> then be retrieved when needed.

Creating a custom [`ReflectEvent`] may be useful if you need to create new
event types at runtime, for example, for scripting implementations.

By creating a custom [`ReflectEvent`] and inserting it into a type's
[`TypeRegistration`][bevy_reflect::TypeRegistration], you can modify the way
that reflected event of that type will be triggered in the Bevy world.

**Fields:**
- `trigger: fn(...)` - Function pointer implementing [`ReflectEvent::trigger`].
- `create_observer: fn(...)` - Function pointer implementing [`ReflectEvent::create_observer`].
- `register_event_key: fn(...)` - Function pointer implementing [`ReflectEvent::register_event_key`].

**Methods:**

- `fn new<'a, T>() -> Self` - Get the default set of [`ReflectEventFns`] for a specific event type

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`




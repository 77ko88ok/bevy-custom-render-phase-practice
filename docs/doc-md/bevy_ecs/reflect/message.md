**bevy_ecs > reflect > message**

# Module: reflect::message

## Contents

**Structs**

- [`ReflectMessage`](#reflectmessage) - A struct used to operate on reflected [`Message`] trait of a type.
- [`ReflectMessageFns`](#reflectmessagefns) - The raw function pointers needed to make up a [`ReflectMessage`].

---

## bevy_ecs::reflect::message::ReflectMessage

*Struct*

A struct used to operate on reflected [`Message`] trait of a type.

A [`ReflectMessage`] for type `T` can be obtained via
[`bevy_reflect::TypeRegistration::data`].

**Tuple Struct**: `()`

**Methods:**

- `fn write_message(self: &Self, world: & mut World, message: &dyn PartialReflect, registry: &TypeRegistry)` - Triggers a reflected [`Message`] like [`write_message()`](World::write_message).
- `fn new(fns: ReflectMessageFns) -> Self` - Create a custom implementation of [`ReflectMessage`].
- `fn fn_pointers(self: &Self) -> &ReflectMessageFns` - The underlying function pointers implementing methods on [`ReflectMessage`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_ecs::reflect::message::ReflectMessageFns

*Struct*

The raw function pointers needed to make up a [`ReflectMessage`].

This is used when creating custom implementations of [`ReflectMessage`] with
[`ReflectMessage::new()`].

> **Note:**
> Creating custom implementations of [`ReflectMessage`] is an advanced feature
> that most users will not need. Usually a [`ReflectMessage`] is created for a
> type by deriving [`Reflect`] and adding the `#[reflect(Message)]` attribute.
> After adding the event to the [`TypeRegistry`], its [`ReflectMessage`] can
> then be retrieved when needed.

Creating a custom [`ReflectMessage`] may be useful if you need to create new
message types at runtime, for example, for scripting implementations.

By creating a custom [`ReflectMessage`] and inserting it into a type's
[`TypeRegistration`][bevy_reflect::TypeRegistration], you can modify the way
that reflected messages of that type will be written to the Bevy world.

**Fields:**
- `write_message: fn(...)` - Function pointer implementing [`ReflectMessage::write_message`].

**Methods:**

- `fn new<M>() -> Self` - Get the default set of [`ReflectMessageFns`] for a specific event type

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`




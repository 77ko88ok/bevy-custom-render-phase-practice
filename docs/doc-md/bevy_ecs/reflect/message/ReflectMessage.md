**bevy_ecs > reflect > message > ReflectMessage**

# Module: reflect::message::ReflectMessage

## Contents

**Functions**

- [`new`](#new) - Create a custom implementation of [`ReflectMessage`].
- [`write_message`](#write_message) - Triggers a reflected [`Message`] like [`write_message()`](World::write_message).

---

## bevy_ecs::reflect::message::ReflectMessage::new

*Function*

Create a custom implementation of [`ReflectMessage`].

This is an advanced feature,
useful for scripting implementations,
that should not be used by most users
unless you know what you are doing.

Usually you should derive [`Reflect`] and add the `#[reflect(Message)]`
attribute to generate a [`ReflectMessage`] implementation automatically.

See [`ReflectMessageFns`] for more information.

```rust
fn new(fns: ReflectMessageFns) -> Self
```



## bevy_ecs::reflect::message::ReflectMessage::write_message

*Function*

Triggers a reflected [`Message`] like [`write_message()`](World::write_message).

```rust
fn write_message(self: &Self, world: & mut World, message: &dyn PartialReflect, registry: &TypeRegistry)
```




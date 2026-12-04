**bevy_ecs > message > message_writer**

# Module: message::message_writer

## Contents

**Structs**

- [`MessageWriter`](#messagewriter) - Writes [`Message`]s of type `T`.

---

## bevy_ecs::message::message_writer::MessageWriter

*Struct*

Writes [`Message`]s of type `T`.

This system parameter takes exclusive access to the [`Messages<T>`] resource,
so a system cannot also have a [`MessageReader`](super::MessageReader) parameter of the same type.
If you need to both read and write messages of the same type,
use [`MessageMutator`](super::MessageMutator).

# Usage

`MessageWriter`s are usually declared as a [`SystemParam`].
```
# use bevy_ecs::prelude::*;

#[derive(Message)]
pub struct MyMessage(String); // Custom message type.
fn my_system(mut writer: MessageWriter<MyMessage>) {
    writer.write(MyMessage("My custom payload!".to_string()));
}

# bevy_ecs::system::assert_is_system(my_system);
```

# Concurrency

`MessageWriter` param has [`ResMut<Messages<T>>`](Messages) inside. So two systems declaring `MessageWriter<T>` params
for the same message type won't be executed concurrently.

# Untyped messages

`MessageWriter` can only write messages of one specific type, which must be known at compile-time.
This is not a problem most of the time, but you may find a situation where you cannot know
ahead of time every kind of message you'll need to write. In this case, you can use the "type-erased message" pattern.

```
# use bevy_ecs::{prelude::*, message::Messages};
# #[derive(Message)]
# pub struct MyMessage;
fn write_untyped(mut commands: Commands) {
    // Write a message of a specific type without having to declare that
    // type as a SystemParam.
    //
    // Effectively, we're just moving the type parameter from the /type/ to the /method/,
    // which allows one to do all kinds of clever things with type erasure, such as sending
    // custom messages to unknown 3rd party plugins (modding API).
    //
    // NOTE: the message won't actually be sent until commands get applied during
    // apply_deferred.
    commands.queue(|w: &mut World| {
        w.write_message(MyMessage);
    });
}
```
Note that this is considered *non-idiomatic*, and should only be used when `MessageWriter` will not work.

[`Observer`]: crate::observer::Observer

**Generic Parameters:**
- 'w
- M

**Methods:**

- `fn write(self: & mut Self, message: M) -> MessageId<M>` - Writes an `message`, which can later be read by [`MessageReader`](super::MessageReader)s.
- `fn write_batch<impl IntoIterator<Item = M>>(self: & mut Self, messages: impl Trait) -> WriteBatchIds<M>` - Writes a list of `messages` all at once, which can later be read by [`MessageReader`](super::MessageReader)s.
- `fn write_default(self: & mut Self) -> MessageId<M>` - Writes the default value of the message. Useful when the message is an empty struct.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`




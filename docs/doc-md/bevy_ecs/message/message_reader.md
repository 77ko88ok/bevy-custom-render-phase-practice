**bevy_ecs > message > message_reader**

# Module: message::message_reader

## Contents

**Structs**

- [`MessageReader`](#messagereader) - Reads [`Message`]s of type `T` in order and tracks which messages have already been read.
- [`PopulatedMessageReader`](#populatedmessagereader) - Reads [`Message`]s of type `T` in order and tracks which messages have already been read.

---

## bevy_ecs::message::message_reader::MessageReader

*Struct*

Reads [`Message`]s of type `T` in order and tracks which messages have already been read.

Use [`PopulatedMessageReader<T>`] to skip the system if there are no messages.

# Usage
```
# use bevy_ecs::prelude::*;

#[derive(Message)]
pub struct MyMessage(String); // Custom message type.
fn my_system(mut reader: MessageReader<MyMessage>) {
    for msg in reader.read() {
        println!("{}", msg.0)
    }
}

# bevy_ecs::system::assert_is_system(my_system);
```

# Concurrency

Unlike [`MessageWriter<T>`], systems with `MessageReader<T>` param can be executed concurrently
(but not concurrently with `MessageWriter<T>` or `MessageMutator<T>` systems for the same message type).

[`MessageWriter<T>`]: super::MessageWriter

**Generic Parameters:**
- 'w
- 's
- M

**Methods:**

- `fn read(self: & mut Self) -> MessageIterator<M>` - Iterates over the messages this [`MessageReader`] has not seen yet. This updates the
- `fn read_with_id(self: & mut Self) -> MessageIteratorWithId<M>` - Like [`read`](Self::read), except also returning the [`MessageId`](super::MessageId) of the messages.
- `fn par_read(self: & mut Self) -> MessageParIter<M>` - Returns a parallel iterator over the messages this [`MessageReader`] has not seen yet.
- `fn len(self: &Self) -> usize` - Determines the number of messages available to be read from this [`MessageReader`] without consuming any.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no messages available to read.
- `fn clear(self: & mut Self)` - Consumes all available messages.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::message::message_reader::PopulatedMessageReader

*Struct*

Reads [`Message`]s of type `T` in order and tracks which messages have already been read.
Skips the system if there no messages.

Use [`MessageReader<T>`] to run the system even if there are no messages.

Use the [`on_message`](crate::prelude::on_message) run condition to skip the system based on messages that it doesn't read.

**Generic Parameters:**
- 'w
- 's
- M

**Tuple Struct**: `()`

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut crate::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut crate::system::SystemMeta, system_access: & mut crate::system::SystemAccess, world: & mut crate::World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &crate::system::SystemMeta, world: crate::world::unsafe_world_cell::UnsafeWorldCell<'world>, change_tick: crate::change_detection::Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`




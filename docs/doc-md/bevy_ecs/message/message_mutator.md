**bevy_ecs > message > message_mutator**

# Module: message::message_mutator

## Contents

**Structs**

- [`MessageMutator`](#messagemutator) - Reads and writes [`Message`]s of type `T`, keeping track of which messages have already been read.

---

## bevy_ecs::message::message_mutator::MessageMutator

*Struct*

Reads and writes [`Message`]s of type `T`, keeping track of which messages have already been read.

This can be used if a system needs to both read and write messages of the same type.

Since it has exclusive access to the underlying messages, it also permits messages to be modified as they are read.
This is ideal for chains of systems that all want to modify the same messages.

# Usage

[`MessageMutator`]s are usually declared as a [`SystemParam`].
```
# use bevy_ecs::prelude::*;

#[derive(Message, Debug)]
pub struct MyMessage(pub u32); // Custom message type.
fn my_system(mut mutator: MessageMutator<MyMessage>) {
    // This message will be read immediately by this system,
    // and will then be visible to other systems.
    mutator.write(MyMessage(0));
    for message in mutator.read() {
        message.0 += 1;
        println!("received message: {:?}", message);
    }
    // This message will be read on the next run of this system,
    // but will be visible immediately to other systems.
    mutator.write(MyMessage(0));
}
```

# Concurrency

Multiple systems with `MessageMutator<T>` of the same message type can not run concurrently.
They also can not be executed in parallel with [`MessageReader`] or [`MessageWriter`].

# Clearing, Reading, and Peeking

Messages are stored in a double buffered queue that switches each frame. This switch also clears the previous
frame's messages. Messages should be read each frame otherwise they may be lost. For manual control over this
behavior, see [`Messages`].

Most of the time systems will want to use [`MessageMutator::read()`]. This function creates an iterator over
all messages that haven't been read yet by this system, marking the message as read in the process.

[`MessageReader`]: super::MessageReader
[`MessageWriter`]: super::MessageWriter

**Generic Parameters:**
- 'w
- 's
- M

**Methods:**

- `fn read(self: & mut Self) -> MessageMutIterator<M>` - Iterates over the messages this [`MessageMutator`] has not seen yet. This updates the
- `fn read_with_id(self: & mut Self) -> MessageMutIteratorWithId<M>` - Like [`read`](Self::read), except also returning the [`MessageId`] of the messages.
- `fn par_read(self: & mut Self) -> MessageMutParIter<M>` - Returns a parallel iterator over the messages this [`MessageMutator`] has not seen yet.
- `fn len(self: &Self) -> usize` - Determines the number of messages available to be read from this [`MessageMutator`] without consuming any.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no messages available to read.
- `fn clear(self: & mut Self)` - Consumes all available messages.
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




**bevy_ecs > message > message_cursor**

# Module: message::message_cursor

## Contents

**Structs**

- [`MessageCursor`](#messagecursor) - Stores the state for a [`MessageReader`] or [`MessageMutator`].

---

## bevy_ecs::message::message_cursor::MessageCursor

*Struct*

Stores the state for a [`MessageReader`] or [`MessageMutator`].

Access to the [`Messages<M>`] resource is required to read any incoming messages.

In almost all cases, you should just use a [`MessageReader`] to read messages,
or a [`MessageMutator`] to modify messages or to read and write messages in the same system,
which will automatically manage the state for you.

However, this type can be useful if you need to manually track messages.

# Example

```
use bevy_ecs::prelude::*;
use bevy_ecs::message::{Message, MessageCursor};

#[derive(Message, Clone, Debug)]
struct MyMessage;

/// A system that both sends and receives messages using a [`Local`] [`MessageCursor`].
fn send_and_receive_messages(
    // The `Local` `SystemParam` stores state inside the system itself, rather than in the world.
    // `MessageCursor<T>` is the internal state of `MessageMutator<T>`, which tracks which messages have been seen.
    mut local_message_reader: Local<MessageCursor<MyMessage>>,
    // We can access the `Messages` resource mutably, allowing us to both read and write its contents.
    mut messages: ResMut<Messages<MyMessage>>,
) {
    // We must collect the messages to resend, because we can't mutate messages while we're iterating over the messages.
    let mut messages_to_resend = Vec::new();

    for message in local_message_reader.read(&mut messages) {
         messages_to_resend.push(message.clone());
    }

    for message in messages_to_resend {
        messages.write(MyMessage);
    }
}

# bevy_ecs::system::assert_is_system(send_and_receive_messages);
```

[`MessageReader`]: super::MessageReader
[`MessageMutator`]: super::MessageMutator

**Generic Parameters:**
- M

**Methods:**

- `fn read<'a>(self: &'a  mut Self, messages: &'a Messages<M>) -> MessageIterator<'a, M>` - See [`MessageReader::read`](super::MessageReader::read)
- `fn read_mut<'a>(self: &'a  mut Self, messages: &'a  mut Messages<M>) -> MessageMutIterator<'a, M>` - See [`MessageMutator::read`](super::MessageMutator::read)
- `fn read_with_id<'a>(self: &'a  mut Self, messages: &'a Messages<M>) -> MessageIteratorWithId<'a, M>` - See [`MessageReader::read_with_id`](super::MessageReader::read_with_id)
- `fn read_mut_with_id<'a>(self: &'a  mut Self, messages: &'a  mut Messages<M>) -> MessageMutIteratorWithId<'a, M>` - See [`MessageMutator::read_with_id`](super::MessageMutator::read_with_id)
- `fn par_read<'a>(self: &'a  mut Self, messages: &'a Messages<M>) -> MessageParIter<'a, M>` - See [`MessageReader::par_read`](super::MessageReader::par_read)
- `fn par_read_mut<'a>(self: &'a  mut Self, messages: &'a  mut Messages<M>) -> MessageMutParIter<'a, M>` - See [`MessageMutator::par_read`](super::MessageMutator::par_read)
- `fn len(self: &Self, messages: &Messages<M>) -> usize` - See [`MessageReader::len`](super::MessageReader::len)
- `fn missed_messages(self: &Self, messages: &Messages<M>) -> usize` - Amount of messages we missed.
- `fn is_empty(self: &Self, messages: &Messages<M>) -> bool` - See [`MessageReader::is_empty()`](super::MessageReader::is_empty)
- `fn clear(self: & mut Self, messages: &Messages<M>)` - See [`MessageReader::clear()`](super::MessageReader::clear)

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




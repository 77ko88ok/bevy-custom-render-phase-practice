**bevy_ecs > message > message_reader > MessageReader**

# Module: message::message_reader::MessageReader

## Contents

**Functions**

- [`clear`](#clear) - Consumes all available messages.
- [`is_empty`](#is_empty) - Returns `true` if there are no messages available to read.
- [`len`](#len) - Determines the number of messages available to be read from this [`MessageReader`] without consuming any.
- [`par_read`](#par_read) - Returns a parallel iterator over the messages this [`MessageReader`] has not seen yet.
- [`read`](#read) - Iterates over the messages this [`MessageReader`] has not seen yet. This updates the
- [`read_with_id`](#read_with_id) - Like [`read`](Self::read), except also returning the [`MessageId`](super::MessageId) of the messages.

---

## bevy_ecs::message::message_reader::MessageReader::clear

*Function*

Consumes all available messages.

This means these messages will not appear in calls to [`MessageReader::read()`] or
[`MessageReader::read_with_id()`] and [`MessageReader::is_empty()`] will return `true`.

For usage, see [`MessageReader::is_empty()`].

```rust
fn clear(self: & mut Self)
```



## bevy_ecs::message::message_reader::MessageReader::is_empty

*Function*

Returns `true` if there are no messages available to read.

# Example

The following example shows a useful pattern where some behavior is triggered if new messages are available.
[`MessageReader::clear()`] is used so the same messages don't re-trigger the behavior the next time the system runs.

```
# use bevy_ecs::prelude::*;
#
#[derive(Message)]
struct Collision;

fn play_collision_sound(mut messages: MessageReader<Collision>) {
    if !messages.is_empty() {
        messages.clear();
        // Play a sound
    }
}
# bevy_ecs::system::assert_is_system(play_collision_sound);
```

```rust
fn is_empty(self: &Self) -> bool
```



## bevy_ecs::message::message_reader::MessageReader::len

*Function*

Determines the number of messages available to be read from this [`MessageReader`] without consuming any.

```rust
fn len(self: &Self) -> usize
```



## bevy_ecs::message::message_reader::MessageReader::par_read

*Function*

Returns a parallel iterator over the messages this [`MessageReader`] has not seen yet.
See also [`for_each`](MessageParIter::for_each).

# Example
```
# use bevy_ecs::prelude::*;
# use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Message)]
struct MyMessage {
    value: usize,
}

#[derive(Resource, Default)]
struct Counter(AtomicUsize);

// setup
let mut world = World::new();
world.init_resource::<Messages<MyMessage>>();
world.insert_resource(Counter::default());

let mut schedule = Schedule::default();
schedule.add_systems(|mut messages: MessageReader<MyMessage>, counter: Res<Counter>| {
    messages.par_read().for_each(|MyMessage { value }| {
        counter.0.fetch_add(*value, Ordering::Relaxed);
    });
});
for value in 0..100 {
    world.write_message(MyMessage { value });
}
schedule.run(&mut world);
let Counter(counter) = world.remove_resource::<Counter>().unwrap();
// all messages were processed
assert_eq!(counter.into_inner(), 4950);
```

```rust
fn par_read(self: & mut Self) -> MessageParIter<M>
```



## bevy_ecs::message::message_reader::MessageReader::read

*Function*

Iterates over the messages this [`MessageReader`] has not seen yet. This updates the
[`MessageReader`]'s message counter, which means subsequent message reads will not include messages
that happened before now.

```rust
fn read(self: & mut Self) -> MessageIterator<M>
```



## bevy_ecs::message::message_reader::MessageReader::read_with_id

*Function*

Like [`read`](Self::read), except also returning the [`MessageId`](super::MessageId) of the messages.

```rust
fn read_with_id(self: & mut Self) -> MessageIteratorWithId<M>
```




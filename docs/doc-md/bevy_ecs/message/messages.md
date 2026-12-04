**bevy_ecs > message > messages**

# Module: message::messages

## Contents

**Structs**

- [`Messages`](#messages) - A message collection that represents the messages that occurred within the last two
- [`WriteBatchIds`](#writebatchids) - [`Iterator`] over written [`MessageIds`](`MessageId`) from a batch.

---

## bevy_ecs::message::messages::Messages

*Struct*

A message collection that represents the messages that occurred within the last two
[`Messages::update`] calls.
Messages can be written to using a [`MessageWriter`]
and are typically cheaply read using a [`MessageReader`].

Each message can be consumed by multiple systems, in parallel,
with consumption tracked by the [`MessageReader`] on a per-system basis.

If no [ordering](https://github.com/bevyengine/bevy/blob/main/examples/ecs/ecs_guide.rs)
is applied between writing and reading systems, there is a risk of a race condition.
This means that whether the messages arrive before or after the next [`Messages::update`] is unpredictable.

This collection is meant to be paired with a system that calls
[`Messages::update`] exactly once per update/frame.

[`message_update_system`] is a system that does this, typically initialized automatically using
[`add_message`](https://docs.rs/bevy/*/bevy/app/struct.App.html#method.add_message).
[`MessageReader`]s are expected to read messages from this collection at least once per loop/frame.
Messages will persist across a single frame boundary and so ordering of message producers and
consumers is not critical (although poorly-planned ordering may cause accumulating lag).
If messages are not handled by the end of the frame after they are updated, they will be
dropped silently.

# Example

```
use bevy_ecs::message::{Message, Messages};

#[derive(Message)]
struct MyMessage {
    value: usize
}

// setup
let mut messages = Messages::<MyMessage>::default();
let mut cursor = messages.get_cursor();

// run this once per update/frame
messages.update();

// somewhere else: write a message
messages.write(MyMessage { value: 1 });

// somewhere else: read the messages
for message in cursor.read(&messages) {
    assert_eq!(message.value, 1)
}

// messages are only processed once per reader
assert_eq!(cursor.read(&messages).count(), 0);
```

# Details

[`Messages`] is implemented using a variation of a double buffer strategy.
Each call to [`update`](Messages::update) swaps buffers and clears out the oldest one.
- [`MessageReader`]s will read messages from both buffers.
- [`MessageReader`]s that read at least once per update will never drop messages.
- [`MessageReader`]s that read once within two updates might still receive some messages
- [`MessageReader`]s that read after two updates are guaranteed to drop all messages that occurred
  before those updates.

The buffers in [`Messages`] will grow indefinitely if [`update`](Messages::update) is never called.

An alternative call pattern would be to call [`update`](Messages::update)
manually across frames to control when messages are cleared.
This complicates consumption and risks ever-expanding memory usage if not cleaned up,
but can be done by adding your message as a resource instead of using
[`add_message`](https://docs.rs/bevy/*/bevy/app/struct.App.html#method.add_message).

[Example usage.](https://github.com/bevyengine/bevy/blob/latest/examples/ecs/message.rs)
[Example usage standalone.](https://github.com/bevyengine/bevy/blob/latest/crates/bevy_ecs/examples/messages.rs)

[`MessageReader`]: super::MessageReader
[`MessageWriter`]: super::MessageWriter
[`message_update_system`]: super::message_update_system

**Generic Parameters:**
- M

**Methods:**

- `fn oldest_message_count(self: &Self) -> usize` - Returns the index of the oldest message stored in the message buffer.
- `fn write(self: & mut Self, message: M) -> MessageId<M>` - Writes an `message` to the current message buffer.
- `fn write_batch<impl IntoIterator<Item = M>>(self: & mut Self, messages: impl Trait) -> WriteBatchIds<M>` - Writes a list of `messages` all at once, which can later be read by [`MessageReader`](super::MessageReader)s.
- `fn write_default(self: & mut Self) -> MessageId<M>` - Writes the default value of the message. Useful when the message is an empty struct.
- `fn get_cursor(self: &Self) -> MessageCursor<M>` - Gets a new [`MessageCursor`]. This will include all messages already in the message buffers.
- `fn get_cursor_current(self: &Self) -> MessageCursor<M>` - Gets a new [`MessageCursor`]. This will ignore all messages already in the message buffers.
- `fn update(self: & mut Self)` - Swaps the message buffers and clears the oldest message buffer. In general, this should be
- `fn update_drain(self: & mut Self) -> impl Trait` - Swaps the message buffers and drains the oldest message buffer, returning an iterator
- `fn clear(self: & mut Self)` - Removes all messages.
- `fn len(self: &Self) -> usize` - Returns the number of messages currently stored in the message buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no messages currently stored in the message buffer.
- `fn drain(self: & mut Self) -> impl Trait` - Creates a draining iterator that removes all messages.
- `fn iter_current_update_messages(self: &Self) -> impl Trait` - Iterates over messages that happened since the last "update" call.
- `fn get_message(self: &Self, id: usize) -> Option<(&M, MessageId<M>)>` - Get a specific message by id if it still exists in the messages buffer.

**Traits:** Resource

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_ecs::message::messages::WriteBatchIds

*Struct*

[`Iterator`] over written [`MessageIds`](`MessageId`) from a batch.

**Generic Parameters:**
- M

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`




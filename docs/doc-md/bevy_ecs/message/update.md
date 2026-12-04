**bevy_ecs > message > update**

# Module: message::update

## Contents

**Functions**

- [`message_update_condition`](#message_update_condition) - A run condition for [`message_update_system`].
- [`message_update_system`](#message_update_system) - A system that calls [`Messages::update`](super::Messages::update) on all registered [`Messages`][super::Messages] in the world.
- [`signal_message_update_system`](#signal_message_update_system) - Signals the [`message_update_system`] to run after `FixedUpdate` systems.

---

## bevy_ecs::message::update::message_update_condition

*Function*

A run condition for [`message_update_system`].

If [`signal_message_update_system`] has been run at least once,
we will wait for it to be run again before updating the messages.

Otherwise, we will always update the messages.

```rust
fn message_update_condition(maybe_signal: Option<crate::Res<crate::MessageRegistry>>) -> bool
```



## bevy_ecs::message::update::message_update_system

*Function*

A system that calls [`Messages::update`](super::Messages::update) on all registered [`Messages`][super::Messages] in the world.

```rust
fn message_update_system(world: & mut crate::world::World, last_change_tick: crate::Local<crate::change_detection::Tick>)
```



## bevy_ecs::message::update::signal_message_update_system

*Function*

Signals the [`message_update_system`] to run after `FixedUpdate` systems.

This will change the behavior of the [`MessageRegistry`] to only run after a fixed update cycle has passed.
Normally, this will simply run every frame.

```rust
fn signal_message_update_system(signal: Option<crate::ResMut<crate::MessageRegistry>>)
```




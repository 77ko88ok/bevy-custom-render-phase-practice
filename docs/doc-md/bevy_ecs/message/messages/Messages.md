**bevy_ecs > message > messages > Messages**

# Module: message::messages::Messages

## Contents

**Functions**

- [`update`](#update) - Swaps the message buffers and clears the oldest message buffer. In general, this should be
- [`update_drain`](#update_drain) - Swaps the message buffers and drains the oldest message buffer, returning an iterator

---

## bevy_ecs::message::messages::Messages::update

*Function*

Swaps the message buffers and clears the oldest message buffer. In general, this should be
called once per frame/update.

If you need access to the messages that were removed, consider using [`Messages::update_drain`].

```rust
fn update(self: & mut Self)
```



## bevy_ecs::message::messages::Messages::update_drain

*Function*

Swaps the message buffers and drains the oldest message buffer, returning an iterator
of all messages that were removed. In general, this should be called once per frame/update.

If you do not need to take ownership of the removed messages, use [`Messages::update`] instead.

```rust
fn update_drain(self: & mut Self) -> impl Trait
```




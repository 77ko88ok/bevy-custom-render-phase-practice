**bevy_ecs > lifecycle > RemovedComponents**

# Module: lifecycle::RemovedComponents

## Contents

**Functions**

- [`is_empty`](#is_empty) - Returns `true` if there are no messages available to read.
- [`read`](#read) - Iterates over the messages this [`RemovedComponents`] has not seen yet. This updates the
- [`read_with_id`](#read_with_id) - Like [`read`](Self::read), except also returning the [`MessageId`] of the messages.

---

## bevy_ecs::lifecycle::RemovedComponents::is_empty

*Function*

Returns `true` if there are no messages available to read.

```rust
fn is_empty(self: &Self) -> bool
```



## bevy_ecs::lifecycle::RemovedComponents::read

*Function*

Iterates over the messages this [`RemovedComponents`] has not seen yet. This updates the
[`RemovedComponents`]'s message counter, which means subsequent message reads will not include messages
that happened before now.

```rust
fn read(self: & mut Self) -> RemovedIter
```



## bevy_ecs::lifecycle::RemovedComponents::read_with_id

*Function*

Like [`read`](Self::read), except also returning the [`MessageId`] of the messages.

```rust
fn read_with_id(self: & mut Self) -> RemovedIterWithId
```




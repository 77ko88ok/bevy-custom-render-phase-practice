**bevy_animation > ActiveAnimation**

# Module: ActiveAnimation

## Contents

**Functions**

- [`seek_to`](#seek_to) - Seeks to a specific time in the animation.
- [`set_seek_time`](#set_seek_time) - Seeks to a specific time in the animation.
- [`weight`](#weight) - Returns the current weight of this animation.

---

## bevy_animation::ActiveAnimation::seek_to

*Function*

Seeks to a specific time in the animation.

Note that any events between the current time and `seek_time`
will be triggered on the next update.
Use [`set_seek_time`](Self::set_seek_time) if this is undesired.

```rust
fn seek_to(self: & mut Self, seek_time: f32) -> & mut Self
```



## bevy_animation::ActiveAnimation::set_seek_time

*Function*

Seeks to a specific time in the animation.

This will not trigger events between the current time and `seek_time`.
Use [`seek_to`](Self::seek_to) if this is desired.

```rust
fn set_seek_time(self: & mut Self, seek_time: f32) -> & mut Self
```



## bevy_animation::ActiveAnimation::weight

*Function*

Returns the current weight of this animation.

```rust
fn weight(self: &Self) -> f32
```




**bevy_ecs > change_detection > tick > Tick**

# Module: change_detection::tick::Tick

## Contents

**Functions**

- [`is_newer_than`](#is_newer_than) - Returns `true` if this `Tick` occurred since the system's `last_run`.

---

## bevy_ecs::change_detection::tick::Tick::is_newer_than

*Function*

Returns `true` if this `Tick` occurred since the system's `last_run`.

`this_run` is the current tick of the system, used as a reference to help deal with wraparound.

```rust
fn is_newer_than(self: Self, last_run: Tick, this_run: Tick) -> bool
```




**bevy_state > state > resources > NextState**

# Module: state::resources::NextState

## Contents

**Functions**

- [`set`](#set) - Tentatively set a pending state transition to `Some(state)`.
- [`set_if_different`](#set_if_different) - Tentatively set a pending state transition to `Some(state)`.

---

## bevy_state::state::resources::NextState::set

*Function*

Tentatively set a pending state transition to `Some(state)`.

This will run the state transition schedules [`OnEnter`](crate::state::OnEnter) and [`OnExit`](crate::state::OnExit).
If you want to skip those schedules when transitioning to the same state, use [`set_if_different`](Self::set_if_different) instead.

```rust
fn set(self: & mut Self, state: S)
```



## bevy_state::state::resources::NextState::set_if_different

*Function*

Tentatively set a pending state transition to `Some(state)`.

Like [`set`](Self::set), but will not run any state transition schedules if the target state is the same as the current one.
If [`set`](Self::set) has already been called in the same frame with the same state, the transition schedules will be run anyways.

```rust
fn set_if_different(self: & mut Self, state: S)
```




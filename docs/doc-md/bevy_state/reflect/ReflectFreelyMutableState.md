**bevy_state > reflect > ReflectFreelyMutableState**

# Module: reflect::ReflectFreelyMutableState

## Contents

**Functions**

- [`set_next_state`](#set_next_state) - Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`].
- [`set_next_state_if_different`](#set_next_state_if_different) - Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`], skipping state transitions if the target state is the same as the current state.

---

## bevy_state::reflect::ReflectFreelyMutableState::set_next_state

*Function*

Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`].

```rust
fn set_next_state(self: &Self, world: & mut World, state: &dyn Reflect, registry: &TypeRegistry)
```



## bevy_state::reflect::ReflectFreelyMutableState::set_next_state_if_different

*Function*

Tentatively set a pending state transition to a reflected [`ReflectFreelyMutableState`], skipping state transitions if the target state is the same as the current state.

```rust
fn set_next_state_if_different(self: &Self, world: & mut World, state: &dyn Reflect, registry: &TypeRegistry)
```




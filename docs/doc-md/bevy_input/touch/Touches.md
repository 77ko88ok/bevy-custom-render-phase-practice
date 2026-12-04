**bevy_input > touch > Touches**

# Module: touch::Touches

## Contents

**Functions**

- [`clear`](#clear) - Clears `just_pressed`, `just_released`, and `just_canceled` data for every touch input.
- [`just_canceled`](#just_canceled) - Returns `true` if the input corresponding to the `id` has just been canceled.
- [`just_pressed`](#just_pressed) - Returns `true` if the input corresponding to the `id` has just been pressed.
- [`just_released`](#just_released) - Returns `true` if the input corresponding to the `id` has just been released.
- [`reset_all`](#reset_all) - Clears `pressed`, `just_pressed`, `just_released`, and `just_canceled` data for every touch input.

---

## bevy_input::touch::Touches::clear

*Function*

Clears `just_pressed`, `just_released`, and `just_canceled` data for every touch input.

See also [`Touches::reset_all`] for a full reset.

```rust
fn clear(self: & mut Self)
```



## bevy_input::touch::Touches::just_canceled

*Function*

Returns `true` if the input corresponding to the `id` has just been canceled.

```rust
fn just_canceled(self: &Self, id: u64) -> bool
```



## bevy_input::touch::Touches::just_pressed

*Function*

Returns `true` if the input corresponding to the `id` has just been pressed.

```rust
fn just_pressed(self: &Self, id: u64) -> bool
```



## bevy_input::touch::Touches::just_released

*Function*

Returns `true` if the input corresponding to the `id` has just been released.

```rust
fn just_released(self: &Self, id: u64) -> bool
```



## bevy_input::touch::Touches::reset_all

*Function*

Clears `pressed`, `just_pressed`, `just_released`, and `just_canceled` data for every touch input.

See also [`Touches::clear`] for clearing only touches that have just been pressed, released or canceled.

```rust
fn reset_all(self: & mut Self)
```




**bevy_input > button_input > ButtonInput**

# Module: button_input::ButtonInput

## Contents

**Functions**

- [`any_just_pressed`](#any_just_pressed) - Returns `true` if any item in `inputs` has been pressed during the current frame.
- [`any_just_released`](#any_just_released) - Returns `true` if any item in `inputs` has just been released.
- [`any_pressed`](#any_pressed) - Returns `true` if any item in `inputs` has been pressed.
- [`clear`](#clear) - Clears the `just pressed` and `just released` data for every input.
- [`clear_just_pressed`](#clear_just_pressed) - Clears the `just_pressed` state of the `input` and returns `true` if the `input` has just been pressed.
- [`clear_just_released`](#clear_just_released) - Clears the `just_released` state of the `input` and returns `true` if the `input` has just been released.
- [`get_just_pressed`](#get_just_pressed) - An iterator visiting every just pressed input in arbitrary order.
- [`get_just_released`](#get_just_released) - An iterator visiting every just released input in arbitrary order.
- [`get_pressed`](#get_pressed) - An iterator visiting every pressed input in arbitrary order.
- [`just_pressed`](#just_pressed) - Returns `true` if the `input` has been pressed during the current frame.
- [`just_released`](#just_released) - Returns `true` if the `input` has been released during the current frame.
- [`press`](#press) - Registers a press for the given `input`.
- [`pressed`](#pressed) - Returns `true` if the `input` has been pressed.
- [`release`](#release) - Registers a release for the given `input`.
- [`release_all`](#release_all) - Registers a release for all currently pressed inputs.
- [`reset`](#reset) - Clears the `pressed`, `just_pressed` and `just_released` data of the `input`.
- [`reset_all`](#reset_all) - Clears the `pressed`, `just_pressed`, and `just_released` data for every input.

---

## bevy_input::button_input::ButtonInput::any_just_pressed

*Function*

Returns `true` if any item in `inputs` has been pressed during the current frame.

```rust
fn any_just_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool
```



## bevy_input::button_input::ButtonInput::any_just_released

*Function*

Returns `true` if any item in `inputs` has just been released.

```rust
fn any_just_released<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool
```



## bevy_input::button_input::ButtonInput::any_pressed

*Function*

Returns `true` if any item in `inputs` has been pressed.

```rust
fn any_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool
```



## bevy_input::button_input::ButtonInput::clear

*Function*

Clears the `just pressed` and `just released` data for every input.

See also [`ButtonInput::reset_all`] for a full reset.

```rust
fn clear(self: & mut Self)
```



## bevy_input::button_input::ButtonInput::clear_just_pressed

*Function*

Clears the `just_pressed` state of the `input` and returns `true` if the `input` has just been pressed.

Future calls to [`ButtonInput::just_pressed`] for the given input will return false until a new press event occurs.

```rust
fn clear_just_pressed(self: & mut Self, input: T) -> bool
```



## bevy_input::button_input::ButtonInput::clear_just_released

*Function*

Clears the `just_released` state of the `input` and returns `true` if the `input` has just been released.

Future calls to [`ButtonInput::just_released`] for the given input will return false until a new release event occurs.

```rust
fn clear_just_released(self: & mut Self, input: T) -> bool
```



## bevy_input::button_input::ButtonInput::get_just_pressed

*Function*

An iterator visiting every just pressed input in arbitrary order.

Note: Returned elements do not imply information regarding the current state of [`ButtonInput::pressed`] or [`ButtonInput::just_released`].

```rust
fn get_just_pressed(self: &Self) -> impl Trait
```



## bevy_input::button_input::ButtonInput::get_just_released

*Function*

An iterator visiting every just released input in arbitrary order.

Note: Returned elements do not imply information regarding the current state of [`ButtonInput::pressed`] or [`ButtonInput::just_pressed`].

```rust
fn get_just_released(self: &Self) -> impl Trait
```



## bevy_input::button_input::ButtonInput::get_pressed

*Function*

An iterator visiting every pressed input in arbitrary order.

```rust
fn get_pressed(self: &Self) -> impl Trait
```



## bevy_input::button_input::ButtonInput::just_pressed

*Function*

Returns `true` if the `input` has been pressed during the current frame.

Note: This function does not imply information regarding the current state of [`ButtonInput::pressed`] or [`ButtonInput::just_released`].

```rust
fn just_pressed(self: &Self, input: T) -> bool
```



## bevy_input::button_input::ButtonInput::just_released

*Function*

Returns `true` if the `input` has been released during the current frame.

Note: This function does not imply information regarding the current state of [`ButtonInput::pressed`] or [`ButtonInput::just_pressed`].

```rust
fn just_released(self: &Self, input: T) -> bool
```



## bevy_input::button_input::ButtonInput::press

*Function*

Registers a press for the given `input`.

```rust
fn press(self: & mut Self, input: T)
```



## bevy_input::button_input::ButtonInput::pressed

*Function*

Returns `true` if the `input` has been pressed.

```rust
fn pressed(self: &Self, input: T) -> bool
```



## bevy_input::button_input::ButtonInput::release

*Function*

Registers a release for the given `input`.

```rust
fn release(self: & mut Self, input: T)
```



## bevy_input::button_input::ButtonInput::release_all

*Function*

Registers a release for all currently pressed inputs.

```rust
fn release_all(self: & mut Self)
```



## bevy_input::button_input::ButtonInput::reset

*Function*

Clears the `pressed`, `just_pressed` and `just_released` data of the `input`.

```rust
fn reset(self: & mut Self, input: T)
```



## bevy_input::button_input::ButtonInput::reset_all

*Function*

Clears the `pressed`, `just_pressed`, and `just_released` data for every input.

See also [`ButtonInput::clear`] for simulating elapsed time steps.

```rust
fn reset_all(self: & mut Self)
```




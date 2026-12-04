**bevy_ecs > system > function_system > SystemState**

# Module: system::function_system::SystemState

## Contents

**Functions**

- [`build_any_system`](#build_any_system) - Create a [`FunctionSystem`] from a [`SystemState`].
- [`build_system`](#build_system) - Create a [`FunctionSystem`] from a [`SystemState`].
- [`build_system_with_input`](#build_system_with_input) - Create a [`FunctionSystem`] from a [`SystemState`].
- [`get`](#get) - Retrieve the [`SystemParam`] values. This can only be called when all parameters are read-only.
- [`get_mut`](#get_mut) - Retrieve the mutable [`SystemParam`] values.
- [`new`](#new) - Creates a new [`SystemState`] with default state.

---

## bevy_ecs::system::function_system::SystemState::build_any_system

*Function*

Create a [`FunctionSystem`] from a [`SystemState`].
This method signature allows any system function, but the compiler will not perform type inference on closure parameters.
You can use [`SystemState::build_system()`] or [`SystemState::build_system_with_input()`] to get type inference on parameters.

```rust
fn build_any_system<Marker, In, Out, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>
```



## bevy_ecs::system::function_system::SystemState::build_system

*Function*

Create a [`FunctionSystem`] from a [`SystemState`].
This method signature allows type inference of closure parameters for a system with no input.
You can use [`SystemState::build_system_with_input()`] if you have input, or [`SystemState::build_any_system()`] if you don't need type inference.

```rust
fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>
```



## bevy_ecs::system::function_system::SystemState::build_system_with_input

*Function*

Create a [`FunctionSystem`] from a [`SystemState`].
This method signature allows type inference of closure parameters for a system with input.
You can use [`SystemState::build_system()`] if you have no input, or [`SystemState::build_any_system()`] if you don't need type inference.

```rust
fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>
```



## bevy_ecs::system::function_system::SystemState::get

*Function*

Retrieve the [`SystemParam`] values. This can only be called when all parameters are read-only.

Returns an error if system parameter validation fails.

```rust
fn get<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<SystemParamItem<'w, 's, Param>, SystemParamValidationError>
```



## bevy_ecs::system::function_system::SystemState::get_mut

*Function*

Retrieve the mutable [`SystemParam`] values.

Returns an error if system parameter validation fails.

```rust
fn get_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> Result<SystemParamItem<'w, 's, Param>, SystemParamValidationError>
```



## bevy_ecs::system::function_system::SystemState::new

*Function*

Creates a new [`SystemState`] with default state.

```rust
fn new(world: & mut World) -> Self
```




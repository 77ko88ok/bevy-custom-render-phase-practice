**bevy_app > sub_app > SubApp**

# Module: sub_app::SubApp

## Contents

**Functions**

- [`extract`](#extract) - Extracts data from `world` into the app's world using the registered extract method.
- [`set_extract`](#set_extract) - Sets the method that will be called by [`extract`](Self::extract).
- [`update`](#update) - Runs the default schedule and updates internal component trackers.
- [`world`](#world) - Returns a reference to the [`World`].
- [`world_mut`](#world_mut) - Returns a mutable reference to the [`World`].

---

## bevy_app::sub_app::SubApp::extract

*Function*

Extracts data from `world` into the app's world using the registered extract method.

**Note:** There is no default extract method. Calling `extract` does nothing if
[`set_extract`](Self::set_extract) has not been called.

```rust
fn extract(self: & mut Self, world: & mut World)
```



## bevy_app::sub_app::SubApp::set_extract

*Function*

Sets the method that will be called by [`extract`](Self::extract).

The first argument is the `World` to extract data from, the second argument is the app `World`.

```rust
fn set_extract<F>(self: & mut Self, extract: F) -> & mut Self
```



## bevy_app::sub_app::SubApp::update

*Function*

Runs the default schedule and updates internal component trackers.

```rust
fn update(self: & mut Self)
```



## bevy_app::sub_app::SubApp::world

*Function*

Returns a reference to the [`World`].

```rust
fn world(self: &Self) -> &World
```



## bevy_app::sub_app::SubApp::world_mut

*Function*

Returns a mutable reference to the [`World`].

```rust
fn world_mut(self: & mut Self) -> & mut World
```




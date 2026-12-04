**bevy_window > system**

# Module: system

## Contents

**Structs**

- [`ExitSystems`](#exitsystems) - A [`SystemSet`] for the system that exits the application.

**Functions**

- [`close_when_requested`](#close_when_requested) - Close windows in response to [`WindowCloseRequested`] (e.g.  when the close button is pressed).
- [`exit_on_all_closed`](#exit_on_all_closed) - Exit the application when there are no open windows.
- [`exit_on_primary_closed`](#exit_on_primary_closed) - Exit the application when the primary window has been closed

---

## bevy_window::system::ExitSystems

*Struct*

A [`SystemSet`] for the system that exits the application.
Which can be either [`exit_on_all_closed`] or [`exit_on_primary_closed`].

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_window::system::close_when_requested

*Function*

Close windows in response to [`WindowCloseRequested`] (e.g.  when the close button is pressed).

This system is added by the [`WindowPlugin`] in the default configuration.
To disable this behavior, set `close_when_requested` (on the [`WindowPlugin`]) to `false`.
Ensure that you read the caveats documented on that field if doing so.

[`WindowPlugin`]: crate::WindowPlugin

```rust
fn close_when_requested(commands: Commands, closed: MessageReader<crate::WindowCloseRequested>, closing: Query<Entity, With<crate::ClosingWindow>>)
```



## bevy_window::system::exit_on_all_closed

*Function*

Exit the application when there are no open windows.

This system is added by the [`WindowPlugin`] in the default configuration.
To disable this behavior, set `close_when_requested` (on the [`WindowPlugin`]) to `false`.
Ensure that you read the caveats documented on that field if doing so.

[`WindowPlugin`]: crate::WindowPlugin

```rust
fn exit_on_all_closed(app_exit_writer: MessageWriter<bevy_app::AppExit>, windows: Query<(), With<crate::Window>>)
```



## bevy_window::system::exit_on_primary_closed

*Function*

Exit the application when the primary window has been closed

This system is added by the [`WindowPlugin`]

[`WindowPlugin`]: crate::WindowPlugin

```rust
fn exit_on_primary_closed(app_exit_writer: MessageWriter<bevy_app::AppExit>, windows: Query<(), (With<crate::Window>, With<crate::PrimaryWindow>)>)
```




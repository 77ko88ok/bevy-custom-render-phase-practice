**bevy_window**

# Module: bevy_window

## Contents

**Modules**

- [`prelude`](#prelude) - The windowing prelude.

**Structs**

- [`WindowPlugin`](#windowplugin) - A [`Plugin`] that defines an interface for windowing support in Bevy.

**Enums**

- [`ExitCondition`](#exitcondition) - Defines the specific conditions the application should exit on

---

## bevy_window::ExitCondition

*Enum*

Defines the specific conditions the application should exit on

**Variants:**
- `OnPrimaryClosed` - Close application when the primary window is closed
- `OnAllClosed` - Close application when all windows are closed
- `DontExit` - Keep application running headless even after closing all windows

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_window::WindowPlugin

*Struct*

A [`Plugin`] that defines an interface for windowing support in Bevy.

**Fields:**
- `primary_window: Option<Window>` - Settings for the primary window.
- `primary_cursor_options: Option<CursorOptions>` - Settings for the cursor on the primary window.
- `exit_condition: ExitCondition` - Whether to exit the app when there are no open windows.
- `close_when_requested: bool` - Whether to close windows when they are requested to be closed (i.e.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## Module: prelude

The windowing prelude.

This includes the most common types in this crate, re-exported for your convenience.




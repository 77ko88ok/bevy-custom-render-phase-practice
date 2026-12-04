**bevy_app > terminal_ctrl_c_handler**

# Module: terminal_ctrl_c_handler

## Contents

**Structs**

- [`TerminalCtrlCHandlerPlugin`](#terminalctrlchandlerplugin) - Gracefully handles `Ctrl+C` by emitting a [`AppExit`] event. This plugin is part of the `DefaultPlugins`.

---

## bevy_app::terminal_ctrl_c_handler::TerminalCtrlCHandlerPlugin

*Struct*

Gracefully handles `Ctrl+C` by emitting a [`AppExit`] event. This plugin is part of the `DefaultPlugins`.

```no_run
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, PluginGroup, TerminalCtrlCHandlerPlugin};
fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(TerminalCtrlCHandlerPlugin)
        .run();
}
```

If you want to setup your own `Ctrl+C` handler, you should call the
[`TerminalCtrlCHandlerPlugin::gracefully_exit`] function in your handler if you want bevy to gracefully exit.
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, TerminalCtrlCHandlerPlugin, ctrlc};
fn main() {
    // Your own `Ctrl+C` handler
    ctrlc::set_handler(move || {
        // Other clean up code ...

        TerminalCtrlCHandlerPlugin::gracefully_exit();
    });

    App::new()
        .add_plugins(DefaultPlugins)
        .run();
}
```

**Unit Struct**

**Methods:**

- `fn gracefully_exit()` - When called the first time, it sends the [`AppExit`] event to all apps using
- `fn register_exit_handler<impl Fn() + Send + 'static>(handler: impl Trait)` - Registers a `handler` that is invoked when `Ctrl+C` is received.
- `fn exit_on_flag(app_exit_writer: MessageWriter<AppExit>)` - Sends a [`AppExit`] event when the user presses `Ctrl+C` on the terminal.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`




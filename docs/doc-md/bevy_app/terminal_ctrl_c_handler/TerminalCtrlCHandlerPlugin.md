**bevy_app > terminal_ctrl_c_handler > TerminalCtrlCHandlerPlugin**

# Module: terminal_ctrl_c_handler::TerminalCtrlCHandlerPlugin

## Contents

**Functions**

- [`gracefully_exit`](#gracefully_exit) - When called the first time, it sends the [`AppExit`] event to all apps using

---

## bevy_app::terminal_ctrl_c_handler::TerminalCtrlCHandlerPlugin::gracefully_exit

*Function*

When called the first time, it sends the [`AppExit`] event to all apps using
this plugin to make them gracefully exit.

If called more than once, it exits immediately.

```rust
fn gracefully_exit()
```




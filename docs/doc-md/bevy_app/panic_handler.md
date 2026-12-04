**bevy_app > panic_handler**

# Module: panic_handler

## Contents

**Structs**

- [`PanicHandlerPlugin`](#panichandlerplugin) - Adds sensible panic handlers to Apps. This plugin is part of the `DefaultPlugins`. Adding

---

## bevy_app::panic_handler::PanicHandlerPlugin

*Struct*

Adds sensible panic handlers to Apps. This plugin is part of the `DefaultPlugins`. Adding
this plugin will setup a panic hook appropriate to your target platform:
* On Wasm, uses [`console_error_panic_hook`](https://crates.io/crates/console_error_panic_hook), logging
  to the browser console.
* Other platforms are currently not setup.

```no_run
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, PluginGroup, PanicHandlerPlugin};
fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(PanicHandlerPlugin)
        .run();
}
```

If you want to setup your own panic handler, you should disable this
plugin from `DefaultPlugins`:
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, PanicHandlerPlugin};
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.build().disable::<PanicHandlerPlugin>())
        .run();
}
```

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, _app: & mut App)`
- **Default**
  - `fn default() -> Self`




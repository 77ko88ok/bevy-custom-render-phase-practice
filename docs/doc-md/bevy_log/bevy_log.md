**bevy_log**

# Module: bevy_log

## Contents

**Modules**

- [`prelude`](#prelude) - The log prelude.

**Macros**

- [`debug_once`](#debug_once) - Call [`debug!`](crate::debug) once per call site.
- [`error_once`](#error_once) - Call [`error!`](crate::error) once per call site.
- [`info_once`](#info_once) - Call [`info!`](crate::info) once per call site.
- [`trace_once`](#trace_once) - Call [`trace!`](crate::trace) once per call site.
- [`warn_once`](#warn_once) - Call [`warn!`](crate::warn) once per call site.

**Structs**

- [`LogPlugin`](#logplugin) - Adds logging to Apps. This plugin is part of the `DefaultPlugins`. Adding

**Constants**

- [`DEFAULT_FILTER`](#default_filter) - The default [`LogPlugin`] [`EnvFilter`].

**Type Aliases**

- [`BoxedFmtLayer`](#boxedfmtlayer) - A boxed [`Layer`] that can be used with [`LogPlugin::fmt_layer`].
- [`BoxedLayer`](#boxedlayer) - A boxed [`Layer`] that can be used with [`LogPlugin::custom_layer`].

---

## bevy_log::BoxedFmtLayer

*Type Alias*: `Box<dyn Layer>`

A boxed [`Layer`] that can be used with [`LogPlugin::fmt_layer`].



## bevy_log::BoxedLayer

*Type Alias*: `Box<dyn Layer>`

A boxed [`Layer`] that can be used with [`LogPlugin::custom_layer`].



## bevy_log::DEFAULT_FILTER

*Constant*: `&str`

The default [`LogPlugin`] [`EnvFilter`].



## bevy_log::LogPlugin

*Struct*

Adds logging to Apps. This plugin is part of the `DefaultPlugins`. Adding
this plugin will setup a collector appropriate to your target platform:
* Using [`tracing-subscriber`](https://crates.io/crates/tracing-subscriber) by default,
  logging to `stdout`.
* Using [`android_log-sys`](https://crates.io/crates/android_log-sys) on Android,
  logging to Android logs.
* Using [`tracing-wasm`](https://crates.io/crates/tracing-wasm) in Wasm, logging
  to the browser console.

You can configure this plugin.
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup};
# use bevy_log::LogPlugin;
# use tracing::Level;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::DEBUG,
            filter: "wgpu=error,bevy_render=info,bevy_ecs=trace".to_string(),
            custom_layer: |_| None,
            fmt_layer: |_| None,
        }))
        .run();
}
```

Log level can also be changed using the `RUST_LOG` environment variable.
For example, using `RUST_LOG=wgpu=error,bevy_render=info,bevy_ecs=trace cargo run ..`

It has the same syntax as the field [`LogPlugin::filter`], see [`EnvFilter`].
If you define the `RUST_LOG` environment variable, the [`LogPlugin`] settings
will be ignored.

Also, to disable color terminal output (ANSI escape codes), you can
set the environment variable `NO_COLOR` to any value. This common
convention is documented at [no-color.org](https://no-color.org/).
For example:
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup};
# use bevy_log::LogPlugin;
fn main() {
#   // SAFETY: Single-threaded
#   unsafe {
    std::env::set_var("NO_COLOR", "1");
#   }
    App::new()
       .add_plugins(DefaultPlugins)
       .run();
}
```

If you want to setup your own tracing collector, you should disable this
plugin from `DefaultPlugins`:
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup};
# use bevy_log::LogPlugin;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.build().disable::<LogPlugin>())
        .run();
}
```
# Example Setup

For a quick setup that enables all first-party logging while not showing any of your dependencies'
log data, you can configure the plugin as shown below.

```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup};
# use bevy_log::*;
App::new()
    .add_plugins(DefaultPlugins.set(LogPlugin {
        filter: "warn,my_crate=trace".to_string(), //specific filters
        level: Level::TRACE,//Change this to be globally change levels
        ..Default::default()
        }))
    .run();
```
The filter (in this case an `EnvFilter`) chooses whether to print the log. The most specific filters apply with higher priority.
Let's start with an example: `filter: "warn".to_string()` will only print logs with level `warn` level or greater.
From here, we can change to `filter: "warn,my_crate=trace".to_string()`. Logs will print at level `warn` unless it's in `mycrate`,
which will instead print at `trace` level because `my_crate=trace` is more specific.


## Log levels
Events can be logged at various levels of importance.
Only events at your configured log level and higher will be shown.
```no_run
# use bevy_log::*;
// here is how you write new logs at each "log level" (in "most important" to
// "least important" order)
error!("something failed");
warn!("something bad happened that isn't a failure, but that's worth calling out");
info!("helpful information that is worth printing by default");
debug!("helpful for debugging");
trace!("very noisy");
```
In addition to `format!` style arguments, you can print a variable's debug
value by using syntax like: `trace(?my_value)`.

## Per module logging levels
Modules can have different logging levels using syntax like `crate_name::module_name=debug`.


```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup};
# use bevy_log::*;
App::new()
    .add_plugins(DefaultPlugins.set(LogPlugin {
        filter: "warn,my_crate=trace,my_crate::my_module=debug".to_string(), // Specific filters
        level: Level::TRACE, // Change this to be globally change levels
        ..Default::default()
    }))
    .run();
```
The idea is that instead of deleting logs when they are no longer immediately applicable,
you just disable them. If you do need to log in the future, then you can enable the logs instead of having to rewrite them.

## Further reading

The `tracing` crate has much more functionality than these examples can show.
Much of this configuration can be done with "layers" in the `log` crate.
Check out:
- Using spans to add more fine grained filters to logs
- Adding instruments to capture more function information
- Creating layers to add additional context such as line numbers
# Panics

This plugin should not be added multiple times in the same process. This plugin
sets up global logging configuration for **all** Apps in a given process, and
rerunning the same initialization multiple times will lead to a panic.

# Performance

Filters applied through this plugin are computed at _runtime_, which will
have a non-zero impact on performance.
To achieve maximum performance, consider using
[_compile time_ filters](https://docs.rs/log/#compile-time-filters)
provided by the [`log`](https://crates.io/crates/log) crate.

```toml
# cargo.toml
[dependencies]
log = { version = "0.4", features = ["max_level_debug", "release_max_level_warn"] }
```

**Fields:**
- `filter: String` - Filters logs using the [`EnvFilter`] format
- `level: Level` - Filters out logs that are "less than" the given level.
- `custom_layer: fn(...)` - Optionally add an extra [`Layer`] to the tracing subscriber
- `fmt_layer: fn(...)` - Override the default [`tracing_subscriber::fmt::Layer`] with a custom one.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_log::debug_once

*Declarative Macro*

Call [`debug!`](crate::debug) once per call site.

Useful for logging within systems which are called every frame.

```rust
macro_rules! debug_once {
    ($($arg:tt)+) => { ... };
}
```



## bevy_log::error_once

*Declarative Macro*

Call [`error!`](crate::error) once per call site.

Useful for logging within systems which are called every frame.

```rust
macro_rules! error_once {
    ($($arg:tt)+) => { ... };
}
```



## bevy_log::info_once

*Declarative Macro*

Call [`info!`](crate::info) once per call site.

Useful for logging within systems which are called every frame.

```rust
macro_rules! info_once {
    ($($arg:tt)+) => { ... };
}
```



## Module: prelude

The log prelude.

This includes the most common types in this crate, re-exported for your convenience.



## bevy_log::trace_once

*Declarative Macro*

Call [`trace!`](crate::trace) once per call site.

Useful for logging within systems which are called every frame.

```rust
macro_rules! trace_once {
    ($($arg:tt)+) => { ... };
}
```



## bevy_log::warn_once

*Declarative Macro*

Call [`warn!`](crate::warn) once per call site.

Useful for logging within systems which are called every frame.

```rust
macro_rules! warn_once {
    ($($arg:tt)+) => { ... };
}
```




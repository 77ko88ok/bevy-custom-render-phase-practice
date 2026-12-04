# bevy_log

This crate provides logging functions and configuration for [Bevy](https://bevy.org)
apps, and automatically configures platform specific log handlers (i.e. Wasm or Android).

The macros provided for logging are reexported from [`tracing`](https://docs.rs/tracing),
and behave identically to it.

By default, the [`LogPlugin`] from this crate is included in Bevy's `DefaultPlugins`
and the logging macros can be used out of the box, if used.

For more fine-tuned control over logging behavior, set up the [`LogPlugin`] or
`DefaultPlugins` during app initialization.

## Modules

### [`bevy_log`](bevy_log.md)

*1 constant, 1 module, 1 struct, 2 type aliases, 5 macros*


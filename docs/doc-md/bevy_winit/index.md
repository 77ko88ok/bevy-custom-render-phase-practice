# bevy_winit

`bevy_winit` provides utilities to handle window creation and the eventloop through [`winit`]

Most commonly, the [`WinitPlugin`] is used as part of
[`DefaultPlugins`](https://docs.rs/bevy/latest/bevy/struct.DefaultPlugins.html).
The app's [runner](bevy_app::App::runner) is set by `WinitPlugin` and handles the `winit` [`EventLoop`].
See `winit_runner` for details.

## Modules

### [`bevy_winit`](bevy_winit.md)

*1 constant, 1 enum, 2 modules, 2 type aliases, 4 structs*

### [`accessibility`](accessibility.md)

*1 constant, 4 structs*

### [`converters`](converters.md)

*15 functions*

### [`system`](system.md)

*2 functions*

### [`winit_config`](winit_config.md)

*1 enum, 1 struct*

### [`winit_config::UpdateMode`](winit_config/UpdateMode.md)

*2 functions*

### [`winit_monitors`](winit_monitors.md)

*1 struct*

### [`winit_windows`](winit_windows.md)

*1 struct, 3 functions*


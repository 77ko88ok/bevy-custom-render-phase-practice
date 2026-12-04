**winit > event_loop > EventLoopBuilder**

# Module: event_loop::EventLoopBuilder

## Contents

**Functions**

- [`build`](#build) - Builds a new event loop.

---

## winit::event_loop::EventLoopBuilder::build

*Function*

Builds a new event loop.

***For cross-platform compatibility, the [`EventLoop`] must be created on the main thread,
and only once per application.***

Calling this function will result in display backend initialisation.

## Panics

Attempting to create the event loop off the main thread will panic. This
restriction isn't strictly necessary on all platforms, but is imposed to
eliminate any nasty surprises when porting to platforms that require it.
`EventLoopBuilderExt::any_thread` functions are exposed in the relevant
[`platform`] module if the target platform supports creating an event
loop on any thread.

## Platform-specific

- **Wayland/X11:** to prevent running under `Wayland` or `X11` unset `WAYLAND_DISPLAY` or
  `DISPLAY` respectively when building the event loop.
- **Android:** must be configured with an `AndroidApp` from `android_main()` by calling
  [`.with_android_app(app)`] before calling `.build()`, otherwise it'll panic.

[`platform`]: crate::platform
[`.with_android_app(app)`]: #only-available-on-android

```rust
fn build(self: & mut Self) -> Result<EventLoop<T>, EventLoopError>
```




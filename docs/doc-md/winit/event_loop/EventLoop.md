**winit > event_loop > EventLoop**

# Module: event_loop::EventLoop

## Contents

**Functions**

- [`create_proxy`](#create_proxy) - Creates an [`EventLoopProxy`] that can be used to dispatch user events
- [`new`](#new) - Create the event loop.
- [`run_app`](#run_app) - Run the application with the event loop on the calling thread.
- [`with_user_event`](#with_user_event) - Start building a new event loop, with the given type as the user event

---

## winit::event_loop::EventLoop::create_proxy

*Function*

Creates an [`EventLoopProxy`] that can be used to dispatch user events
to the main event loop, possibly from another thread.

```rust
fn create_proxy(self: &Self) -> EventLoopProxy<T>
```



## winit::event_loop::EventLoop::new

*Function*

Create the event loop.

This is an alias of `EventLoop::builder().build()`.

```rust
fn new() -> Result<EventLoop<()>, EventLoopError>
```



## winit::event_loop::EventLoop::run_app

*Function*

Run the application with the event loop on the calling thread.

See the [`set_control_flow()`] docs on how to change the event loop's behavior.

## Platform-specific

- **iOS:** Will never return to the caller and so values not passed to this function will
  *not* be dropped before the process exits.
- **Web:** Will _act_ as if it never returns to the caller by throwing a Javascript
  exception (that Rust doesn't see) that will also mean that the rest of the function is
  never executed and any values not passed to this function will *not* be dropped.

  Web applications are recommended to use
`EventLoopExtWebSys::spawn()`
  [^1] instead of [`run_app()`] to avoid the need
  for the Javascript exception trick, and to make it clearer that the event loop runs
  asynchronously (via the browser's own, internal, event loop) and doesn't block the
  current thread of execution like it does on other platforms.

  This function won't be available with `target_feature = "exception-handling"`.

[`set_control_flow()`]: ActiveEventLoop::set_control_flow()
[`run_app()`]: Self::run_app()
[^1]: `EventLoopExtWebSys::spawn_app()` is only available on Web.

```rust
fn run_app<A>(self: Self, app: & mut A) -> Result<(), EventLoopError>
```



## winit::event_loop::EventLoop::with_user_event

*Function*

Start building a new event loop, with the given type as the user event
type.

```rust
fn with_user_event() -> EventLoopBuilder<T>
```




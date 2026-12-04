**accesskit_winit > Adapter**

# Module: Adapter

## Contents

**Functions**

- [`with_direct_handlers`](#with_direct_handlers) - Creates a new AccessKit adapter for a winit window. This must be done
- [`with_event_loop_proxy`](#with_event_loop_proxy) - Creates a new AccessKit adapter for a winit window. This must be done
- [`with_mixed_handlers`](#with_mixed_handlers) - Creates a new AccessKit adapter for a winit window. This must be done

---

## accesskit_winit::Adapter::with_direct_handlers

*Function*

Creates a new AccessKit adapter for a winit window. This must be done
before the window is shown for the first time. This means that you must
use [`winit::window::WindowAttributes::with_visible`] to make the window
initially invisible, then create the adapter, then show the window.

Use this if you want to provide your own AccessKit handler callbacks
rather than dispatching requests through the winit event loop. This is
especially useful for the activation handler, because depending on
your application's architecture, implementing the handler directly may
allow you to return an initial tree synchronously, rather than requiring
some platform adapters to use a placeholder tree until you send
the first update. However, remember that each of these handlers may be
called on any thread, depending on the underlying platform adapter.

# Panics

Panics if the window is already visible.

```rust
fn with_direct_handlers<impl 'static + ActivationHandler + Send, impl 'static + ActionHandler + Send, impl 'static + DeactivationHandler + Send>(event_loop: &ActiveEventLoop, window: &Window, activation_handler: impl Trait, action_handler: impl Trait, deactivation_handler: impl Trait) -> Self
```



## accesskit_winit::Adapter::with_event_loop_proxy

*Function*

Creates a new AccessKit adapter for a winit window. This must be done
before the window is shown for the first time. This means that you must
use [`winit::window::WindowAttributes::with_visible`] to make the window
initially invisible, then create the adapter, then show the window.

This constructor uses a winit event loop proxy to deliver AccessKit
events to the main event loop. The primary disadvantage of this approach
is that it's not possible to synchronously return an initial tree
in response to the [`WindowEvent::InitialTreeRequested`] event,
so some platform adapters will have to use a temporary placeholder tree
until you send the first update. For an optimal implementation,
consider using [`Adapter::with_direct_handlers`] or
[`Adapter::with_mixed_handlers`] instead.

# Panics

Panics if the window is already visible.

```rust
fn with_event_loop_proxy<T>(event_loop: &ActiveEventLoop, window: &Window, proxy: EventLoopProxy<T>) -> Self
```



## accesskit_winit::Adapter::with_mixed_handlers

*Function*

Creates a new AccessKit adapter for a winit window. This must be done
before the window is shown for the first time. This means that you must
use [`winit::window::WindowAttributes::with_visible`] to make the window
initially invisible, then create the adapter, then show the window.

This constructor provides a mix of the approaches used by
[`Adapter::with_event_loop_proxy`] and [`Adapter::with_direct_handlers`].
It uses the event loop proxy for the action request and deactivation
events, which can be handled asynchronously with no drawback,
while using a direct, caller-provided activation handler that can
return the initial tree synchronously. Remember that the thread on which
the activation handler is called is platform-dependent.

# Panics

Panics if the window is already visible.

```rust
fn with_mixed_handlers<T, impl 'static + ActivationHandler + Send>(event_loop: &ActiveEventLoop, window: &Window, activation_handler: impl Trait, proxy: EventLoopProxy<T>) -> Self
```




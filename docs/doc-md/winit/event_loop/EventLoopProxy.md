**winit > event_loop > EventLoopProxy**

# Module: event_loop::EventLoopProxy

## Contents

**Functions**

- [`send_event`](#send_event) - Send an event to the [`EventLoop`] from which this proxy was created. This emits a

---

## winit::event_loop::EventLoopProxy::send_event

*Function*

Send an event to the [`EventLoop`] from which this proxy was created. This emits a
`UserEvent(event)` event in the event loop, where `event` is the value passed to this
function.

Returns an `Err` if the associated [`EventLoop`] no longer exists.

[`UserEvent(event)`]: Event::UserEvent

```rust
fn send_event(self: &Self, event: T) -> Result<(), EventLoopClosed<T>>
```




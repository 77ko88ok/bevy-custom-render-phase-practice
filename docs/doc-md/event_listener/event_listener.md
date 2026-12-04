**event_listener**

# Module: event_listener

## Contents

**Macros**

- [`listener`](#listener) - Create a stack-based event listener for an [`Event`].

**Structs**

- [`Event`](#event) - A synchronization primitive for notifying async tasks and threads.
- [`EventListener`](#eventlistener) - A guard waiting for a notification from an [`Event`].

**Traits**

- [`Listener`](#listener) - A handle that is listening to an [`Event`].

---

## event_listener::Event

*Struct*

A synchronization primitive for notifying async tasks and threads.

Listeners can be registered using [`Event::listen()`]. There are two ways to notify listeners:

1. [`Event::notify()`] notifies a number of listeners.
2. [`Event::notify_additional()`] notifies a number of previously unnotified listeners.

If there are no active listeners at the time a notification is sent, it simply gets lost.

There are two ways for a listener to wait for a notification:

1. In an asynchronous manner using `.await`.
2. In a blocking manner by calling [`EventListener::wait()`] on it.

If a notified listener is dropped without receiving a notification, dropping will notify
another active listener. Whether one *additional* listener will be notified depends on what
kind of notification was delivered.

Listeners are registered and notified in the first-in first-out fashion, ensuring fairness.

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Creates a new [`Event`].
- `fn notify_relaxed(self: &Self, n: usize) -> usize` - Notifies a number of active listeners without emitting a `SeqCst` fence.
- `fn notify_additional(self: &Self, n: usize) -> usize` - Notifies a number of active and still unnotified listeners.
- `fn notify_additional_relaxed(self: &Self, n: usize) -> usize` - Notifies a number of active and still unnotified listeners without emitting a `SeqCst`
- `fn with_tag() -> Self` - Creates a new `Event` with a tag type.
- `fn is_notified(self: &Self) -> bool` - Tell whether any listeners are currently notified.
- `fn listen(self: &Self) -> EventListener<T>` - Returns a guard listening for a notification.
- `fn notify<impl IntoNotification<Tag = T>>(self: &Self, notify: impl Trait) -> usize` - Notifies a number of active listeners.
- `fn total_listeners(self: &Self) -> usize` - Get the number of listeners currently listening to this [`Event`].

**Traits:** Sync, Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## event_listener::EventListener

*Struct*

A guard waiting for a notification from an [`Event`].

There are two ways for a listener to wait for a notification:

1. In an asynchronous manner using `.await`.
2. In a blocking manner by calling [`EventListener::wait()`] on it.

If a notified listener is dropped without receiving a notification, dropping will notify
another active listener. Whether one *additional* listener will be notified depends on what
kind of notification was delivered.

See the [`Listener`] trait for the functionality exposed by this type.

This structure allocates the listener on the heap.

**Generic Parameters:**
- T

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Listener**
  - `fn wait(self: Self) -> T`
  - `fn wait_timeout(self: Self, timeout: std::time::Duration) -> Option<T>`
  - `fn wait_deadline(self: Self, deadline: std::time::Instant) -> Option<T>`
  - `fn discard(self: Self) -> bool`
  - `fn listens_to(self: &Self, event: &Event<T>) -> bool`
  - `fn same_event(self: &Self, other: &EventListener<T>) -> bool`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<T>`



## event_listener::Listener

*Trait*

A handle that is listening to an [`Event`].

This trait represents a type waiting for a notification from an [`Event`]. See the
[`EventListener`] type for more documentation on this trait's usage.

**Methods:**

- `wait`: Blocks until a notification is received.
- `wait_timeout`: Blocks until a notification is received or a timeout is reached.
- `wait_deadline`: Blocks until a notification is received or a deadline is reached.
- `discard`: Drops this listener and discards its notification (if any) without notifying another
- `listens_to`: Returns `true` if this listener listens to the given `Event`.
- `same_event`: Returns `true` if both listeners listen to the same `Event`.



## event_listener::listener

*Declarative Macro*

Create a stack-based event listener for an [`Event`].

[`EventListener`] allocates the listener on the heap. While this works for most use cases, in
practice this heap allocation can be expensive for repeated uses. This method allows for
allocating the listener on the stack instead.

There are limitations to using this macro instead of the [`EventListener`] type, however.
Firstly, it is significantly less flexible. The listener is locked to the current stack
frame, meaning that it can't be returned or put into a place where it would go out of
scope. For instance, this will not work:

```compile_fail
use event_listener::{Event, Listener, listener};

fn get_listener(event: &Event) -> impl Listener {
    listener!(event => cant_return_this);
    cant_return_this
}
```

In addition, the types involved in creating this listener are not able to be named. Therefore
it cannot be used in hand-rolled futures or similar structures.

The type created by this macro implements [`Listener`], allowing it to be used in cases where
[`EventListener`] would normally be used.

## Example

To use this macro, replace cases where you would normally use this...

```no_compile
let listener = event.listen();
```

...with this:

```no_compile
listener!(event => listener);
```

Here is the top level example from this crate's documentation, but using [`listener`] instead
of [`EventListener`].

```
# #[cfg(not(target_family = "wasm"))] { // Listener::wait is unavailable on WASM
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use event_listener::{Event, listener, IntoNotification, Listener};

let flag = Arc::new(AtomicBool::new(false));
let event = Arc::new(Event::new());

// Spawn a thread that will set the flag after 1 second.
thread::spawn({
    let flag = flag.clone();
    let event = event.clone();
    move || {
        // Wait for a second.
        thread::sleep(Duration::from_secs(1));

        // Set the flag.
        flag.store(true, Ordering::SeqCst);

        // Notify all listeners that the flag has been set.
        event.notify(usize::MAX);
    }
});

// Wait until the flag is set.
loop {
    // Check the flag.
    if flag.load(Ordering::SeqCst) {
        break;
    }

    // Start listening for events.
    // NEW: Changed to a stack-based listener.
    listener!(event => listener);

    // Check the flag again after creating the listener.
    if flag.load(Ordering::SeqCst) {
        break;
    }

    // Wait for a notification and continue the loop.
    listener.wait();
}
# }
```

```rust
macro_rules! listener {
    ($event:expr => $listener:ident) => { ... };
}
```




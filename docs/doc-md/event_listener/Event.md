**event_listener > Event**

# Module: Event

## Contents

**Functions**

- [`listen`](#listen) - Returns a guard listening for a notification.
- [`notify`](#notify) - Notifies a number of active listeners.
- [`notify_additional`](#notify_additional) - Notifies a number of active and still unnotified listeners.
- [`notify_additional_relaxed`](#notify_additional_relaxed) - Notifies a number of active and still unnotified listeners without emitting a `SeqCst`
- [`notify_relaxed`](#notify_relaxed) - Notifies a number of active listeners without emitting a `SeqCst` fence.

---

## event_listener::Event::listen

*Function*

Returns a guard listening for a notification.

This method emits a `SeqCst` fence after registering a listener. For now, this method
is an alias for calling [`EventListener::new()`], pinning it to the heap, and then
inserting it into a list.

# Examples

```
use event_listener::Event;

let event = Event::new();
let listener = event.listen();
```

# Caveats

The above example is equivalent to this code:

```no_compile
use event_listener::{Event, EventListener};

let event = Event::new();
let mut listener = Box::pin(EventListener::new());
listener.listen(&event);
```

It creates a new listener, pins it to the heap, and inserts it into the linked list
of listeners. While this type of usage is simple, it may be desired to eliminate this
heap allocation. In this case, consider using the [`EventListener::new`] constructor
directly, which allows for greater control over where the [`EventListener`] is
allocated. However, users of this `new` method must be careful to ensure that the
[`EventListener`] is `listen`ing before waiting on it; panics may occur otherwise.

```rust
fn listen(self: &Self) -> EventListener<T>
```



## event_listener::Event::notify

*Function*

Notifies a number of active listeners.

The number is allowed to be zero or exceed the current number of listeners.

The [`Notification`] trait is used to define what kind of notification is delivered.
The default implementation (implemented on `usize`) is a notification that only notifies
*at least* the specified number of listeners.

In certain cases, this function emits a `SeqCst` fence before notifying listeners.

This function returns the number of [`EventListener`]s that were notified by this call.

# Caveats

If the `std` feature is disabled, the notification will be delayed under high contention,
such as when another thread is taking a while to `notify` the event. In this circumstance,
this function will return `0` instead of the number of listeners actually notified. Therefore
if the `std` feature is disabled the return value of this function should not be relied upon
for soundness and should be used only as a hint.

If the `std` feature is enabled, no spurious returns are possible, since the `std`
implementation uses system locking primitives to ensure there is no unavoidable
contention.

# Examples

Use the default notification strategy:

```
use event_listener::Event;

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify(1);

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify(2);
```

Notify without emitting a `SeqCst` fence. This uses the [`relaxed`] notification strategy.
This is equivalent to calling [`Event::notify_relaxed()`].

[`relaxed`]: IntoNotification::relaxed

```
use event_listener::{IntoNotification, Event};
use std::sync::atomic::{self, Ordering};

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify(1.relaxed());

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// We should emit a fence manually when using relaxed notifications.
atomic::fence(Ordering::SeqCst);

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify(2.relaxed());
```

Notify additional listeners. In contrast to [`Event::notify()`], this method will notify `n`
*additional* listeners that were previously unnotified. This uses the [`additional`]
notification strategy. This is equivalent to calling [`Event::notify_additional()`].

[`additional`]: IntoNotification::additional

```
use event_listener::{IntoNotification, Event};

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify(1.additional());

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify(1.additional());
event.notify(1.additional());
```

Notifies with the [`additional`] and [`relaxed`] strategies at the same time. This is
equivalent to calling [`Event::notify_additional_relaxed()`].

```
use event_listener::{IntoNotification, Event};
use std::sync::atomic::{self, Ordering};

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify(1.additional().relaxed());

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// We should emit a fence manually when using relaxed notifications.
atomic::fence(Ordering::SeqCst);

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify(1.additional().relaxed());
event.notify(1.additional().relaxed());
```

```rust
fn notify<impl IntoNotification<Tag = T>>(self: &Self, notify: impl Trait) -> usize
```



## event_listener::Event::notify_additional

*Function*

Notifies a number of active and still unnotified listeners.

The number is allowed to be zero or exceed the current number of listeners.

In contrast to [`Event::notify()`], this method will notify `n` *additional* listeners that
were previously unnotified.

This method emits a `SeqCst` fence before notifying listeners.

This method only works for untagged events. In other cases, it is recommended to instead
use [`Event::notify()`] like so:

```
use event_listener::{IntoNotification, Event};
let event = Event::new();

// Old way:
event.notify_additional(1);

// New way:
event.notify(1.additional());
```

# Examples

```
use event_listener::Event;

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify_additional(1);

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify_additional(1);
event.notify_additional(1);
```

```rust
fn notify_additional(self: &Self, n: usize) -> usize
```



## event_listener::Event::notify_additional_relaxed

*Function*

Notifies a number of active and still unnotified listeners without emitting a `SeqCst`
fence.

The number is allowed to be zero or exceed the current number of listeners.

In contrast to [`Event::notify()`], this method will notify `n` *additional* listeners that
were previously unnotified.

Unlike [`Event::notify_additional()`], this method does not emit a `SeqCst` fence.

This method only works for untagged events. In other cases, it is recommended to instead
use [`Event::notify()`] like so:

```
use event_listener::{IntoNotification, Event};
let event = Event::new();

// Old way:
event.notify_additional_relaxed(1);

// New way:
event.notify(1.additional().relaxed());
```

# Examples

```
use event_listener::Event;
use std::sync::atomic::{self, Ordering};

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify(1);

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// We should emit a fence manually when using relaxed notifications.
atomic::fence(Ordering::SeqCst);

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify_additional_relaxed(1);
event.notify_additional_relaxed(1);
```

```rust
fn notify_additional_relaxed(self: &Self, n: usize) -> usize
```



## event_listener::Event::notify_relaxed

*Function*

Notifies a number of active listeners without emitting a `SeqCst` fence.

The number is allowed to be zero or exceed the current number of listeners.

In contrast to [`Event::notify_additional()`], this method only makes sure *at least* `n`
listeners among the active ones are notified.

Unlike [`Event::notify()`], this method does not emit a `SeqCst` fence.

This method only works for untagged events. In other cases, it is recommended to instead
use [`Event::notify()`] like so:

```
use event_listener::{IntoNotification, Event};
let event = Event::new();

// Old way:
event.notify_relaxed(1);

// New way:
event.notify(1.relaxed());
```

# Examples

```
use event_listener::{Event, IntoNotification};
use std::sync::atomic::{self, Ordering};

let event = Event::new();

// This notification gets lost because there are no listeners.
event.notify_relaxed(1);

let listener1 = event.listen();
let listener2 = event.listen();
let listener3 = event.listen();

// We should emit a fence manually when using relaxed notifications.
atomic::fence(Ordering::SeqCst);

// Notifies two listeners.
//
// Listener queueing is fair, which means `listener1` and `listener2`
// get notified here since they start listening before `listener3`.
event.notify_relaxed(2);
```

```rust
fn notify_relaxed(self: &Self, n: usize) -> usize
```




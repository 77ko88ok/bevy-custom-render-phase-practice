**event_listener > notify**

# Module: notify

## Contents

**Traits**

- [`IntoNotification`](#intonotification) - A value that can be converted into a [`Notification`].
- [`Notification`](#notification) - A notification that can be used to notify an [`Event`].

---

## event_listener::notify::IntoNotification

*Trait*

A value that can be converted into a [`Notification`].

This trait adds onto the [`Notification`] trait by providing combinators that can be applied to all
notification types as well as numeric literals. This transforms what would normally be:

```
use event_listener::Event;

let event = Event::new();

// Note that each use case needs its own function, leading to bloat.
event.notify(1);
event.notify_additional(3);
event.notify_relaxed(5);
event.notify_additional_relaxed(2);
```

into this:

```
use event_listener::{Event, IntoNotification, Listener};

let event = Event::new();

event.notify(1);
event.notify(3.additional());
event.notify(5.relaxed());
event.notify(2.additional().relaxed());
```

This trait is implemented for all types that implement [`Notification`], as well as for non-floating-point
numeric literals (`usize`, `i32`, etc).

This function can be thought of as being analogous to [`std::iter::IntoIterator`], but for [`Notification`].

**Methods:**

- `Tag`: The tag data associated with a notification.
- `Notify`: The notification type.
- `into_notification`: Convert this value into a notification.
- `additional`: Convert this value into an additional notification.
- `relaxed`: Don't emit a fence for this notification.
- `tag`: Use a tag with this notification.
- `tag_with`: Use a function to generate a tag with this notification.



## event_listener::notify::Notification

*Trait*

A notification that can be used to notify an [`Event`].

This type is used by the [`Event::notify()`] function to determine how many listeners to wake up, whether
or not to subtract additional listeners, and other properties. The actual internal data is hidden in a
private trait and is intentionally not exposed. This means that users cannot manually implement the
[`Notification`] trait. However, it also means that changing the underlying trait is not a semver breaking
change.

Users can create types that implement notifications using the combinators on the [`IntoNotification`] type.
Typical construction of a [`Notification`] starts with a numeric literal (like `3usize`) and then optionally
adding combinators.

# Example

```
use event_listener::{Event, IntoNotification, Notification};

fn notify(ev: &Event, notify: impl Notification<Tag = ()>) {
    ev.notify(notify);
}

notify(&Event::new(), 1.additional());
```

[`Event`]: crate::Event




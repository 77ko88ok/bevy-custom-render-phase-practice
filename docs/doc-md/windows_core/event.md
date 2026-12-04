**windows_core > event**

# Module: event

## Contents

**Structs**

- [`Event`](#event) - A type that you can use to declare and implement an event of a specified delegate type.

---

## windows_core::event::Event

*Struct*

A type that you can use to declare and implement an event of a specified delegate type.

The implementation is thread-safe and designed to avoid contention between events being
raised and delegates being added or removed.

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> Self` - Creates a new, empty `Event<T>`.
- `fn add(self: &Self, delegate: &T) -> Result<i64>` - Registers a delegate with the event object.
- `fn remove(self: &Self, token: i64)` - Revokes a delegate's registration from the event object.
- `fn clear(self: &Self)` - Clears the event, removing all delegates.
- `fn call<F>(self: &Self, callback: F)` - Invokes all of the event object's registered delegates with the provided callback.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`




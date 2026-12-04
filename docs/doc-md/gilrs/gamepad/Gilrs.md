**gilrs > gamepad > Gilrs**

# Module: gamepad::Gilrs

## Contents

**Functions**

- [`next_event`](#next_event) - Returns next pending event. If there is no pending event, `None` is

---

## gilrs::gamepad::Gilrs::next_event

*Function*

Returns next pending event. If there is no pending event, `None` is
returned. This function will not block current thread and should be safe
to call in async context. Doesn't block the thread it is run in

```rust
fn next_event(self: & mut Self) -> Option<Event>
```




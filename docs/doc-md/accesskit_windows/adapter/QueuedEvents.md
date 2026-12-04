**accesskit_windows > adapter > QueuedEvents**

# Module: adapter::QueuedEvents

## Contents

**Functions**

- [`raise`](#raise) - Raise all queued events synchronously.

---

## accesskit_windows::adapter::QueuedEvents::raise

*Function*

Raise all queued events synchronously.

The window may receive `WM_GETOBJECT` messages during this call.
This means that any locks required by the `WM_GETOBJECT` handler
must not be held when this method is called.

This method should be called on the thread that owns the window.
It's not clear whether this is a strict requirement of UIA itself,
but based on the known behavior of UIA, MSAA, and some ATs,
it's strongly recommended.

```rust
fn raise(self: Self)
```




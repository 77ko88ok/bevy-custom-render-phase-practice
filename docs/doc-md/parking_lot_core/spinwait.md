**parking_lot_core > spinwait**

# Module: spinwait

## Contents

**Structs**

- [`SpinWait`](#spinwait) - A counter used to perform exponential backoff in spin loops.

---

## parking_lot_core::spinwait::SpinWait

*Struct*

A counter used to perform exponential backoff in spin loops.

**Methods:**

- `fn new() -> Self` - Creates a new `SpinWait`.
- `fn reset(self: & mut Self)` - Resets a `SpinWait` to its initial state.
- `fn spin(self: & mut Self) -> bool` - Spins until the sleep threshold has been reached.
- `fn spin_no_yield(self: & mut Self)` - Spins without yielding the thread to the OS.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`




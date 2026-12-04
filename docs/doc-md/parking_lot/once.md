**parking_lot > once**

# Module: once

## Contents

**Structs**

- [`Once`](#once) - A synchronization primitive which can be used to run a one-time

**Enums**

- [`OnceState`](#oncestate) - Current state of a `Once`.

---

## parking_lot::once::Once

*Struct*

A synchronization primitive which can be used to run a one-time
initialization. Useful for one-time initialization for globals, FFI or
related functionality.

# Differences from the standard library `Once`

- Only requires 1 byte of space, instead of 1 word.
- Not required to be `'static`.
- Relaxed memory barriers in the fast path, which can significantly improve
  performance on some architectures.
- Efficient handling of micro-contention using adaptive spinning.

# Examples

```
use parking_lot::Once;

static START: Once = Once::new();

START.call_once(|| {
    // run initialization here
});
```

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Once` - Creates a new `Once` value.
- `fn state(self: &Self) -> OnceState` - Returns the current state of this `Once`.
- `fn call_once<F>(self: &Self, f: F)` - Performs an initialization routine once and only once. The given closure
- `fn call_once_force<F>(self: &Self, f: F)` - Performs the same function as `call_once` except ignores poisoning.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Once`



## parking_lot::once::OnceState

*Enum*

Current state of a `Once`.

**Variants:**
- `New` - A closure has not been executed yet
- `Poisoned` - A closure was executed but panicked.
- `InProgress` - A thread is currently executing a closure.
- `Done` - A closure has completed successfully.

**Methods:**

- `fn poisoned(self: Self) -> bool` - Returns whether the associated `Once` has been poisoned.
- `fn done(self: Self) -> bool` - Returns whether the associated `Once` has successfully executed a

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`




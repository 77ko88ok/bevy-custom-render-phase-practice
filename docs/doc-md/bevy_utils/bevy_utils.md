**bevy_utils**

# Module: bevy_utils

## Contents

**Modules**

- [`cfg`](#cfg) - Configuration information for this crate.
- [`memory_size`](#memory_size) - Types for representing the size of objects in memory.
- [`prelude`](#prelude) - The utilities prelude.

**Macros**

- [`define_atomic_id`](#define_atomic_id) - Defines a 32-bit id type which guarantees global uniqueness via atomics on a static global.
- [`once`](#once) - Call some expression only once per call site.

**Structs**

- [`OnDrop`](#ondrop) - A type which calls a function when dropped.

---

## bevy_utils::OnDrop

*Struct*

A type which calls a function when dropped.
This can be used to ensure that cleanup code is run even in case of a panic.

Note that this only works for panics that [unwind](https://doc.rust-lang.org/nomicon/unwinding.html)
-- any code within `OnDrop` will be skipped if a panic does not unwind.
In most cases, this will just work.

# Examples

```
# use bevy_utils::OnDrop;
# fn test_panic(do_panic: bool, log: impl FnOnce(&str)) {
// This will print a message when the variable `_catch` gets dropped,
// even if a panic occurs before we reach the end of this scope.
// This is similar to a `try ... catch` block in languages such as C++.
let _catch = OnDrop::new(|| log("Oops, a panic occurred and this function didn't complete!"));

// Some code that may panic...
// ...
# if do_panic { panic!() }

// Make sure the message only gets printed if a panic occurs.
// If we remove this line, then the message will be printed regardless of whether a panic occurs
// -- similar to a `try ... finally` block.
core::mem::forget(_catch);
# }
#
# test_panic(false, |_| unreachable!());
# let mut did_log = false;
# std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
#   test_panic(true, |_| did_log = true);
# }));
# assert!(did_log);
```

**Generic Parameters:**
- F

**Methods:**

- `fn new(callback: F) -> Self` - Returns an object that will invoke the specified callback when dropped.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## Module: cfg

Configuration information for this crate.



## bevy_utils::define_atomic_id

*Declarative Macro*

Defines a 32-bit id type which guarantees global uniqueness via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

```rust
macro_rules! define_atomic_id {
    ($atomic_id_type:ident) => { ... };
}
```



## Module: memory_size

Types for representing the size of objects in memory.



## bevy_utils::once

*Declarative Macro*

Call some expression only once per call site.

```rust
macro_rules! once {
    ($expression:expr) => { ... };
}
```



## Module: prelude

The utilities prelude.

This includes the most common types in this crate, re-exported for your convenience.




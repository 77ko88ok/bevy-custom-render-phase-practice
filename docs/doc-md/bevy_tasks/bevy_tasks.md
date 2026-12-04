**bevy_tasks**

# Module: bevy_tasks

## Contents

**Modules**

- [`cfg`](#cfg) - Configuration information for this crate.
- [`futures`](#futures) - Utilities for working with [`Future`]s.
- [`prelude`](#prelude) - The tasks prelude.

**Functions**

- [`available_parallelism`](#available_parallelism) - Gets the logical CPU core count available to the current process.

**Traits**

- [`ConditionalSend`](#conditionalsend) - Use [`ConditionalSend`] to mark an optional Send trait bound. Useful as on certain platforms (eg. Wasm),
- [`ConditionalSendFuture`](#conditionalsendfuture) - Use [`ConditionalSendFuture`] for a future with an optional Send trait bound, as on certain platforms (eg. Wasm),

**Type Aliases**

- [`BoxedFuture`](#boxedfuture) - An owned and dynamically typed Future used when you can't statically type your result or need to add some indirection.

---

## bevy_tasks::BoxedFuture

*Type Alias*: `core::pin::Pin<alloc::boxed::Box<dyn ConditionalSendFuture>>`

An owned and dynamically typed Future used when you can't statically type your result or need to add some indirection.



## bevy_tasks::ConditionalSend

*Trait*

Use [`ConditionalSend`] to mark an optional Send trait bound. Useful as on certain platforms (eg. Wasm),
futures aren't Send.



## bevy_tasks::ConditionalSendFuture

*Trait*

Use [`ConditionalSendFuture`] for a future with an optional Send trait bound, as on certain platforms (eg. Wasm),
futures aren't Send.



## bevy_tasks::available_parallelism

*Function*

Gets the logical CPU core count available to the current process.

This is identical to `std::thread::available_parallelism`, except
it will return a default value of 1 if it internally errors out.

This will always return at least 1.

```rust
fn available_parallelism() -> usize
```



## Module: cfg

Configuration information for this crate.



## Module: futures

Utilities for working with [`Future`]s.



## Module: prelude

The tasks prelude.

This includes the most common types in this crate, re-exported for your convenience.




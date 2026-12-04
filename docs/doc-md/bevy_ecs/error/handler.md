**bevy_ecs > error > handler**

# Module: error::handler

## Contents

**Structs**

- [`FallbackErrorHandler`](#fallbackerrorhandler) - Fallback error handler to call when an error is not handled otherwise.

**Enums**

- [`ErrorContext`](#errorcontext) - Context for a [`BevyError`] to aid in debugging.

**Functions**

- [`debug`](#debug) - Error handler that logs the system error at the `debug` level.
- [`error`](#error) - Error handler that logs the system error at the `error` level.
- [`ignore`](#ignore) - Error handler that ignores the system error.
- [`info`](#info) - Error handler that logs the system error at the `info` level.
- [`match_severity`](#match_severity) - Error handler that defers to an error's [`Severity`].
- [`panic`](#panic) - Error handler that panics with the system error. If panics are passed as errors
- [`trace`](#trace) - Error handler that logs the system error at the `trace` level.
- [`warn`](#warn) - Error handler that logs the system error at the `warn` level.

**Type Aliases**

- [`ErrorHandler`](#errorhandler) - Defines how Bevy reacts to errors.

---

## bevy_ecs::error::handler::ErrorContext

*Enum*

Context for a [`BevyError`] to aid in debugging.

**Variants:**
- `System{ name: bevy_utils::prelude::DebugName, last_run: crate::change_detection::Tick }` - The error occurred in a system.
- `RunCondition{ name: bevy_utils::prelude::DebugName, last_run: crate::change_detection::Tick, system: bevy_utils::prelude::DebugName, on_set: bool }` - The error occurred in a run condition.
- `Command{ name: bevy_utils::prelude::DebugName }` - The error occurred in a command.
- `Observer{ name: bevy_utils::prelude::DebugName, last_run: crate::change_detection::Tick }` - The error occurred in an observer.

**Methods:**

- `fn name(self: &Self) -> DebugName` - The name of the ECS construct that failed.
- `fn kind(self: &Self) -> &str` - A string representation of the kind of ECS construct that failed.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::error::handler::ErrorHandler

*Type Alias*: `fn(...)`

Defines how Bevy reacts to errors.



## bevy_ecs::error::handler::FallbackErrorHandler

*Struct*

Fallback error handler to call when an error is not handled otherwise.
Defaults to [`match_severity()`].

Called both for explicitly returned errors, and when a panic occurs.

When updated while a [`Schedule`] is running, it doesn't take effect for
that schedule until it's completed.

[`Schedule`]: crate::schedule::Schedule

**Tuple Struct**: `(ErrorHandler)`

**Traits:** Resource, Copy

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::error::handler::debug

*Function*

Error handler that logs the system error at the `debug` level.

```rust
fn debug(error: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::error

*Function*

Error handler that logs the system error at the `error` level.

```rust
fn error(error: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::ignore

*Function*

Error handler that ignores the system error.

```rust
fn ignore(_: crate::error::BevyError, _: ErrorContext)
```



## bevy_ecs::error::handler::info

*Function*

Error handler that logs the system error at the `info` level.

```rust
fn info(error: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::match_severity

*Function*

Error handler that defers to an error's [`Severity`].

```rust
fn match_severity(err: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::panic

*Function*

Error handler that panics with the system error. If panics are passed as errors
these will be resumed.

```rust
fn panic(error: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::trace

*Function*

Error handler that logs the system error at the `trace` level.

```rust
fn trace(error: crate::error::BevyError, ctx: ErrorContext)
```



## bevy_ecs::error::handler::warn

*Function*

Error handler that logs the system error at the `warn` level.

```rust
fn warn(error: crate::error::BevyError, ctx: ErrorContext)
```




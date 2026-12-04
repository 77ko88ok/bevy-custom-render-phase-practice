**bevy_ecs > error > bevy_error**

# Module: error::bevy_error

## Contents

**Structs**

- [`BevyError`](#bevyerror) - The built in "universal" Bevy error type. This has a blanket [`From`] impl for any type that implements Rust's [`Error`],

**Enums**

- [`Severity`](#severity) - Indicates how severe a [`BevyError`] is.

**Functions**

- [`bevy_error_panic_hook`](#bevy_error_panic_hook) - When called, this will skip the currently configured panic hook when a [`BevyError`] backtrace has already been printed.

**Traits**

- [`ContextExt`](#contextext) - Extension methods for adding additional context messages to a [`BevyError`]
- [`ResultSeverityExt`](#resultseverityext) - Extension methods for annotating errors with a [`Severity`].

---

## bevy_ecs::error::bevy_error::BevyError

*Struct*

The built in "universal" Bevy error type. This has a blanket [`From`] impl for any type that implements Rust's [`Error`],
meaning it can be used as a "catch all" error.

# Severity

Each [`BevyError`] carries a [`Severity`] value that indicates how serious the error is.
While the levels within [`Severity`] correspond to traditional logging levels,
these levels are fundamentally advisory metadata.
The fallback error handler ultimately has discretion to respond to each of these errors
according to its configuration.
The error handler ultimately has discretion to respond to each of these errors according to its configuration.
You can change the behavior of the fallback handler by modifying the [`FallbackErrorHandler`] resource.

By default, errors without an assigned severity use [`Severity::Panic`], and will cause your application to panic.
You can change the severity of an error by using [`with_severity`], or [`map_severity`] on any [`Result`] type.

[`FallbackErrorHandler`]: crate::error::handler::FallbackErrorHandler
[`with_severity`]: ResultSeverityExt::with_severity
[`map_severity`]: ResultSeverityExt::map_severity

# Backtraces

When used with the `backtrace` Cargo feature, it can capture a backtrace when the error is constructed (generally in the [`From`] impl).

To enable backtrace capture on supported platforms,
set the `RUST_BACKTRACE` environment variable.
See [`Backtrace::capture`] for details.

When the error is printed, the backtrace will be displayed.
By default, the backtrace will be trimmed down to filter out noise.
To see the full backtrace, set the `BEVY_BACKTRACE=full` environment variable.

[`Backtrace::capture`]: https://doc.rust-lang.org/std/backtrace/struct.Backtrace.html#method.capture

# Context

You can attach a context message to a [`Result`] or [`Option`] value to turn it into
a [`Result`] with a [`BevyError`] using [`context`] or [`with_context`].
The resulting error will have the message passed to [`context`] added to it.

[`context`]: ContextExt::context
[`with_context`]: ContextExt::with_context

# Usage

```
# use bevy_ecs::prelude::*;

fn fallible_system() -> Result<(), BevyError> {
    // This will result in Rust's built-in ParseIntError, which will automatically
    // be converted into a BevyError with an additional message.
    let parsed: usize = "I am not a number".parse().context("failed to parse number")?;
    Ok(())
}
```

**Methods:**

- `fn new<E>(severity: Severity, error: E) -> Self` - Constructs a new [`BevyError`] with the given [`Severity`].
- `fn new_with_backtrace<E>(severity: Severity, error: E, backtrace: std::backtrace::Backtrace) -> Self` - Constructs a new [`BevyError`] with the given [`Severity`].
- `fn ignore<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Ignore`] severity.
- `fn trace<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Trace`] severity.
- `fn debug<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Debug`] severity.
- `fn info<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Info`] severity.
- `fn warning<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Warning`] severity.
- `fn error<E>(error: E) -> Self` - Creates a new [`BevyError`] with the [`Severity::Error`] severity.
- `fn panic<E>(error: E, payload: Box<dyn Any>) -> Self` - Creates a new [`BevyError`] with the [`Severity::Panic`] severity.
- `fn is<E>(self: &Self) -> bool` - Checks if the internal error is of the given type.
- `fn downcast_ref<E>(self: &Self) -> Option<&E>` - Attempts to downcast the internal error to the given type.
- `fn severity(self: &Self) -> Severity` - Returns the severity of this error.
- `fn with_severity(self: Self, severity: Severity) -> Self` - Returns this error with its severity overridden.
- `fn with_payload(self: Self, payload: Box<dyn Any>) -> Self` - Adds a panic payload to the error.
- `fn take_payload(self: & mut Self) -> Option<Box<dyn Any>>` - Use in an error handler to take the payload and use it to resume unwinding or

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(error: E) -> Self`



## bevy_ecs::error::bevy_error::ContextExt

*Trait*

Extension methods for adding additional context messages to a [`BevyError`]

**Methods:**

- `context`: Annotate the error with a context message.
- `with_context`: Annotate the error with a context message from a closure



## bevy_ecs::error::bevy_error::ResultSeverityExt

*Trait*

Extension methods for annotating errors with a [`Severity`].

**Methods:**

- `with_severity`: Overrides the [`Severity`] of the error if this result is `Err`.
- `map_severity`: Overrides the [`Severity`] of the error if this result is `Err`.
- `ignore`: Overrides the severity of the error with [`Severity::Ignore`]. See [`Result::with_severity`]
- `trace`: Overrides the severity of the error with [`Severity::Trace`]. See [`Result::with_severity`]
- `info`: Overrides the severity of the error with [`Severity::Info`]. See [`Result::with_severity`]
- `warn`: Overrides the severity of the error with [`Severity::Warning`]. See [`Result::with_severity`]
- `error`: Overrides the severity of the error with [`Severity::Error`]. See [`Result::with_severity`]
- `panic`: Overrides the severity of the error with [`Severity::Panic`]. See [`Result::with_severity`]



## bevy_ecs::error::bevy_error::Severity

*Enum*

Indicates how severe a [`BevyError`] is.

These levels correspond to traditional logging levels,
but the severity is advisory metadata used by error handlers to decide how to react (for example: ignore, log, or panic).

To change the behavior of unhandled errors returned from systems,
you can modify the [fallback error handler], and read the [`Severity`] stored inside of each [`BevyError`].

You can change the severity of an error (including assigning an error severity) to an ordinary result
by calling [`with_severity`] or [`map_severity`].

[`with_severity`]: ResultSeverityExt::with_severity
[`map_severity`]: ResultSeverityExt::map_severity
[fallback error handler]: crate::error::handler::FallbackErrorHandler

**Variants:**
- `Ignore` - The error can be safely ignored, and can be completely discarded.
- `Trace` - The error can be ignored, unless verbose debugging is required.
- `Debug` - The error can be safely ignored, but may need to be surfaced during debugging.
- `Info` - Nothing has gone wrong, but the error is useful to the user and should be reported.
- `Warning` - Something unexpected but recoverable happened.
- `Error` - A real error occurred, but the program may continue.
- `Panic` - A fatal error; the program cannot continue.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_ecs::error::bevy_error::bevy_error_panic_hook

*Function*

When called, this will skip the currently configured panic hook when a [`BevyError`] backtrace has already been printed.

```rust
fn bevy_error_panic_hook<impl Fn(&std::panic::PanicHookInfo)>(current_hook: impl Trait) -> impl Trait
```




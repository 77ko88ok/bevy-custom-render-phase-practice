**tracing_core > dispatcher**

# Module: dispatcher

## Contents

**Structs**

- [`DefaultGuard`](#defaultguard) - A guard that resets the current default dispatcher to the prior
- [`Dispatch`](#dispatch) - `Dispatch` trace data to a [`Subscriber`].
- [`SetGlobalDefaultError`](#setglobaldefaulterror) - Returned if setting the global dispatcher fails.
- [`WeakDispatch`](#weakdispatch) - `WeakDispatch` is a version of [`Dispatch`] that holds a non-owning reference

**Functions**

- [`get_default`](#get_default) - Executes a closure with a reference to this thread's current [dispatcher].
- [`set_default`](#set_default) - Sets the dispatch as the default dispatch for the duration of the lifetime
- [`set_global_default`](#set_global_default) - Sets this dispatch as the global default for the duration of the entire program.
- [`with_default`](#with_default) - Sets this dispatch as the default for the duration of a closure.

---

## tracing_core::dispatcher::DefaultGuard

*Struct*

A guard that resets the current default dispatcher to the prior
default dispatcher when dropped.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## tracing_core::dispatcher::Dispatch

*Struct*

`Dispatch` trace data to a [`Subscriber`].

**Methods:**

- `fn none() -> Self` - Returns a new `Dispatch` that discards events and spans.
- `fn new<S>(subscriber: S) -> Self` - Returns a `Dispatch` that forwards to the given [`Subscriber`].
- `fn downgrade(self: &Self) -> WeakDispatch` - Creates a [`WeakDispatch`] from this `Dispatch`.
- `fn register_callsite(self: &Self, metadata: &'static Metadata<'static>) -> subscriber::Interest` - Registers a new callsite with this subscriber, returning whether or not
- `fn new_span(self: &Self, span: &span::Attributes) -> span::Id` - Record the construction of a new span, returning a new [ID] for the
- `fn record(self: &Self, span: &span::Id, values: &span::Record)` - Record a set of values on a span.
- `fn record_follows_from(self: &Self, span: &span::Id, follows: &span::Id)` - Adds an indication that `span` follows from the span with the id
- `fn enabled(self: &Self, metadata: &Metadata) -> bool` - Returns true if a span with the specified [metadata] would be
- `fn event(self: &Self, event: &Event)` - Records that an [`Event`] has occurred.
- `fn enter(self: &Self, span: &span::Id)` - Records that a span has been can_enter.
- `fn exit(self: &Self, span: &span::Id)` - Records that a span has been exited.
- `fn clone_span(self: &Self, id: &span::Id) -> span::Id` - Notifies the subscriber that a [span ID] has been cloned.
- `fn drop_span(self: &Self, id: span::Id)` - Notifies the subscriber that a [span ID] has been dropped.
- `fn try_close(self: &Self, id: span::Id) -> bool` - Notifies the subscriber that a [span ID] has been dropped, and returns
- `fn current_span(self: &Self) -> span::Current` - Returns a type representing this subscriber's view of the current span.
- `fn is<T>(self: &Self) -> bool` - Returns `true` if this `Dispatch` forwards to a `Subscriber` of type
- `fn downcast_ref<T>(self: &Self) -> Option<&T>` - Returns some reference to the `Subscriber` this `Dispatch` forwards to

**Trait Implementations:**

- **Default**
  - `fn default() -> Self` - Returns the current default dispatcher
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(subscriber: S) -> Self`



## tracing_core::dispatcher::SetGlobalDefaultError

*Struct*

Returned if setting the global dispatcher fails.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::dispatcher::WeakDispatch

*Struct*

`WeakDispatch` is a version of [`Dispatch`] that holds a non-owning reference
to a [`Subscriber`].

The `Subscriber` may be accessed by calling [`WeakDispatch::upgrade`],
which returns an `Option<Dispatch>`. If all [`Dispatch`] clones that point
at the `Subscriber` have been dropped, [`WeakDispatch::upgrade`] will return
`None`. Otherwise, it will return `Some(Dispatch)`.

A `WeakDispatch` may be created from a [`Dispatch`] by calling the
[`Dispatch::downgrade`] method. The primary use for creating a
[`WeakDispatch`] is to allow a Subscriber` to hold a cyclical reference to
itself without creating a memory leak. See [here] for details.

This type is analogous to the [`std::sync::Weak`] type, but for a
[`Dispatch`] rather than an [`Arc`].

[`Arc`]: std::sync::Arc
[here]: Subscriber#avoiding-memory-leaks

**Methods:**

- `fn upgrade(self: &Self) -> Option<Dispatch>` - Attempts to upgrade this `WeakDispatch` to a [`Dispatch`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::dispatcher::get_default

*Function*

Executes a closure with a reference to this thread's current [dispatcher].

Note that calls to `get_default` should not be nested; if this function is
called while inside of another `get_default`, that closure will be provided
with `Dispatch::none` rather than the previously set dispatcher.

[dispatcher]: super::dispatcher::Dispatch

```rust
fn get_default<T, F>(f: F) -> T
```



## tracing_core::dispatcher::set_default

*Function*

Sets the dispatch as the default dispatch for the duration of the lifetime
of the returned DefaultGuard

<pre class="ignore" style="white-space:normal;font:inherit;">
    <strong>Note</strong>: This function required the Rust standard library.
    <code>no_std</code> users should use <a href="fn.set_global_default.html">
    <code>set_global_default</code></a> instead.
</pre>

[`set_global_default`]: set_global_default

```rust
fn set_default(dispatcher: &Dispatch) -> DefaultGuard
```



## tracing_core::dispatcher::set_global_default

*Function*

Sets this dispatch as the global default for the duration of the entire program.
Will be used as a fallback if no thread-local dispatch has been set in a thread
(using `with_default`.)

Can only be set once; subsequent attempts to set the global default will fail.
Returns `Err` if the global default has already been set.

<div class="example-wrap" style="display:inline-block"><pre class="compile_fail" style="white-space:normal;font:inherit;">
    <strong>Warning</strong>: In general, libraries should <em>not</em> call
    <code>set_global_default()</code>! Doing so will cause conflicts when
    executables that depend on the library try to set the default later.
</pre></div>

[span]: super::span
[`Subscriber`]: super::subscriber::Subscriber
[`Event`]: super::event::Event

```rust
fn set_global_default(dispatcher: Dispatch) -> Result<(), SetGlobalDefaultError>
```



## tracing_core::dispatcher::with_default

*Function*

Sets this dispatch as the default for the duration of a closure.

The default dispatcher is used when creating a new [span] or
[`Event`].

<pre class="ignore" style="white-space:normal;font:inherit;">
    <strong>Note</strong>: This function required the Rust standard library.
    <code>no_std</code> users should use <a href="fn.set_global_default.html">
    <code>set_global_default</code></a> instead.
</pre>

[span]: super::span
[`Subscriber`]: super::subscriber::Subscriber
[`Event`]: super::event::Event

```rust
fn with_default<T, impl FnOnce() -> T>(dispatcher: &Dispatch, f: impl Trait) -> T
```




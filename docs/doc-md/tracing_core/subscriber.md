**tracing_core > subscriber**

# Module: subscriber

## Contents

**Structs**

- [`Interest`](#interest) - Indicates a [`Subscriber`]'s interest in a particular callsite.
- [`NoSubscriber`](#nosubscriber) - A no-op [`Subscriber`].

**Traits**

- [`Subscriber`](#subscriber) - Trait representing the functions required to collect trace data.

---

## tracing_core::subscriber::Interest

*Struct*

Indicates a [`Subscriber`]'s interest in a particular callsite.

`Subscriber`s return an `Interest` from their [`register_callsite`] methods
in order to determine whether that span should be enabled or disabled.

[`Subscriber`]: super::Subscriber
[`register_callsite`]: super::Subscriber::register_callsite

**Tuple Struct**: `()`

**Methods:**

- `fn never() -> Self` - Returns an `Interest` indicating that the subscriber is never interested
- `fn sometimes() -> Self` - Returns an `Interest` indicating the subscriber is sometimes interested
- `fn always() -> Self` - Returns an `Interest` indicating the subscriber is always interested in
- `fn is_never(self: &Self) -> bool` - Returns `true` if the subscriber is never interested in being notified
- `fn is_sometimes(self: &Self) -> bool` - Returns `true` if the subscriber is sometimes interested in being notified
- `fn is_always(self: &Self) -> bool` - Returns `true` if the subscriber is always interested in being notified

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## tracing_core::subscriber::NoSubscriber

*Struct*

A no-op [`Subscriber`].

[`NoSubscriber`] implements the [`Subscriber`] trait by never being enabled,
never being interested in any callsite, and dropping all spans and events.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Returns a new `NoSubscriber`.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Subscriber**
  - `fn register_callsite(self: &Self, _: &'static Metadata<'static>) -> Interest`
  - `fn new_span(self: &Self, _: &span::Attributes) -> span::Id`
  - `fn event(self: &Self, _event: &Event)`
  - `fn record(self: &Self, _span: &span::Id, _values: &span::Record)`
  - `fn record_follows_from(self: &Self, _span: &span::Id, _follows: &span::Id)`
  - `fn enabled(self: &Self, _metadata: &Metadata) -> bool`
  - `fn enter(self: &Self, _span: &span::Id)`
  - `fn exit(self: &Self, _span: &span::Id)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## tracing_core::subscriber::Subscriber

*Trait*

Trait representing the functions required to collect trace data.

Crates that provide implementations of methods for collecting or recording
trace data should implement the `Subscriber` interface. This trait is
intended to represent fundamental primitives for collecting trace events and
spans — other libraries may offer utility functions and types to make
subscriber implementations more modular or improve the ergonomics of writing
subscribers.

A subscriber is responsible for the following:
- Registering new spans as they are created, and providing them with span
  IDs. Implicitly, this means the subscriber may determine the strategy for
  determining span equality.
- Recording the attachment of field values and follows-from annotations to
  spans.
- Filtering spans and events, and determining when those filters must be
  invalidated.
- Observing spans as they are entered, exited, and closed, and events as
  they occur.

When a span is entered or exited, the subscriber is provided only with the
[ID] with which it tagged that span when it was created. This means
that it is up to the subscriber to determine whether and how span _data_ —
the fields and metadata describing the span — should be stored. The
[`new_span`] function is called when a new span is created, and at that
point, the subscriber _may_ choose to store the associated data if it will
be referenced again. However, if the data has already been recorded and will
not be needed by the implementations of `enter` and `exit`, the subscriber
may freely discard that data without allocating space to store it.

## Overriding default impls

Some trait methods on `Subscriber` have default implementations, either in
order to reduce the surface area of implementing `Subscriber`, or for
backward-compatibility reasons. However, many subscribers will likely want
to override these default implementations.

The following methods are likely of interest:

- [`register_callsite`] is called once for each callsite from which a span
  event may originate, and returns an [`Interest`] value describing whether or
  not the subscriber wishes to see events or spans from that callsite. By
  default, it calls [`enabled`], and returns `Interest::always()` if
  `enabled` returns true, or `Interest::never()` if enabled returns false.
  However, if the subscriber's interest can change dynamically at runtime,
  it may want to override this function to return `Interest::sometimes()`.
  Additionally, subscribers which wish to perform a behaviour once for each
  callsite, such as allocating storage for data related to that callsite,
  can perform it in `register_callsite`.

  See also the [documentation on the callsite registry][cs-reg] for details
  on [`register_callsite`].

- [`event_enabled`] is called once before every call to the [`event`]
  method. This can be used to implement filtering on events once their field
  values are known, but before any processing is done in the `event` method.
- [`clone_span`] is called every time a span ID is cloned, and [`try_close`]
  is called when a span ID is dropped. By default, these functions do
  nothing. However, they can be used to implement reference counting for
  spans, allowing subscribers to free storage for span data and to determine
  when a span has _closed_ permanently (rather than being exited).
  Subscribers which store per-span data or which need to track span closures
  should override these functions together.

[ID]: super::span::Id
[`new_span`]: Subscriber::new_span
[`register_callsite`]: Subscriber::register_callsite
[`enabled`]: Subscriber::enabled
[`clone_span`]: Subscriber::clone_span
[`try_close`]: Subscriber::try_close
[cs-reg]: crate::callsite#registering-callsites
[`event`]: Subscriber::event
[`event_enabled`]: Subscriber::event_enabled

**Methods:**

- `on_register_dispatch`: Invoked when this subscriber becomes a [`Dispatch`].
- `register_callsite`: Registers a new [callsite] with this subscriber, returning whether or not
- `enabled`: Returns true if a span or event with the specified [metadata] would be
- `max_level_hint`: Returns the highest [verbosity level][level] that this `Subscriber` will
- `new_span`: Visit the construction of a new span, returning a new [span ID] for the
- `record`: Record a set of values on a span.
- `record_follows_from`: Adds an indication that `span` follows from the span with the id
- `event_enabled`: Determine if an [`Event`] should be recorded.
- `event`: Records that an [`Event`] has occurred.
- `enter`: Records that a span has been entered.
- `exit`: Records that a span has been exited.
- `clone_span`: Notifies the subscriber that a [span ID] has been cloned.
- `drop_span`: **This method is deprecated.**
- `try_close`: Notifies the subscriber that a [span ID] has been dropped, and returns
- `current_span`: Returns a type representing this subscriber's view of the current span.
- `downcast_raw`: If `self` is the same type as the provided `TypeId`, returns an untyped




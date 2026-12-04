**tracing_core > event**

# Module: event

## Contents

**Structs**

- [`Event`](#event) - `Event`s represent single points in time where something occurred during the

---

## tracing_core::event::Event

*Struct*

`Event`s represent single points in time where something occurred during the
execution of a program.

An `Event` can be compared to a log record in unstructured logging, but with
two key differences:
- `Event`s exist _within the context of a [span]_. Unlike log lines, they
  may be located within the trace tree, allowing visibility into the
  _temporal_ context in which the event occurred, as well as the source
  code location.
- Like spans, `Event`s have structured key-value data known as _[fields]_,
  which may include textual message. In general, a majority of the data
  associated with an event should be in the event's fields rather than in
  the textual message, as the fields are more structured.

[span]: super::span
[fields]: super::field

**Generic Parameters:**
- 'a

**Methods:**

- `fn dispatch(metadata: &'static Metadata<'static>, fields: &'a field::ValueSet)` - Constructs a new `Event` with the specified metadata and set of values,
- `fn new(metadata: &'static Metadata<'static>, fields: &'a field::ValueSet<'a>) -> Self` - Returns a new `Event` in the current span, with the specified metadata
- `fn new_child_of<impl Into<Option<Id>>>(parent: impl Trait, metadata: &'static Metadata<'static>, fields: &'a field::ValueSet<'a>) -> Self` - Returns a new `Event` as a child of the specified span, with the
- `fn child_of<impl Into<Option<Id>>>(parent: impl Trait, metadata: &'static Metadata<'static>, fields: &'a field::ValueSet)` - Constructs a new `Event` with the specified metadata and set of values,
- `fn record(self: &Self, visitor: & mut dyn field::Visit)` - Visits all the fields on this `Event` with the specified [visitor].
- `fn fields(self: &Self) -> field::Iter` - Returns an iterator over the set of values on this `Event`.
- `fn metadata(self: &Self) -> &'static Metadata<'static>` - Returns [metadata] describing this `Event`.
- `fn is_root(self: &Self) -> bool` - Returns true if the new event should be a root.
- `fn is_contextual(self: &Self) -> bool` - Returns true if the new event's parent should be determined based on the
- `fn parent(self: &Self) -> Option<&Id>` - Returns the new event's explicitly-specified parent, if there is one.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




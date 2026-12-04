**tracing_core > event > Event**

# Module: event::Event

## Contents

**Functions**

- [`dispatch`](#dispatch) - Constructs a new `Event` with the specified metadata and set of values,
- [`record`](#record) - Visits all the fields on this `Event` with the specified [visitor].

---

## tracing_core::event::Event::dispatch

*Function*

Constructs a new `Event` with the specified metadata and set of values,
and observes it with the current subscriber.

```rust
fn dispatch(metadata: &'static Metadata<'static>, fields: &'a field::ValueSet)
```



## tracing_core::event::Event::record

*Function*

Visits all the fields on this `Event` with the specified [visitor].

[visitor]: super::field::Visit

```rust
fn record(self: &Self, visitor: & mut dyn field::Visit)
```




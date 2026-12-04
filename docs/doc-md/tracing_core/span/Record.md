**tracing_core > span > Record**

# Module: span::Record

## Contents

**Functions**

- [`record`](#record) - Records all the fields in this `Record` with the provided [Visitor].

---

## tracing_core::span::Record::record

*Function*

Records all the fields in this `Record` with the provided [Visitor].

[visitor]: super::field::Visit

```rust
fn record(self: &Self, visitor: & mut dyn field::Visit)
```




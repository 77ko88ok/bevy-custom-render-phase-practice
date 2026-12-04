**tracing_core > span > Attributes**

# Module: span::Attributes

## Contents

**Functions**

- [`record`](#record) - Records all the fields in this set of `Attributes` with the provided

---

## tracing_core::span::Attributes::record

*Function*

Records all the fields in this set of `Attributes` with the provided
[Visitor].

[visitor]: super::field::Visit

```rust
fn record(self: &Self, visitor: & mut dyn field::Visit)
```




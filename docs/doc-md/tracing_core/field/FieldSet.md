**tracing_core > field > FieldSet**

# Module: field::FieldSet

## Contents

**Functions**

- [`new`](#new) - Constructs a new `FieldSet` with the given array of field names and callsite.

---

## tracing_core::field::FieldSet::new

*Function*

Constructs a new `FieldSet` with the given array of field names and callsite.

```rust
fn new(names: &'static [&'static str], callsite: callsite::Identifier) -> Self
```




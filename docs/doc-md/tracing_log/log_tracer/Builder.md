**tracing_log > log_tracer > Builder**

# Module: log_tracer::Builder

## Contents

**Functions**

- [`ignore_crate`](#ignore_crate) - Configures the `LogTracer` to ignore all log records whose target

---

## tracing_log::log_tracer::Builder::ignore_crate

*Function*

Configures the `LogTracer` to ignore all log records whose target
starts with the given string.

This should be used when a crate enables the `tracing/log` feature to
emit log records for tracing events. Otherwise, those events will be
recorded twice.

```rust
fn ignore_crate<impl Into<String>>(self: Self, name: impl Trait) -> Self
```




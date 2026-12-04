**tracing_log**

# Module: tracing_log

## Contents

**Modules**

- [`log_tracer`](#log_tracer) - An adapter for converting [`log`] records into `tracing` `Event`s.

**Functions**

- [`format_trace`](#format_trace) - Format a log record as a trace event in the current span.

**Traits**

- [`AsLog`](#aslog) - Trait implemented for `tracing` types that can be converted to a `log`
- [`AsTrace`](#astrace) - Trait implemented for `log` types that can be converted to a `tracing`
- [`NormalizeEvent`](#normalizeevent) - Extends log `Event`s to provide complete `Metadata`.

---

## tracing_log::AsLog

*Trait*

Trait implemented for `tracing` types that can be converted to a `log`
equivalent.

**Methods:**

- `Log`: The `log` type that this type can be converted into.
- `as_log`: Returns the `log` equivalent of `self`.



## tracing_log::AsTrace

*Trait*

Trait implemented for `log` types that can be converted to a `tracing`
equivalent.

**Methods:**

- `Trace`: The `tracing` type that this type can be converted into.
- `as_trace`: Returns the `tracing` equivalent of `self`.



## tracing_log::NormalizeEvent

*Trait*

Extends log `Event`s to provide complete `Metadata`.

In `tracing-log`, an `Event` produced by a log (through [`AsTrace`]) has an hard coded
"log" target and no `file`, `line`, or `module_path` attributes. This happens because `Event`
requires its `Metadata` to be `'static`, while [`log::Record`]s provide them with a generic
lifetime.

However, these values are stored in the `Event`'s fields and
the [`normalized_metadata`] method allows to build a new `Metadata`
that only lives as long as its source `Event`, but provides complete
data.

It can typically be used by `Subscriber`s when processing an `Event`,
to allow accessing its complete metadata in a consistent way,
regardless of the source of its source.

[`normalized_metadata`]: NormalizeEvent#normalized_metadata

**Methods:**

- `normalized_metadata`: If this `Event` comes from a `log`, this method provides a new
- `is_log`: Returns whether this `Event` represents a log (from the `log` crate)



## tracing_log::format_trace

*Function*

Format a log record as a trace event in the current span.

```rust
fn format_trace(record: &log::Record) -> io::Result<()>
```



## Module: log_tracer

An adapter for converting [`log`] records into `tracing` `Event`s.

This module provides the [`LogTracer`] type which implements `log`'s [logger
interface] by recording log records as `tracing` `Event`s. This is intended for
use in conjunction with a `tracing` `Subscriber` to consume events from
dependencies that emit [`log`] records within a trace context.

# Usage

To create and initialize a `LogTracer` with the default configurations, use:

* [`init`] if you want to convert all logs, regardless of log level,
  allowing the tracing `Subscriber` to perform any filtering
* [`init_with_filter`] to convert all logs up to a specified log level

In addition, a [builder] is available for cases where more advanced
configuration is required. In particular, the builder can be used to [ignore
log records][ignore] emitted by particular crates. This is useful in cases
such as when a crate emits both `tracing` diagnostics _and_ log records by
default.

[logger interface]: log::Log
[`init`]: LogTracer.html#method.init
[`init_with_filter`]: LogTracer.html#method.init_with_filter
[builder]: LogTracer::builder()
[ignore]: Builder::ignore_crate()




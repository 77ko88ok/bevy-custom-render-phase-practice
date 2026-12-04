**tracing_log > log_tracer > LogTracer**

# Module: log_tracer::LogTracer

## Contents

**Functions**

- [`builder`](#builder) - Returns a builder that allows customizing a `LogTracer` and setting it
- [`init`](#init) - Sets a `LogTracer` as the global logger for the `log` crate.
- [`init_with_filter`](#init_with_filter) - Sets up `LogTracer` as global logger for the `log` crate,

---

## tracing_log::log_tracer::LogTracer::builder

*Function*

Returns a builder that allows customizing a `LogTracer` and setting it
the default logger.

For example:
```rust
# use std::error::Error;
use tracing_log::LogTracer;
use log;

# fn main() -> Result<(), Box<Error>> {
LogTracer::builder()
    .ignore_crate("foo") // suppose the `foo` crate is using `tracing`'s log feature
    .with_max_level(log::LevelFilter::Info)
    .init()?;

// will be available for Subscribers as a tracing Event
log::info!("an example info log");
# Ok(())
# }
```

```rust
fn builder() -> Builder
```



## tracing_log::log_tracer::LogTracer::init

*Function*

Sets a `LogTracer` as the global logger for the `log` crate.

Setting a global logger can only be done once.

```rust
# use std::error::Error;
use tracing_log::LogTracer;
use log;

# fn main() -> Result<(), Box<Error>> {
LogTracer::init()?;

// will be available for Subscribers as a tracing Event
log::trace!("an example trace log");
# Ok(())
# }
```

This will forward all logs to `tracing` and lets the current `Subscriber`
determine if they are enabled.

The [`builder`] function can be used to customize the `LogTracer` before
initializing it.

If you know in advance you want to filter some log levels,
use [`builder`] or [`init_with_filter`] instead.

[`init_with_filter`]: LogTracer::init_with_filter()
[`builder`]: LogTracer::builder()

```rust
fn init() -> Result<(), SetLoggerError>
```



## tracing_log::log_tracer::LogTracer::init_with_filter

*Function*

Sets up `LogTracer` as global logger for the `log` crate,
with the given level as max level filter.

Setting a global logger can only be done once.

The [`builder`] function can be used to customize the `LogTracer` before
initializing it.

[`builder`]: LogTracer::builder()

```rust
fn init_with_filter(level: log::LevelFilter) -> Result<(), SetLoggerError>
```




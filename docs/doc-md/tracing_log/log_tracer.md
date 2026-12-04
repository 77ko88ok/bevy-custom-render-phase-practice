**tracing_log > log_tracer**

# Module: log_tracer

## Contents

**Structs**

- [`Builder`](#builder) - Configures a new `LogTracer`.
- [`LogTracer`](#logtracer) - A simple "logger" that converts all log records into `tracing` `Event`s.

---

## tracing_log::log_tracer::Builder

*Struct*

Configures a new `LogTracer`.

**Methods:**

- `fn new() -> Self` - Returns a new `Builder` to construct a [`LogTracer`].
- `fn with_max_level<impl Into<log::LevelFilter>>(self: Self, filter: impl Trait) -> Self` - Sets a global maximum level for `log` records.
- `fn ignore_crate<impl Into<String>>(self: Self, name: impl Trait) -> Self` - Configures the `LogTracer` to ignore all log records whose target
- `fn ignore_all<I, impl IntoIterator<Item = I>>(self: Self, crates: impl Trait) -> Self` - Configures the `LogTracer` to ignore all log records whose target
- `fn init(self: Self) -> Result<(), SetLoggerError>` - Constructs a new `LogTracer` with the provided configuration and sets it

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## tracing_log::log_tracer::LogTracer

*Struct*

A simple "logger" that converts all log records into `tracing` `Event`s.

**Methods:**

- `fn builder() -> Builder` - Returns a builder that allows customizing a `LogTracer` and setting it
- `fn new() -> Self` - Creates a new `LogTracer` that can then be used as a logger for the `log` crate.
- `fn init_with_filter(level: log::LevelFilter) -> Result<(), SetLoggerError>` - Sets up `LogTracer` as global logger for the `log` crate,
- `fn init() -> Result<(), SetLoggerError>` - Sets a `LogTracer` as the global logger for the `log` crate.

**Trait Implementations:**

- **Log**
  - `fn enabled(self: &Self, metadata: &log::Metadata) -> bool`
  - `fn log(self: &Self, record: &log::Record)`
  - `fn flush(self: &Self)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




**tracing_core > metadata > Metadata**

# Module: metadata::Metadata

## Contents

**Functions**

- [`callsite`](#callsite) - Returns an opaque `Identifier` that uniquely identifies the callsite
- [`fields`](#fields) - Returns the names of the fields on the described span or event.
- [`file`](#file) - Returns the name of the source code file where the span
- [`level`](#level) - Returns the level of verbosity of the described span or event.
- [`line`](#line) - Returns the line number in the source code file where the span
- [`module_path`](#module_path) - Returns the path to the Rust module where the span occurred, or
- [`name`](#name) - Returns the name of the span.
- [`new`](#new) - Construct new metadata for a span or event, with a name, target, level, field
- [`target`](#target) - Returns a string describing the part of the system where the span or

---

## tracing_core::metadata::Metadata::callsite

*Function*

Returns an opaque `Identifier` that uniquely identifies the callsite
this `Metadata` originated from.

```rust
fn callsite(self: &Self) -> callsite::Identifier
```



## tracing_core::metadata::Metadata::fields

*Function*

Returns the names of the fields on the described span or event.

```rust
fn fields(self: &Self) -> &field::FieldSet
```



## tracing_core::metadata::Metadata::file

*Function*

Returns the name of the source code file where the span
occurred, or `None` if the file is unknown

```rust
fn file(self: &Self) -> Option<&'a str>
```



## tracing_core::metadata::Metadata::level

*Function*

Returns the level of verbosity of the described span or event.

```rust
fn level(self: &Self) -> &Level
```



## tracing_core::metadata::Metadata::line

*Function*

Returns the line number in the source code file where the span
occurred, or `None` if the line number is unknown.

```rust
fn line(self: &Self) -> Option<u32>
```



## tracing_core::metadata::Metadata::module_path

*Function*

Returns the path to the Rust module where the span occurred, or
`None` if the module path is unknown.

```rust
fn module_path(self: &Self) -> Option<&'a str>
```



## tracing_core::metadata::Metadata::name

*Function*

Returns the name of the span.

```rust
fn name(self: &Self) -> &'static str
```



## tracing_core::metadata::Metadata::new

*Function*

Construct new metadata for a span or event, with a name, target, level, field
names, and optional source code location.

```rust
fn new(name: &'static str, target: &'a str, level: Level, file: Option<&'a str>, line: Option<u32>, module_path: Option<&'a str>, fields: field::FieldSet, kind: Kind) -> Self
```



## tracing_core::metadata::Metadata::target

*Function*

Returns a string describing the part of the system where the span or
event that this metadata describes occurred.

Typically, this is the module path, but alternate targets may be set
when spans or events are constructed.

```rust
fn target(self: &Self) -> &'a str
```




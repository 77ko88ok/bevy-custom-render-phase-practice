**wesl > error > Diagnostic**

# Module: error::Diagnostic

## Contents

**Functions**

- [`colored`](#colored) - A [`std::fmt::Display`] adapter to get a colored output (with ANSI codes).
- [`with_source`](#with_source) - Provide the source code from which the error was emitted.
- [`with_span`](#with_span) - Provide the span (chunk of source code) where the error originated.

---

## wesl::error::Diagnostic::colored

*Function*

A [`std::fmt::Display`] adapter to get a colored output (with ANSI codes).

Diagnostics auto-detect if colors are supported using `anstream`.
With this adapter, you can force a colored or non-colored output.

```rust
fn colored(self: &Self, colored: bool) -> ColoredDiagnostic<E>
```



## wesl::error::Diagnostic::with_source

*Function*

Provide the source code from which the error was emitted.
You should also provide the span with [`Self::with_span`].

```rust
fn with_source(self: Self, source: String) -> Self
```



## wesl::error::Diagnostic::with_span

*Function*

Provide the span (chunk of source code) where the error originated.
You should also provide the source with [`Self::with_source`].
Subsequent calls to this function do not override the span.

```rust
fn with_span(self: Self, span: Span) -> Self
```




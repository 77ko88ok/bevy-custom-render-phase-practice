**naga > span**

# Module: span

## Contents

**Structs**

- [`SourceLocation`](#sourcelocation) - A human-readable representation for a span, tailored for text source.
- [`Span`](#span) - A source code span, used for error reporting.
- [`WithSpan`](#withspan) - Wrapper class for [`Error`], augmenting it with a list of [`SpanContext`]s.

**Type Aliases**

- [`SpanContext`](#spancontext) - A source code span together with "context", a user-readable description of what part of the error it refers to.

---

## naga::span::SourceLocation

*Struct*

A human-readable representation for a span, tailored for text source.

Roughly corresponds to the positional members of [`GPUCompilationMessage`][gcm] from
the WebGPU specification, except
- `offset` and `length` are in bytes (UTF-8 code units), instead of UTF-16 code units.
- `line_position` is in bytes (UTF-8 code units), instead of UTF-16 code units.

[gcm]: https://www.w3.org/TR/webgpu/#gpucompilationmessage

**Fields:**
- `line_number: u32` - 1-based line number.
- `line_position: u32` - 1-based column in code units (in bytes) of the start of the span.
- `offset: u32` - 0-based Offset in code units (in bytes) of the start of the span.
- `length: u32` - Length in code units (in bytes) of the span.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::span::Span

*Struct*

A source code span, used for error reporting.

**Methods:**

- `fn new(start: u32, end: u32) -> Self` - Creates a new `Span` from a range of byte indices
- `fn until(self: &Self, other: &Self) -> Self` - Returns a new `Span` starting at `self` and ending at `other`
- `fn subsume(self: & mut Self, other: Self)` - Modifies `self` to contain the smallest `Span` possible that
- `fn total_span<T>(from: T) -> Self` - Returns the smallest `Span` possible that contains all the `Span`s
- `fn to_range(self: Self) -> Option<Range<usize>>` - Converts `self` to a range if the span is not unknown
- `fn is_defined(self: &Self) -> bool` - Check whether `self` was defined or is a default/unknown span
- `fn location(self: &Self, source: &str) -> SourceLocation` - Return a [`SourceLocation`] for this span in the provided source.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(range: Range<usize>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::span::SpanContext

*Type Alias*: `(Span, alloc::String)`

A source code span together with "context", a user-readable description of what part of the error it refers to.



## naga::span::WithSpan

*Struct*

Wrapper class for [`Error`], augmenting it with a list of [`SpanContext`]s.

**Generic Parameters:**
- E

**Methods:**

- `fn new(inner: E) -> Self` - Create a new [`WithSpan`] from an [`Error`], containing no spans.
- `fn into_inner(self: Self) -> E` - Reverse of [`Self::new`], discards span information and returns an inner error.
- `fn as_inner(self: &Self) -> &E`
- `fn spans(self: &Self) -> impl Trait` - Iterator over stored [`SpanContext`]s.
- `fn with_span<S>(self: Self, span: Span, description: S) -> Self` - Add a new span with description.
- `fn with_context(self: Self, span_context: SpanContext) -> Self` - Add a [`SpanContext`].
- `fn into_other<E2>(self: Self) -> WithSpan<E2>` - Convert inner error using [`From`].
- `fn and_then<F, E2>(self: Self, func: F) -> WithSpan<E2>` - Convert inner error into another type. Joins span information contained in `self`
- `fn location(self: &Self, source: &str) -> Option<SourceLocation>` - Return a [`SourceLocation`] for our first span, if we have one.
- `fn emit_to_string(self: &Self, source: &str) -> String` - Emits a summary of the error to a string.
- `fn emit_to_string_with_path(self: &Self, source: &str, path: &str) -> String` - Emits a summary of the error to a string.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`




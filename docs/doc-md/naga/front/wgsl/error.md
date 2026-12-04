**naga > front > wgsl > error**

# Module: front::wgsl::error

## Contents

**Structs**

- [`ParseError`](#parseerror)

---

## naga::front::wgsl::error::ParseError

*Struct*

**Methods:**

- `fn labels(self: &Self) -> impl Trait`
- `fn message(self: &Self) -> &str`
- `fn notes(self: &Self) -> impl Trait`
- `fn emit_to_string(self: &Self, source: &str) -> String` - Emits a summary of the error to a string.
- `fn emit_to_string_with_path(self: &Self, source: &str, path: &str) -> String` - Emits a summary of the error to a string.
- `fn location(self: &Self, source: &str) -> Option<SourceLocation>` - Returns a [`SourceLocation`] for the first label in the error message.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




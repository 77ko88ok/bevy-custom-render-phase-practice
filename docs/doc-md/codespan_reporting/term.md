**codespan_reporting > term**

# Module: term

## Contents

**Functions**

- [`emit`](#emit) - Emit a diagnostic using the given writer, context, config, and files.
- [`emit_into_string`](#emit_into_string)
- [`emit_to_string`](#emit_to_string)
- [`emit_to_write_style`](#emit_to_write_style)

---

## codespan_reporting::term::emit

*Function*

Emit a diagnostic using the given writer, context, config, and files.

The return value covers all error cases. These error case can arise if:
* a file was removed from the file database.
* a file was changed so that it is too small to have an index
* IO fails

```rust
fn emit<'files, F, W>(writer: & mut W, config: &Config, files: &'files F, diagnostic: &crate::diagnostic::Diagnostic<<F as >::FileId>) -> Result<(), super::files::Error>
```



## codespan_reporting::term::emit_into_string

*Function*

```rust
fn emit_into_string<'files, F>(config: &Config, files: &'files F, diagnostic: &crate::diagnostic::Diagnostic<<F as >::FileId>) -> Result<alloc::string::String, super::files::Error>
```



## codespan_reporting::term::emit_to_string

*Function*

```rust
fn emit_to_string<'files, F>(writer: & mut alloc::string::String, config: &Config, files: &'files F, diagnostic: &crate::diagnostic::Diagnostic<<F as >::FileId>) -> Result<(), super::files::Error>
```



## codespan_reporting::term::emit_to_write_style

*Function*

```rust
fn emit_to_write_style<'files, F, W>(writer: & mut W, config: &Config, files: &'files F, diagnostic: &crate::diagnostic::Diagnostic<<F as >::FileId>) -> Result<(), super::files::Error>
```




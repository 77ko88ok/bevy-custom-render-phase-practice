**codespan_reporting**

# Module: codespan_reporting

## Contents

**Modules**

- [`diagnostic`](#diagnostic) - Diagnostic data structures.
- [`files`](#files) - Source file support for diagnostic reporting.
- [`term`](#term) - Terminal back-end for emitting diagnostics.

---

## Module: diagnostic

Diagnostic data structures.



## Module: files

Source file support for diagnostic reporting.

The main trait defined in this module is the [`Files`] trait, which provides
provides the minimum amount of functionality required for printing [`Diagnostics`]
with the [`term::emit`] function.

Simple implementations of this trait are implemented:

- [`SimpleFile`]: For single-file use-cases
- [`SimpleFiles`]: For multi-file use-cases

These data structures provide a pretty minimal API, however,
so end-users are encouraged to create their own implementations for their
own specific use-cases, such as an implementation that accesses the file
system directly (and caches the line start locations), or an implementation
using an incremental compilation library like [`salsa`].

[`term::emit`]: crate::term::emit
[`Diagnostics`]: crate::diagnostic::Diagnostic
[`Files`]: Files
[`SimpleFile`]: SimpleFile
[`SimpleFiles`]: SimpleFiles

[`salsa`]: https://crates.io/crates/salsa



## Module: term

Terminal back-end for emitting diagnostics.




**wesl > error**

# Module: error

## Contents

**Structs**

- [`ColoredDiagnostic`](#coloreddiagnostic) - Wrapper type that provides forces a colored/non-colored output.
- [`Detail`](#detail)
- [`Diagnostic`](#diagnostic) - Error diagnostics. Display user-friendly error snippets with `Display`.

**Enums**

- [`CondCompError`](#condcomperror) - Conditional translation error.
- [`Error`](#error) - Any WESL error.
- [`ImportError`](#importerror) - Error produced during import resolution.
- [`ResolveError`](#resolveerror) - Error produced by module resolution.
- [`TomlError`](#tomlerror)
- [`UsageError`](#usageerror)
- [`ValidateError`](#validateerror) - WESL or WGSL Validation error.

---

## wesl::error::ColoredDiagnostic

*Struct*

Wrapper type that provides forces a colored/non-colored output.

**Generic Parameters:**
- 'a
- E

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wesl::error::CondCompError

*Enum*

Conditional translation error.

**Variants:**
- `InvalidFeatureFlag(String)`
- `UnexpectedFeatureFlag(String)`
- `InvalidExpression(wgsl_parse::Expression)`
- `NoPrecedingIf`
- `DuplicateIf`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wesl::error::Detail

*Struct*

**Fields:**
- `source: Option<String>`
- `output: Option<String>`
- `module_path: Option<wgsl_parse::ModulePath>`
- `display_name: Option<String>`
- `declaration: Option<String>`
- `span: Option<wgsl_parse::span::Span>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::error::Diagnostic

*Struct*

Error diagnostics. Display user-friendly error snippets with `Display`.

A diagnostic is a wrapper around an error with extra contextual metadata: the source,
the declaration name, the span, ...

**Generic Parameters:**
- E

**Fields:**
- `error: Box<E>`
- `detail: Box<Detail>`

**Methods:**

- `fn colored(self: &Self, colored: bool) -> ColoredDiagnostic<E>` - A [`std::fmt::Display`] adapter to get a colored output (with ANSI codes).
- `fn with_source(self: Self, source: String) -> Self` - Provide the source code from which the error was emitted.
- `fn with_span(self: Self, span: Span) -> Self` - Provide the span (chunk of source code) where the error originated.
- `fn with_declaration(self: Self, decl: String) -> Self` - Provide the declaration in which the error originated.
- `fn with_output(self: Self, out: String) -> Self` - Provide the output code that was generated, even if an error was emitted.
- `fn with_module_path(self: Self, path: ModulePath, disp_name: Option<String>) -> Self` - Provide the module path in which the error was emitted. The `disp_name` is
- `fn with_sourcemap<impl SourceMap>(self: Self, sourcemap: &impl Trait) -> Self` - Add metadata collected by the sourcemap. If the mangled declaration name was set,
- `fn render_plain(self: &Self) -> String`
- `fn render_colored(self: &Self) -> String`

**Traits:** Error

**Trait Implementations:**

- **From**
  - `fn from(error: ValidateError) -> Self`
- **From**
  - `fn from(error: UsageError) -> Self`
- **From**
  - `fn from(error: ResolveError) -> Self`
- **From**
  - `fn from(error: CondCompError) -> Self`
- **From**
  - `fn from(error: wgsl_parse::Error) -> Self`
- **From**
  - `fn from(error: TomlError) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(error: Error) -> Self`
- **From**
  - `fn from(error: ImportError) -> Self`



## wesl::error::Error

*Enum*

Any WESL error.

**Variants:**
- `ParseError(wgsl_parse::Error)`
- `ValidateError(ValidateError)`
- `ResolveError(ResolveError)`
- `ImportError(ImportError)`
- `UsageError(UsageError)`
- `CondCompError(CondCompError)`
- `TomlError(TomlError)`
- `Error(Diagnostic<Error>)`
- `Custom(String)`

**Methods:**

- `fn diagnostic(self: Self) -> Diagnostic<Error>` - Convert this error to a [`Diagnostic`].

**Trait Implementations:**

- **From**
  - `fn from(source: Diagnostic<Error>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ImportError) -> Self`
- **From**
  - `fn from(source: ValidateError) -> Self`
- **From**
  - `fn from(source: wgsl_parse::Error) -> Self`
- **From**
  - `fn from(source: UsageError) -> Self`
- **From**
  - `fn from(source: ResolveError) -> Self`
- **From**
  - `fn from(source: CondCompError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: TomlError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wesl::error::ImportError

*Enum*

Error produced during import resolution.

**Variants:**
- `DuplicateSymbol(String)`
- `ResolveError(ResolveError)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ResolveError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wesl::error::ResolveError

*Enum*

Error produced by module resolution.

**Variants:**
- `Io(std::io::Error)`
- `FileNotFound(std::path::PathBuf, String)`
- `ModuleNotFound(wgsl_parse::ModulePath, String)`
- `FilesystemNotSupported`
- `FileEscapesRoot(std::path::PathBuf, std::path::PathBuf)`
- `Error(Diagnostic<Error>)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: Diagnostic<Error>) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wesl::error::TomlError

*Enum*

**Variants:**
- `TomlNotFound(std::path::PathBuf)`
- `TomlParse(toml::de::Error)`
- `ExpectedAuto`
- `InvalidGlob(String, glob::PatternError)`
- `FileOutsideRoot(std::path::PathBuf, std::path::PathBuf)`
- `Io(std::io::Error)`
- `NoFilesMatched`
- `ConflictingFiles(String, Vec<std::path::PathBuf>)`

**Trait Implementations:**

- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: toml::de::Error) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wesl::error::UsageError

*Enum*

**Variants:**
- `NotFound(wgsl_parse::ModulePath, String)`
- `Visibility{ orig: Option<(wgsl_parse::ModulePath, wgsl_parse::Ident)>, decl: (wgsl_parse::ModulePath, wgsl_parse::Ident), min_vis: wgsl_parse::Visibility, decl_vis: wgsl_parse::Visibility }`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wesl::error::ValidateError

*Enum*

WESL or WGSL Validation error.

**Variants:**
- `UndefinedSymbol(String)`
- `ParamCount(String, usize, usize)`
- `NotCallable(String)`
- `Duplicate(String)`
- `Cycle(String, String)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`




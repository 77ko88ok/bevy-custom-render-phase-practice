**codespan_reporting > diagnostic**

# Module: diagnostic

## Contents

**Structs**

- [`Diagnostic`](#diagnostic) - Represents a diagnostic message that can provide information like errors and
- [`Label`](#label) - A label describing an underlined region of code associated with a diagnostic.

**Enums**

- [`LabelStyle`](#labelstyle)
- [`Severity`](#severity) - A severity level for diagnostic messages.

---

## codespan_reporting::diagnostic::Diagnostic

*Struct*

Represents a diagnostic message that can provide information like errors and
warnings to the user.

The position of a Diagnostic is considered to be the position of the [`Label`] that has the earliest starting position and has the highest style which appears in all the labels of the diagnostic.

**Generic Parameters:**
- FileId

**Fields:**
- `severity: Severity` - The overall severity of the diagnostic
- `code: Option<alloc::string::String>` - An optional code that identifies this diagnostic.
- `message: alloc::string::String` - The main message associated with this diagnostic.
- `labels: alloc::vec::Vec<Label<FileId>>` - Source labels that describe the cause of the diagnostic.
- `notes: alloc::vec::Vec<alloc::string::String>` - Notes that are associated with the primary cause of the diagnostic.

**Methods:**

- `fn new(severity: Severity) -> Diagnostic<FileId>` - Create a new diagnostic.
- `fn bug() -> Diagnostic<FileId>` - Create a new diagnostic with a severity of [`Severity::Bug`].
- `fn error() -> Diagnostic<FileId>` - Create a new diagnostic with a severity of [`Severity::Error`].
- `fn warning() -> Diagnostic<FileId>` - Create a new diagnostic with a severity of [`Severity::Warning`].
- `fn note() -> Diagnostic<FileId>` - Create a new diagnostic with a severity of [`Severity::Note`].
- `fn help() -> Diagnostic<FileId>` - Create a new diagnostic with a severity of [`Severity::Help`].
- `fn with_code<impl Display>(self: Self, code: impl Trait) -> Diagnostic<FileId>` - Set the error code of the diagnostic.
- `fn with_message<impl Display>(self: Self, message: impl Trait) -> Diagnostic<FileId>` - Set the message of the diagnostic.
- `fn with_label(self: Self, label: Label<FileId>) -> Diagnostic<FileId>` - Add a label to the diagnostic.
- `fn with_labels(self: Self, labels: Vec<Label<FileId>>) -> Diagnostic<FileId>` - Add some labels to the diagnostic.
- `fn with_labels_iter<impl IntoIterator<Item = Label<FileId>>>(self: Self, labels: impl Trait) -> Diagnostic<FileId>` - Add some labels to the diagnostic.
- `fn with_note<impl ToString>(self: Self, note: impl Trait) -> Diagnostic<FileId>` - Add a note to the diagnostic.
- `fn with_notes(self: Self, notes: Vec<String>) -> Diagnostic<FileId>` - Add some notes to the diagnostic.
- `fn with_notes_iter<impl IntoIterator<Item = String>>(self: Self, notes: impl Trait) -> Diagnostic<FileId>` - Add some notes to the diagnostic.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## codespan_reporting::diagnostic::Label

*Struct*

A label describing an underlined region of code associated with a diagnostic.

**Generic Parameters:**
- FileId

**Fields:**
- `style: LabelStyle` - The style of the label.
- `file_id: FileId` - The file that we are labelling.
- `range: core::ops::Range<usize>` - The range in bytes we are going to include in the final snippet.
- `message: alloc::string::String` - An optional message to provide some additional information for the

**Methods:**

- `fn new<impl Into<Range<usize>>>(style: LabelStyle, file_id: FileId, range: impl Trait) -> Label<FileId>` - Create a new label.
- `fn primary<impl Into<Range<usize>>>(file_id: FileId, range: impl Trait) -> Label<FileId>` - Create a new label with a style of [`LabelStyle::Primary`].
- `fn secondary<impl Into<Range<usize>>>(file_id: FileId, range: impl Trait) -> Label<FileId>` - Create a new label with a style of [`LabelStyle::Secondary`].
- `fn with_message<impl Display>(self: Self, message: impl Trait) -> Label<FileId>` - Add a message to the diagnostic.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## codespan_reporting::diagnostic::LabelStyle

*Enum*

**Variants:**
- `Primary` - Labels that describe the primary cause of a diagnostic.
- `Secondary` - Labels that provide additional context for a diagnostic.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## codespan_reporting::diagnostic::Severity

*Enum*

A severity level for diagnostic messages.

These are ordered in the following way:

```rust
use codespan_reporting::diagnostic::Severity;

assert!(Severity::Bug > Severity::Error);
assert!(Severity::Error > Severity::Warning);
assert!(Severity::Warning > Severity::Note);
assert!(Severity::Note > Severity::Help);
```

**Variants:**
- `Help` - A help message.
- `Note` - A note.
- `Warning` - A warning.
- `Error` - An error.
- `Bug` - An unexpected bug.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`




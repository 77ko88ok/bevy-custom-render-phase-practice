**codespan_reporting > files**

# Module: files

## Contents

**Structs**

- [`Location`](#location) - A user-facing location in a source file.
- [`SimpleFile`](#simplefile) - A file database that contains a single source file.
- [`SimpleFiles`](#simplefiles) - A file database that can store multiple source files.

**Enums**

- [`Error`](#error) - An enum representing an error that happened while looking up a file or a piece of content in that file.

**Functions**

- [`column_index`](#column_index) - The column index at the given byte index in the source file.
- [`line_starts`](#line_starts) - Return the starting byte index of each line in the source string.

**Traits**

- [`Files`](#files) - A minimal interface for accessing source files when rendering diagnostics.

---

## codespan_reporting::files::Error

*Enum*

An enum representing an error that happened while looking up a file or a piece of content in that file.

**Variants:**
- `FileMissing` - A required file is not in the file database.
- `IndexTooLarge{ given: usize, max: usize }` - The file is present, but does not contain the specified byte index.
- `LineTooLarge{ given: usize, max: usize }` - The file is present, but does not contain the specified line index.
- `ColumnTooLarge{ given: usize, max: usize }` - The file is present and contains the specified line index, but the line does not contain
- `InvalidCharBoundary{ given: usize }` - The given index is contained in the file, but is not a boundary of a UTF-8 code point.
- `FormatError` - There was a error during formatting.

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn RustError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(_err: core::fmt::Error) -> Error`



## codespan_reporting::files::Files

*Trait*

A minimal interface for accessing source files when rendering diagnostics.

A lifetime parameter `'a` is provided to allow any of the returned values to returned by reference.
This is to workaround the lack of higher kinded lifetime parameters.
This can be ignored if this is not needed, however.

**Methods:**

- `FileId`: A unique identifier for files in the file provider. This will be used
- `Name`: The user-facing name of a file, to be displayed in diagnostics.
- `Source`: The source code of a file.
- `name`: The user-facing name of a file.
- `source`: The source code of a file.
- `line_index`: The index of the line at the given byte index.
- `line_number`: The user-facing line number at the given line index.
- `column_number`: The user-facing column number at the given line index and byte index.
- `location`: Convenience method for returning line and column number at the given
- `line_range`: The byte range of line in the source of the file.



## codespan_reporting::files::Location

*Struct*

A user-facing location in a source file.

Returned by [`Files::location`].

[`Files::location`]: Files::location

**Fields:**
- `line_number: usize` - The user-facing line number.
- `column_number: usize` - The user-facing column number.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## codespan_reporting::files::SimpleFile

*Struct*

A file database that contains a single source file.

Because there is only single file in this database we use `()` as a [`FileId`].

This is useful for simple language tests, but it might be worth creating a
custom implementation when a language scales beyond a certain size.

[`FileId`]: Files::FileId

**Generic Parameters:**
- Name
- Source

**Methods:**

- `fn new(name: Name, source: Source) -> SimpleFile<Name, Source>` - Create a new source file.
- `fn name(self: &Self) -> &Name` - Return the name of the file.
- `fn source(self: &Self) -> &Source` - Return the source of the file.

**Trait Implementations:**

- **Files**
  - `fn name(self: &Self, (): ()) -> Result<Name, Error>`
  - `fn source(self: &Self, (): ()) -> Result<&str, Error>`
  - `fn line_index(self: &Self, (): (), byte_index: usize) -> Result<usize, Error>`
  - `fn line_range(self: &Self, (): (), line_index: usize) -> Result<Range<usize>, Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## codespan_reporting::files::SimpleFiles

*Struct*

A file database that can store multiple source files.

This is useful for simple language tests, but it might be worth creating a
custom implementation when a language scales beyond a certain size.
It is a glorified `Vec<SimpleFile>` that implements the `Files` trait.

**Generic Parameters:**
- Name
- Source

**Methods:**

- `fn new() -> SimpleFiles<Name, Source>` - Create a new files database.
- `fn add(self: & mut Self, name: Name, source: Source) -> usize` - Add a file to the database, returning the handle that can be used to
- `fn get(self: &Self, file_id: usize) -> Result<&SimpleFile<Name, Source>, Error>` - Get the file corresponding to the given id.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Files**
  - `fn name(self: &Self, file_id: usize) -> Result<Name, Error>`
  - `fn source(self: &Self, file_id: usize) -> Result<&str, Error>`
  - `fn line_index(self: &Self, file_id: usize, byte_index: usize) -> Result<usize, Error>`
  - `fn line_range(self: &Self, file_id: usize, line_index: usize) -> Result<Range<usize>, Error>`



## codespan_reporting::files::column_index

*Function*

The column index at the given byte index in the source file.
This is the number of characters to the given byte index.

If the byte index is smaller than the start of the line, then `0` is returned.
If the byte index is past the end of the line, the column index of the last
character `+ 1` is returned.

# Example

```rust
use codespan_reporting::files;

let source = "\n\n🗻∈🌏\n\n";

assert_eq!(files::column_index(source, 0..1, 0), 0);
assert_eq!(files::column_index(source, 2..13, 0), 0);
assert_eq!(files::column_index(source, 2..13, 2 + 0), 0);
assert_eq!(files::column_index(source, 2..13, 2 + 1), 0);
assert_eq!(files::column_index(source, 2..13, 2 + 4), 1);
assert_eq!(files::column_index(source, 2..13, 2 + 8), 2);
assert_eq!(files::column_index(source, 2..13, 2 + 10), 2);
assert_eq!(files::column_index(source, 2..13, 2 + 11), 3);
assert_eq!(files::column_index(source, 2..13, 2 + 12), 3);
```

```rust
fn column_index(source: &str, line_range: core::ops::Range<usize>, byte_index: usize) -> usize
```



## codespan_reporting::files::line_starts

*Function*

Return the starting byte index of each line in the source string.

This can make it easier to implement [`Files::line_index`] by allowing
implementors of [`Files`] to pre-compute the line starts, then search for
the corresponding line range, as shown in the example below.

[`Files`]: Files
[`Files::line_index`]: Files::line_index

# Example

```rust
use codespan_reporting::files;

let source = "foo\nbar\r\n\nbaz";
let line_starts: Vec<_> = files::line_starts(source).collect();

assert_eq!(
    line_starts,
    [
        0,  // "foo\n"
        4,  // "bar\r\n"
        9,  // ""
        10, // "baz"
    ],
);

fn line_index(line_starts: &[usize], byte_index: usize) -> Option<usize> {
    match line_starts.binary_search(&byte_index) {
        Ok(line) => Some(line),
        Err(next_line) => Some(next_line - 1),
    }
}

assert_eq!(line_index(&line_starts, 5), Some(1));
```

```rust
fn line_starts(source: &str) -> impl Trait
```




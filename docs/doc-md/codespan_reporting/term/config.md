**codespan_reporting > term > config**

# Module: term::config

## Contents

**Structs**

- [`Chars`](#chars) - Characters to use when rendering the diagnostic.
- [`Config`](#config) - Configures how a diagnostic is rendered.

**Enums**

- [`DisplayStyle`](#displaystyle) - The display style to use when rendering diagnostics.

---

## codespan_reporting::term::config::Chars

*Struct*

Characters to use when rendering the diagnostic.

By using [`Chars::ascii()`] you can switch to an ASCII-only format suitable
for rendering on terminals that do not support box drawing characters.

**Fields:**
- `snippet_start: alloc::string::String` - The characters to use for the top-left border of the snippet.
- `source_border_left: char` - The character to use for the left border of the source.
- `source_border_left_break: char` - The character to use for the left border break of the source.
- `note_bullet: char` - The character to use for the note bullet.
- `single_primary_caret: char` - The character to use for marking a single-line primary label.
- `single_secondary_caret: char` - The character to use for marking a single-line secondary label.
- `multi_primary_caret_start: char` - The character to use for marking the start of a multi-line primary label.
- `multi_primary_caret_end: char` - The character to use for marking the end of a multi-line primary label.
- `multi_secondary_caret_start: char` - The character to use for marking the start of a multi-line secondary label.
- `multi_secondary_caret_end: char` - The character to use for marking the end of a multi-line secondary label.
- `multi_top_left: char` - The character to use for the top-left corner of a multi-line label.
- `multi_top: char` - The character to use for the top of a multi-line label.
- `multi_bottom_left: char` - The character to use for the bottom-left corner of a multi-line label.
- `multi_bottom: char` - The character to use when marking the bottom of a multi-line label.
- `multi_left: char` - The character to use for the left of a multi-line label.
- `pointer_left: char` - The character to use for the left of a pointer underneath a caret.

**Methods:**

- `fn box_drawing() -> Chars` - A character set that uses Unicode box drawing characters.
- `fn ascii() -> Chars` - A character set that only uses ASCII characters.

**Trait Implementations:**

- **Default**
  - `fn default() -> Chars`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## codespan_reporting::term::config::Config

*Struct*

Configures how a diagnostic is rendered.

**Fields:**
- `display_style: DisplayStyle` - The display style to use when rendering diagnostics.
- `tab_width: usize` - Column width of tabs.
- `chars: Chars` - Characters to use when rendering the diagnostic.
- `start_context_lines: usize` - The minimum number of lines to be shown after the line on which a multiline [`Label`] begins.
- `end_context_lines: usize` - The minimum number of lines to be shown before the line on which a multiline [`Label`] ends.
- `before_label_lines: usize` - The minimum number of lines before a label that should be included for context.
- `after_label_lines: usize` - The minimum number of lines after a label that should be included for context.

**Trait Implementations:**

- **Default**
  - `fn default() -> Config`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## codespan_reporting::term::config::DisplayStyle

*Enum*

The display style to use when rendering diagnostics.

**Variants:**
- `Rich` - Output a richly formatted diagnostic, with source code previews.
- `Medium` - Output a condensed diagnostic, with a line number, severity, message and notes (if any).
- `Short` - Output a short diagnostic, with a line number, severity, and message.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`




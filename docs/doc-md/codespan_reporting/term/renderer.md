**codespan_reporting > term > renderer**

# Module: term::renderer

## Contents

**Structs**

- [`Locus`](#locus) - The 'location focus' of a source code snippet.
- [`Renderer`](#renderer) - A renderer of display list entries.

**Enums**

- [`MultiLabel`](#multilabel) - A multi-line label to render.

**Traits**

- [`WriteStyle`](#writestyle) - A writer that can apply styling for different parts of a diagnostic renderer.

---

## codespan_reporting::term::renderer::Locus

*Struct*

The 'location focus' of a source code snippet.

**Fields:**
- `name: alloc::string::String` - The user-facing name of the file.
- `location: crate::files::Location` - The location.



## codespan_reporting::term::renderer::MultiLabel

*Enum*

A multi-line label to render.

Locations are relative to the start of where the source code is rendered.

**Generic Parameters:**
- 'diagnostic

**Variants:**
- `Top(usize)` - Multi-line label top.
- `Left` - Left vertical labels for multi-line labels.
- `Bottom(usize, &'diagnostic str)` - Multi-line label bottom, with an optional message.



## codespan_reporting::term::renderer::Renderer

*Struct*

A renderer of display list entries.

The following diagram gives an overview of each of the parts of the renderer's output:

```text
                    ┌ outer gutter
                    │ ┌ left border
                    │ │ ┌ inner gutter
                    │ │ │   ┌─────────────────────────── source ─────────────────────────────┐
                    │ │ │   │                                                                │
                 ┌────────────────────────────────────────────────────────────────────────────
       header ── │ error[0001]: oh noes, a cupcake has occurred!
snippet start ── │    ┌─ test:9:0
snippet empty ── │    │
 snippet line ── │  9 │   ╭ Cupcake ipsum dolor. Sit amet marshmallow topping cheesecake
 snippet line ── │ 10 │   │ muffin. Halvah croissant candy canes bonbon candy. Apple pie jelly
                 │    │ ╭─│─────────^
snippet break ── │    · │ │
 snippet line ── │ 33 │ │ │ Muffin danish chocolate soufflé pastry icing bonbon oat cake.
 snippet line ── │ 34 │ │ │ Powder cake jujubes oat cake. Lemon drops tootsie roll marshmallow
                 │    │ │ ╰─────────────────────────────^ blah blah
snippet break ── │    · │
 snippet line ── │ 38 │ │   Brownie lemon drops chocolate jelly-o candy canes. Danish marzipan
 snippet line ── │ 39 │ │   jujubes soufflé carrot cake marshmallow tiramisu caramels candy canes.
                 │    │ │           ^^^^^^^^^^^^^^^^^^^ -------------------- blah blah
                 │    │ │           │
                 │    │ │           blah blah
                 │    │ │           note: this is a note
 snippet line ── │ 40 │ │   Fruitcake jelly-o danish toffee. Tootsie roll pastry cheesecake
 snippet line ── │ 41 │ │   soufflé marzipan. Chocolate bar oat cake jujubes lollipop pastry
 snippet line ── │ 42 │ │   cupcake. Candy canes cupcake toffee gingerbread candy canes muffin
                 │    │ │                                ^^^^^^^^^^^^^^^^^^ blah blah
                 │    │ ╰──────────^ blah blah
snippet break ── │    ·
 snippet line ── │ 82 │     gingerbread toffee chupa chups chupa chups jelly-o cotton candy.
                 │    │                 ^^^^^^                         ------- blah blah
snippet empty ── │    │
 snippet note ── │    = blah blah
 snippet note ── │    = blah blah blah
                 │      blah blah
 snippet note ── │    = blah blah blah
                 │      blah blah
        empty ── │
```

> Filler text from <http://www.cupcakeipsum.com>

**Generic Parameters:**
- 'writer
- 'config

**Methods:**

- `fn new(writer: &'writer  mut dyn WriteStyle, config: &'config Config) -> Renderer<'writer, 'config>` - Construct a renderer from the given writer and config.
- `fn render_header(self: & mut Self, locus: Option<&Locus>, severity: Severity, code: Option<&str>, message: &str) -> Result<(), Error>` - Diagnostic header, with severity, code, and message.
- `fn render_empty(self: & mut Self) -> Result<(), Error>` - Empty line.
- `fn render_snippet_start(self: & mut Self, outer_padding: usize, locus: &Locus) -> Result<(), Error>` - Top left border and locus.
- `fn render_snippet_source(self: & mut Self, outer_padding: usize, line_number: usize, source: &str, severity: Severity, single_labels: &[(crate::diagnostic::LabelStyle, core::ops::Range<usize>, &'_ str)], num_multi_labels: usize, multi_labels: &[(usize, LabelStyle, MultiLabel)]) -> Result<(), Error>` - A line of source code.
- `fn render_snippet_empty(self: & mut Self, outer_padding: usize, severity: Severity, num_multi_labels: usize, multi_labels: &[(usize, LabelStyle, MultiLabel)]) -> Result<(), Error>` - An empty source line, for providing additional whitespace to source snippets.
- `fn render_snippet_break(self: & mut Self, outer_padding: usize, severity: Severity, num_multi_labels: usize, multi_labels: &[(usize, LabelStyle, MultiLabel)]) -> Result<(), Error>` - A broken source line, for labeling skipped sections of source.
- `fn render_snippet_note(self: & mut Self, outer_padding: usize, message: &str) -> Result<(), Error>` - Additional notes.

**Trait Implementations:**

- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> core::fmt::Result`
  - `fn write_char(self: & mut Self, c: char) -> core::fmt::Result`
  - `fn write_fmt(self: & mut Self, args: core::fmt::Arguments) -> core::fmt::Result`
- **WriteStyle**
  - `fn set_header(self: & mut Self, severity: Severity) -> GeneralWriteResult`
  - `fn set_header_message(self: & mut Self) -> GeneralWriteResult`
  - `fn set_line_number(self: & mut Self) -> GeneralWriteResult`
  - `fn set_note_bullet(self: & mut Self) -> GeneralWriteResult`
  - `fn set_source_border(self: & mut Self) -> GeneralWriteResult`
  - `fn set_label(self: & mut Self, severity: Severity, label_style: LabelStyle) -> GeneralWriteResult`
  - `fn reset(self: & mut Self) -> GeneralWriteResult`



## codespan_reporting::term::renderer::WriteStyle

*Trait*

A writer that can apply styling for different parts of a diagnostic renderer.

# Implementations

- [`PlainWriter<W>`](PlainWriter) - no-op styling, plain text output
- [`StylesWriter<W>`](crate::term::StylesWriter) - custom styles (requires `termcolor` feature)
- `T: WriteColor` - blanket impl using default styles (requires `termcolor` feature)

**Methods:**

- `set_header`
- `set_header_message`
- `set_line_number`
- `set_note_bullet`
- `set_source_border`
- `set_label`
- `reset`




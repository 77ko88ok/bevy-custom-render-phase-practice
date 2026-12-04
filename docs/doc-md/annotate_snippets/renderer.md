**annotate_snippets > renderer**

# Module: renderer

## Contents

**Structs**

- [`Renderer`](#renderer) - The [Renderer] for a [`Report`]

**Enums**

- [`DecorStyle`](#decorstyle) - The character set for rendering for decor

**Constants**

- [`DEFAULT_ADDITION_STYLE`](#default_addition_style) - [`Renderer::addition`] applied by [`Renderer::styled`]
- [`DEFAULT_CONTEXT_STYLE`](#default_context_style) - [`Renderer::context`] applied by [`Renderer::styled`]
- [`DEFAULT_EMPHASIS_STYLE`](#default_emphasis_style) - [`Renderer::emphasis`] applied by [`Renderer::styled`]
- [`DEFAULT_ERROR_STYLE`](#default_error_style) - [`Renderer::error`] applied by [`Renderer::styled`]
- [`DEFAULT_HELP_STYLE`](#default_help_style) - [`Renderer::help`] applied by [`Renderer::styled`]
- [`DEFAULT_INFO_STYLE`](#default_info_style) - [`Renderer::info`] applied by [`Renderer::styled`]
- [`DEFAULT_LINE_NUM_STYLE`](#default_line_num_style) - [`Renderer::line_num`] applied by [`Renderer::styled`]
- [`DEFAULT_NONE_STYLE`](#default_none_style) - [`Renderer::none`] applied by [`Renderer::styled`]
- [`DEFAULT_NOTE_STYLE`](#default_note_style) - [`Renderer::note`] applied by [`Renderer::styled`]
- [`DEFAULT_REMOVAL_STYLE`](#default_removal_style) - [`Renderer::removal`] applied by [`Renderer::styled`]
- [`DEFAULT_TERM_WIDTH`](#default_term_width) - See [`Renderer::term_width`]
- [`DEFAULT_WARNING_STYLE`](#default_warning_style) - [`Renderer::warning`] applied by [`Renderer::styled`]

---

## annotate_snippets::renderer::DEFAULT_ADDITION_STYLE

*Constant*: `Style`

[`Renderer::addition`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_CONTEXT_STYLE

*Constant*: `Style`

[`Renderer::context`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_EMPHASIS_STYLE

*Constant*: `Style`

[`Renderer::emphasis`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_ERROR_STYLE

*Constant*: `Style`

[`Renderer::error`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_HELP_STYLE

*Constant*: `Style`

[`Renderer::help`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_INFO_STYLE

*Constant*: `Style`

[`Renderer::info`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_LINE_NUM_STYLE

*Constant*: `Style`

[`Renderer::line_num`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_NONE_STYLE

*Constant*: `Style`

[`Renderer::none`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_NOTE_STYLE

*Constant*: `Style`

[`Renderer::note`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_REMOVAL_STYLE

*Constant*: `Style`

[`Renderer::removal`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DEFAULT_TERM_WIDTH

*Constant*: `usize`

See [`Renderer::term_width`]



## annotate_snippets::renderer::DEFAULT_WARNING_STYLE

*Constant*: `Style`

[`Renderer::warning`] applied by [`Renderer::styled`]



## annotate_snippets::renderer::DecorStyle

*Enum*

The character set for rendering for decor

**Variants:**
- `Ascii`
- `Unicode`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## annotate_snippets::renderer::Renderer

*Struct*

The [Renderer] for a [`Report`]

The caller is expected to detect any relevant terminal features and configure the renderer,
including
- ANSI Escape code support (always outputted with [`Renderer::styled`])
- Terminal width ([`Renderer::term_width`])
- Unicode support ([`Renderer::decor_style`])

# Example

```
# use annotate_snippets::*;
# use annotate_snippets::renderer::*;
# use annotate_snippets::Level;
let report = // ...
# &[Group::with_title(
#     Level::ERROR
#         .primary_title("unresolved import `baz::zed`")
#         .id("E0432")
# )];

let renderer = Renderer::styled();
let output = renderer.render(report);
anstream::println!("{output}");
```

**Methods:**

- `fn plain() -> Self` - No terminal styling
- `fn styled() -> Self` - Default terminal styling
- `fn no_graphics(self: Self, no_graphics: bool) -> Self` - Render a `Report` without source snippets or graphical decorations
- `fn short_message(self: Self, short_message: bool) -> Self` - Abbreviate the message
- `fn term_width(self: Self, term_width: usize) -> Self` - Set the width to render within
- `fn decor_style(self: Self, decor_style: DecorStyle) -> Self` - Set the character set used for rendering decor
- `fn anonymized_snippet_line_numbers(self: Self, yes: bool) -> Self` - Anonymize snippet line numbers
- `fn anonymized_line_numbers(self: Self, yes: bool) -> Self` - Deprecated, replaced with [`Self::anonymized_snippet_line_numbers`]
- `fn anonymized_origin_line_numbers(self: Self, yes: bool) -> Self` - Anonymize origin line numbers
- `fn error(self: Self, style: Style) -> Self` - Override the output style for [error][crate::Level::ERROR]
- `fn warning(self: Self, style: Style) -> Self` - Override the output style for [warnings][crate::Level::WARNING]
- `fn info(self: Self, style: Style) -> Self` - Override the output style for [info][crate::Level::INFO]
- `fn note(self: Self, style: Style) -> Self` - Override the output style for [notes][crate::Level::NOTE]
- `fn help(self: Self, style: Style) -> Self` - Override the output style for [help][crate::Level::HELP]
- `fn line_num(self: Self, style: Style) -> Self` - Override the output style for line numbers in the [`Snippet`][crate::Snippet] gutter
- `fn emphasis(self: Self, style: Style) -> Self` - Override the output style for emphasis for the
- `fn context(self: Self, style: Style) -> Self` - Override the output style for [`AnnotationKind::Context`][crate::AnnotationKind::Context]
- `fn addition(self: Self, style: Style) -> Self` - Override the output style for [`Patch`][crate::Patch] additions
- `fn removal(self: Self, style: Style) -> Self` - Override the output style for [`Patch`][crate::Patch] removals
- `fn none(self: Self, style: Style) -> Self` - Override the output style for all other text
- `fn hyperlink(self: Self, hyperlink: bool) -> Self` - Override whether hyperlinks should be emitted
- `fn render(self: &Self, groups: Report) -> String` - Render a diagnostic [`Report`]

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`




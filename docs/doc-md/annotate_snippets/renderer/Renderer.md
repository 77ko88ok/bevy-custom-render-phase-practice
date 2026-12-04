**annotate_snippets > renderer > Renderer**

# Module: renderer::Renderer

## Contents

**Functions**

- [`addition`](#addition) - Override the output style for [`Patch`][crate::Patch] additions
- [`anonymized_snippet_line_numbers`](#anonymized_snippet_line_numbers) - Anonymize snippet line numbers
- [`context`](#context) - Override the output style for [`AnnotationKind::Context`][crate::AnnotationKind::Context]
- [`decor_style`](#decor_style) - Set the character set used for rendering decor
- [`emphasis`](#emphasis) - Override the output style for emphasis for the
- [`error`](#error) - Override the output style for [error][crate::Level::ERROR]
- [`help`](#help) - Override the output style for [help][crate::Level::HELP]
- [`info`](#info) - Override the output style for [info][crate::Level::INFO]
- [`line_num`](#line_num) - Override the output style for line numbers in the [`Snippet`][crate::Snippet] gutter
- [`none`](#none) - Override the output style for all other text
- [`note`](#note) - Override the output style for [notes][crate::Level::NOTE]
- [`plain`](#plain) - No terminal styling
- [`removal`](#removal) - Override the output style for [`Patch`][crate::Patch] removals
- [`short_message`](#short_message) - Abbreviate the message
- [`styled`](#styled) - Default terminal styling
- [`term_width`](#term_width) - Set the width to render within
- [`warning`](#warning) - Override the output style for [warnings][crate::Level::WARNING]

---

## annotate_snippets::renderer::Renderer::addition

*Function*

Override the output style for [`Patch`][crate::Patch] additions

```rust
fn addition(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::anonymized_snippet_line_numbers

*Function*

Anonymize snippet line numbers

When enabled, line numbers are replaced with `LL` which is useful for tests.

# Example

```text
  --> $DIR/whitespace-trimming.rs:4:193
   |
LL | ...                   let _: () = 42;
   |                                   ^^ expected (), found integer
   |
```

```rust
fn anonymized_snippet_line_numbers(self: Self, yes: bool) -> Self
```



## annotate_snippets::renderer::Renderer::context

*Function*

Override the output style for [`AnnotationKind::Context`][crate::AnnotationKind::Context]

```rust
fn context(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::decor_style

*Function*

Set the character set used for rendering decor

```rust
fn decor_style(self: Self, decor_style: DecorStyle) -> Self
```



## annotate_snippets::renderer::Renderer::emphasis

*Function*

Override the output style for emphasis for the
[`primary_title`][crate::Level::primary_title]

```rust
fn emphasis(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::error

*Function*

Override the output style for [error][crate::Level::ERROR]

```rust
fn error(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::help

*Function*

Override the output style for [help][crate::Level::HELP]

```rust
fn help(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::info

*Function*

Override the output style for [info][crate::Level::INFO]

```rust
fn info(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::line_num

*Function*

Override the output style for line numbers in the [`Snippet`][crate::Snippet] gutter

```rust
fn line_num(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::none

*Function*

Override the output style for all other text

```rust
fn none(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::note

*Function*

Override the output style for [notes][crate::Level::NOTE]

```rust
fn note(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::plain

*Function*

No terminal styling

```rust
fn plain() -> Self
```



## annotate_snippets::renderer::Renderer::removal

*Function*

Override the output style for [`Patch`][crate::Patch] removals

```rust
fn removal(self: Self, style: Style) -> Self
```



## annotate_snippets::renderer::Renderer::short_message

*Function*

Abbreviate the message

```rust
fn short_message(self: Self, short_message: bool) -> Self
```



## annotate_snippets::renderer::Renderer::styled

*Function*

Default terminal styling

If ANSI escape codes are not supported, either
- Call [`Renderer::plain`] instead
- Strip them after the fact, like with [`anstream`](https://docs.rs/anstream/latest/anstream/)

```rust
fn styled() -> Self
```



## annotate_snippets::renderer::Renderer::term_width

*Function*

Set the width to render within

Affects the rendering of [`Snippet`][crate::Snippet]s

```rust
fn term_width(self: Self, term_width: usize) -> Self
```



## annotate_snippets::renderer::Renderer::warning

*Function*

Override the output style for [warnings][crate::Level::WARNING]

```rust
fn warning(self: Self, style: Style) -> Self
```




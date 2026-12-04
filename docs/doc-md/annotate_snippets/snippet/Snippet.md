**annotate_snippets > snippet > Snippet**

# Module: snippet::Snippet

## Contents

**Functions**

- [`annotation`](#annotation) - Highlight and describe a span of text within the [`source`][Self::source]
- [`fold`](#fold) - Control whether lines without [`Annotation`]s are shown
- [`patch`](#patch) - Suggest to the user an edit to the [`source`][Self::source]
- [`source`](#source) - The source code to be rendered

---

## annotate_snippets::snippet::Snippet::annotation

*Function*

Highlight and describe a span of text within the [`source`][Self::source]

```rust
fn annotation(self: Self, annotation: Annotation<'a>) -> Self
```



## annotate_snippets::snippet::Snippet::fold

*Function*

Control whether lines without [`Annotation`]s are shown

The default is `fold(true)`, collapsing uninteresting lines.

See [`AnnotationKind::Visible`] to force specific spans to be shown.

```rust
fn fold(self: Self, fold: bool) -> Self
```



## annotate_snippets::snippet::Snippet::patch

*Function*

Suggest to the user an edit to the [`source`][Self::source]

```rust
fn patch(self: Self, patch: Patch<'a>) -> Self
```



## annotate_snippets::snippet::Snippet::source

*Function*

The source code to be rendered

<div class="warning">

Text passed to this function is considered "untrusted input", as such
all text is passed through a normalization function. Pre-styled text is
not allowed to be passed to this function.

</div>

```rust
fn source<impl Into<Cow<'a, str>>>(source: impl Trait) -> Self
```




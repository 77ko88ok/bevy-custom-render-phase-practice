**parley > builder**

# Module: builder

## Contents

**Structs**

- [`RangedBuilder`](#rangedbuilder) - Builder for constructing a text layout with ranged attributes.
- [`StyleRunBuilder`](#stylerunbuilder) - Builder for constructing a text layout from a style table and
- [`TreeBuilder`](#treebuilder) - Builder for constructing a text layout with a tree of attributes.

---

## parley::builder::RangedBuilder

*Struct*

Builder for constructing a text layout with ranged attributes.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn push_default<'a, impl Into<StyleProperty<'a, B>>>(self: & mut Self, property: impl Trait)`
- `fn push<'a, impl Into<StyleProperty<'a, B>>, impl RangeBounds<usize>>(self: & mut Self, property: impl Trait, range: impl Trait)`
- `fn push_inline_box(self: & mut Self, inline_box: InlineBox)`
- `fn set_line_break_override(self: & mut Self, overrides: Option<&'b LineBreakOverrideFn>)` - Set the callback which will be called as a first provider of line breaking decisions.
- `fn build_into<impl AsRef<str>>(self: Self, layout: & mut Layout<B>, text: impl Trait)`
- `fn build<impl AsRef<str>>(self: Self, text: impl Trait) -> Layout<B>`



## parley::builder::StyleRunBuilder

*Struct*

Builder for constructing a text layout from a style table and
indexed style runs.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn reserve(self: & mut Self, additional_styles: usize, additional_runs: usize)` - Reserves additional capacity for styles and runs.
- `fn push_style<'family, 'settings>(self: & mut Self, style: TextStyle<'family, 'settings, B>) -> u16` - Adds a fully-specified style to the shared style table and
- `fn push_style_run<impl RangeBounds<usize>>(self: & mut Self, style_index: u16, range: impl Trait)` - Adds a style run referencing an entry from the style table.
- `fn push_inline_box(self: & mut Self, inline_box: InlineBox)`
- `fn set_line_break_override(self: & mut Self, overrides: Option<&'b LineBreakOverrideFn>)` - Set the callback which will be called as a first provider of line breaking decisions.
- `fn build_into<impl AsRef<str>>(self: Self, layout: & mut Layout<B>, text: impl Trait)`
- `fn build<impl AsRef<str>>(self: Self, text: impl Trait) -> Layout<B>`



## parley::builder::TreeBuilder

*Struct*

Builder for constructing a text layout with a tree of attributes.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn push_style_span(self: & mut Self, style: TextStyle<B>)`
- `fn push_style_modification_span<'s, 'iter, impl IntoIterator<Item = &'iter StyleProperty<'s, B>>>(self: & mut Self, properties: impl Trait)`
- `fn pop_style_span(self: & mut Self)`
- `fn push_text(self: & mut Self, text: &str)`
- `fn push_inline_box(self: & mut Self, inline_box: InlineBox)`
- `fn set_white_space_mode(self: & mut Self, white_space_collapse: WhiteSpaceCollapse)`
- `fn set_line_break_override(self: & mut Self, overrides: Option<&'b LineBreakOverrideFn>)` - Set the callback which will be called as a first provider of line breaking decisions.
- `fn build_into(self: Self, layout: & mut Layout<B>) -> String`
- `fn build(self: Self) -> (Layout<B>, String)`




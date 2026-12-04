**accesskit_consumer > text**

# Module: text

## Contents

**Structs**

- [`Position`](#position)
- [`Range`](#range)
- [`WeakRange`](#weakrange)

**Enums**

- [`RangePropertyValue`](#rangepropertyvalue)

---

## accesskit_consumer::text::Position

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn to_raw(self: Self) -> WeakPosition`
- `fn inner_node(self: &Self) -> &Node<'a>`
- `fn is_format_start(self: &Self) -> bool`
- `fn is_word_start(self: &Self) -> bool`
- `fn is_line_start(self: &Self) -> bool`
- `fn is_line_end(self: &Self) -> bool`
- `fn is_paragraph_start(self: &Self) -> bool`
- `fn is_paragraph_end(self: &Self) -> bool`
- `fn is_paragraph_separator(self: &Self) -> bool`
- `fn is_page_start(self: &Self) -> bool`
- `fn is_document_start(self: &Self) -> bool`
- `fn is_document_end(self: &Self) -> bool`
- `fn to_degenerate_range(self: &Self) -> Range<'a>`
- `fn to_global_usv_index(self: &Self) -> usize`
- `fn to_global_utf16_index(self: &Self) -> usize`
- `fn to_line_index(self: &Self) -> usize`
- `fn biased_to_start(self: &Self) -> Self`
- `fn biased_to_end(self: &Self) -> Self`
- `fn forward_to_character_start(self: &Self) -> Self`
- `fn forward_to_character_end(self: &Self) -> Self`
- `fn backward_to_character_start(self: &Self) -> Self`
- `fn forward_to_format_start(self: &Self) -> Self`
- `fn forward_to_format_end(self: &Self) -> Self`
- `fn backward_to_format_start(self: &Self) -> Self`
- `fn forward_to_word_start(self: &Self) -> Self`
- `fn forward_to_word_end(self: &Self) -> Self`
- `fn backward_to_word_start(self: &Self) -> Self`
- `fn forward_to_line_start(self: &Self) -> Self`
- `fn forward_to_line_end(self: &Self) -> Self`
- `fn backward_to_line_start(self: &Self) -> Self`
- `fn forward_to_paragraph_start(self: &Self) -> Self`
- `fn forward_to_paragraph_end(self: &Self) -> Self`
- `fn backward_to_paragraph_start(self: &Self) -> Self`
- `fn forward_to_page_start(self: &Self) -> Self`
- `fn forward_to_page_end(self: &Self) -> Self`
- `fn backward_to_page_start(self: &Self) -> Self`
- `fn document_end(self: &Self) -> Self`
- `fn document_start(self: &Self) -> Self`
- `fn is_italic(self: &Self) -> bool`
- `fn text_direction(self: &Self) -> Option<TextDirection>`
- `fn font_family(self: &Self) -> Option<&'a str>`
- `fn language(self: &Self) -> Option<&'a str>`
- `fn font_size(self: &Self) -> Option<f32>`
- `fn font_weight(self: &Self) -> Option<f32>`
- `fn background_color(self: &Self) -> Option<Color>`
- `fn foreground_color(self: &Self) -> Option<Color>`
- `fn overline(self: &Self) -> Option<TextDecoration>`
- `fn strikethrough(self: &Self) -> Option<TextDecoration>`
- `fn underline(self: &Self) -> Option<TextDecoration>`
- `fn text_align(self: &Self) -> Option<TextAlign>`
- `fn vertical_offset(self: &Self) -> Option<VerticalOffset>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit_consumer::text::Range

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn node(self: &Self) -> &Node<'a>`
- `fn start(self: &Self) -> Position<'a>`
- `fn end(self: &Self) -> Position<'a>`
- `fn is_degenerate(self: &Self) -> bool`
- `fn traverse_text<F, T>(self: &Self, f: F) -> Option<T>`
- `fn write_text<W>(self: &Self, writer: W) -> fmt::Result`
- `fn text(self: &Self) -> String`
- `fn bounding_boxes(self: &Self) -> Vec<Rect>` - Returns the range's transformed bounding boxes relative to the tree's
- `fn set_start(self: & mut Self, pos: Position<'a>)`
- `fn set_end(self: & mut Self, pos: Position<'a>)`
- `fn to_text_selection(self: &Self) -> TextSelection`
- `fn downgrade(self: &Self) -> WeakRange`
- `fn is_italic(self: &Self) -> RangePropertyValue<bool>`
- `fn text_direction(self: &Self) -> RangePropertyValue<Option<TextDirection>>`
- `fn font_family(self: &Self) -> RangePropertyValue<Option<&'a str>>`
- `fn language(self: &Self) -> RangePropertyValue<Option<&'a str>>`
- `fn font_size(self: &Self) -> RangePropertyValue<Option<f32>>`
- `fn font_weight(self: &Self) -> RangePropertyValue<Option<f32>>`
- `fn background_color(self: &Self) -> RangePropertyValue<Option<Color>>`
- `fn foreground_color(self: &Self) -> RangePropertyValue<Option<Color>>`
- `fn overline(self: &Self) -> RangePropertyValue<Option<TextDecoration>>`
- `fn strikethrough(self: &Self) -> RangePropertyValue<Option<TextDecoration>>`
- `fn underline(self: &Self) -> RangePropertyValue<Option<TextDecoration>>`
- `fn text_align(self: &Self) -> RangePropertyValue<Option<TextAlign>>`
- `fn vertical_offset(self: &Self) -> RangePropertyValue<Option<VerticalOffset>>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit_consumer::text::RangePropertyValue

*Enum*

**Generic Parameters:**
- T

**Variants:**
- `Single(T)`
- `Mixed`

**Methods:**

- `fn map<U, impl FnOnce(T) -> U>(self: Self, f: impl Trait) -> RangePropertyValue<Option<U>>`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## accesskit_consumer::text::WeakRange

*Struct*

**Methods:**

- `fn node_id(self: &Self) -> NodeId`
- `fn start_comparable(self: &Self) -> &(Vec<usize>, usize)`
- `fn end_comparable(self: &Self) -> &(Vec<usize>, usize)`
- `fn upgrade_node<'a>(self: &Self, tree_state: &'a TreeState) -> Option<Node<'a>>`
- `fn upgrade<'a>(self: &Self, tree_state: &'a TreeState) -> Option<Range<'a>>`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`




**parley > style**

# Module: style

## Contents

**Structs**

- [`TextStyle`](#textstyle) - Unresolved styles.

**Enums**

- [`LineHeight`](#lineheight) - The height that this text takes up. The default is `MetricsRelative(1.0)`, which is the given
- [`StyleProperty`](#styleproperty) - Properties that define a style.
- [`WhiteSpaceCollapse`](#whitespacecollapse)

---

## parley::style::LineHeight

*Enum*

The height that this text takes up. The default is `MetricsRelative(1.0)`, which is the given
font's preferred line height.

**Variants:**
- `MetricsRelative(f32)` - The line's height is a multiple of the "line height" defined by the font's metrics--the sum
- `FontSizeRelative(f32)` - Line height specified as a multiple of the font size. This is how the CSS `line-height`
- `Absolute(f32)` - Line height specified in absolute units. This can be useful for ensuring all lines are

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::style::StyleProperty

*Enum*

Properties that define a style.

**Generic Parameters:**
- 'a
- B

**Variants:**
- `FontFamily(FontFamily<'a>)` - CSS `font-family` property value.
- `FontSize(f32)` - Font size.
- `FontWidth(FontWidth)` - Font width.
- `FontStyle(FontStyle)` - Font style.
- `FontWeight(FontWeight)` - Font weight.
- `FontVariations(FontVariations<'a>)` - Font variation settings.
- `FontFeatures(FontFeatures<'a>)` - Font feature settings.
- `Locale(Option<Language>)` - Locale.
- `Brush(B)` - Brush for rendering text.
- `Underline(bool)` - Underline decoration.
- `UnderlineOffset(Option<f32>)` - Offset of the underline decoration.
- `UnderlineSize(Option<f32>)` - Size of the underline decoration.
- `UnderlineBrush(Option<B>)` - Brush for rendering the underline decoration.
- `Strikethrough(bool)` - Strikethrough decoration.
- `StrikethroughOffset(Option<f32>)` - Offset of the strikethrough decoration.
- `StrikethroughSize(Option<f32>)` - Size of the strikethrough decoration.
- `StrikethroughBrush(Option<B>)` - Brush for rendering the strikethrough decoration.
- `LineHeight(LineHeight)` - Line height.
- `WordSpacing(f32)` - Extra spacing between words.
- `LetterSpacing(f32)` - Extra spacing between letters.
- `WordBreak(WordBreak)` - Control over where words can wrap.
- `OverflowWrap(OverflowWrap)` - Control over "emergency" line-breaking.
- `TextWrapMode(TextWrapMode)` - Control over non-"emergency" line-breaking.

**Trait Implementations:**

- **From**
  - `fn from(value: FontStyle) -> Self`
- **From**
  - `fn from(value: &'a [FontFamilyName<'a>]) -> Self`
- **From**
  - `fn from(value: FontFeatures<'a>) -> Self`
- **From**
  - `fn from(value: OverflowWrap) -> Self`
- **From**
  - `fn from(value: FontWidth) -> Self`
- **From**
  - `fn from(value: FontFamily<'a>) -> Self`
- **From**
  - `fn from(value: WordBreak) -> Self`
- **From**
  - `fn from(f: GenericFamily) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: LineHeight) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: FontWeight) -> Self`
- **From**
  - `fn from(value: FontFamilyName<'a>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: TextWrapMode) -> Self`
- **From**
  - `fn from(value: FontVariations<'a>) -> Self`



## parley::style::TextStyle

*Struct*

Unresolved styles.

**Generic Parameters:**
- 'family
- 'settings
- B

**Fields:**
- `font_family: FontFamily<'family>` - CSS `font-family` property value.
- `font_size: f32` - Font size.
- `font_width: FontWidth` - Font width.
- `font_style: FontStyle` - Font style.
- `font_weight: FontWeight` - Font weight.
- `font_variations: FontVariations<'settings>` - Font variation settings.
- `font_features: FontFeatures<'settings>` - Font feature settings.
- `locale: Option<Language>` - Locale.
- `brush: B` - Brush for rendering text.
- `has_underline: bool` - Underline decoration.
- `underline_offset: Option<f32>` - Offset of the underline decoration.
- `underline_size: Option<f32>` - Size of the underline decoration.
- `underline_brush: Option<B>` - Brush for rendering the underline decoration.
- `has_strikethrough: bool` - Strikethrough decoration.
- `strikethrough_offset: Option<f32>` - Offset of the strikethrough decoration.
- `strikethrough_size: Option<f32>` - Size of the strikethrough decoration.
- `strikethrough_brush: Option<B>` - Brush for rendering the strikethrough decoration.
- `line_height: LineHeight` - Line height.
- `word_spacing: f32` - Extra spacing between words.
- `letter_spacing: f32` - Extra spacing between letters.
- `word_break: WordBreak` - Control over where words can wrap.
- `overflow_wrap: OverflowWrap` - Control over "emergency" line-breaking.
- `text_wrap_mode: TextWrapMode` - Control over non-"emergency" line-breaking.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parley::style::WhiteSpaceCollapse

*Enum*

**Variants:**
- `Collapse`
- `Preserve`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`




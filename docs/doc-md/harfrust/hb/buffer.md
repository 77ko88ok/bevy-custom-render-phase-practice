**harfrust > hb > buffer**

# Module: hb::buffer

## Contents

**Structs**

- [`GlyphBuffer`](#glyphbuffer) - A buffer that contains the results of the shaping process.
- [`GlyphFlags`](#glyphflags) - Flags that describe the properties of a glyph.
- [`GlyphInfo`](#glyphinfo) - A glyph info.
- [`GlyphPosition`](#glyphposition) - Holds the positions of the glyph in both horizontal and vertical directions.
- [`UnicodeBuffer`](#unicodebuffer) - A buffer that contains an input string ready for shaping.

**Traits**

- [`SerializerFont`](#serializerfont)

---

## harfrust::hb::buffer::GlyphBuffer

*Struct*

A buffer that contains the results of the shaping process.

**Tuple Struct**: `()`

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the length of the data of the buffer.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the buffer contains no elements.
- `fn glyph_infos(self: &Self) -> &[GlyphInfo]` - Get the glyph infos.
- `fn glyph_positions(self: &Self) -> &[GlyphPosition]` - Get the glyph positions.
- `fn clear(self: Self) -> UnicodeBuffer` - Clears the content of the glyph buffer and returns an empty
- `fn serialize<impl SerializerFont>(self: &Self, font: &impl Trait, flags: SerializeFlags) -> String` - Converts the glyph buffer content into a string.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`



## harfrust::hb::buffer::GlyphFlags

*Struct*

Flags that describe the properties of a glyph.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits_truncate(bits: u32) -> Self` - Creates a `GlyphFlags` from the given bits, ignoring any bits that are not defined.
- `fn to_bits(self: Self) -> u32` - Returns the underlying flag bits.
- `fn is_unsafe_to_break(self: Self) -> bool` - Indicates that if input text is broken at the beginning of the cluster this glyph
- `fn is_unsafe_to_concat(self: Self) -> bool` - Indicates that if input text is changed on one side of the beginning of the cluster
- `fn is_safe_to_insert_tatweel(self: Self) -> bool` - In scripts that use elongation (Arabic, Mongolian, Syriac, etc.), this flag signifies that it is
- `fn contains(self: Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn intersects(self: Self, other: Self) -> bool` - Returns `true` if any of the flags in `other` are contained within `self`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> <Self as >::Output`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`



## harfrust::hb::buffer::GlyphInfo

*Struct*

A glyph info.

Structure that holds information about the glyphs and their relation to
input text.

HarfBuzz calls this `hb_glyph_info_t`. See the [documentation](https://harfbuzz.github.io/harfbuzz-hb-buffer.html#hb-glyph-info-t)
and [source](https://github.com/harfbuzz/harfbuzz/blob/368598b5bd9c37a15cb0fd5438b8e617e254609b/src/hb-buffer.h#L62).

**Fields:**
- `glyph_id: u32` - A selected glyph.
- `cluster: u32` - An index to the start of the grapheme cluster in the original string.

**Methods:**

- `fn flags(self: &Self) -> GlyphFlags` - Returns the flags for this glyph.
- `fn unsafe_to_break(self: &Self) -> bool` - Indicates that if input text is broken at the beginning of the cluster this glyph
- `fn unsafe_to_concat(self: &Self) -> bool` - Indicates that if input text is changed on one side of the beginning of the cluster
- `fn safe_to_insert_tatweel(self: &Self) -> bool` - In scripts that use elongation (Arabic, Mongolian, Syriac, etc.), this flag signifies that it is

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## harfrust::hb::buffer::GlyphPosition

*Struct*

Holds the positions of the glyph in both horizontal and vertical directions.

All positions are relative to the current point.

**Fields:**
- `x_advance: i32` - How much the line advances after drawing this glyph when setting text in
- `y_advance: i32` - How much the line advances after drawing this glyph when setting text in
- `x_offset: i32` - How much the glyph moves on the X-axis before drawing it, this should
- `y_offset: i32` - How much the glyph moves on the Y-axis before drawing it, this should

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## harfrust::hb::buffer::SerializerFont

*Trait*

**Methods:**

- `coords`
- `glyph_names`
- `glyph_metrics`



## harfrust::hb::buffer::UnicodeBuffer

*Struct*

A buffer that contains an input string ready for shaping.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> UnicodeBuffer` - Create a new `UnicodeBuffer`.
- `fn len(self: &Self) -> usize` - Returns the length of the data of the buffer.
- `fn reserve(self: & mut Self, size: usize) -> bool` - Ensures that the buffer can hold at least `size` codepoints.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the buffer contains no elements.
- `fn push_str(self: & mut Self, str: &str)` - Pushes a string to a buffer.
- `fn set_pre_context(self: & mut Self, str: &str)` - Sets the pre-context for this buffer.
- `fn set_pre_context_codepoints(self: & mut Self, codepoints: &[u32])` - Sets the pre-context for this buffer from codepoints.
- `fn set_post_context(self: & mut Self, str: &str)` - Sets the post-context for this buffer.
- `fn set_post_context_codepoints(self: & mut Self, codepoints: &[u32])` - Sets the post-context for this buffer from codepoints.
- `fn push_glyph_infos(self: & mut Self, infos: &[GlyphInfo]) -> bool` - Appends glyph infos to a buffer.
- `fn add(self: & mut Self, codepoint: char, cluster: u32)` - Appends a character to a buffer with the given cluster value.
- `fn set_direction(self: & mut Self, direction: Direction)` - Set the text direction of the `Buffer`'s contents.
- `fn direction(self: &Self) -> Direction` - Returns the `Buffer`'s text direction.
- `fn set_script(self: & mut Self, script: Script)` - Set the script from an ISO15924 tag.
- `fn script(self: &Self) -> Script` - Get the ISO15924 script tag.
- `fn set_language(self: & mut Self, lang: Language)` - Set the buffer language.
- `fn set_not_found_variation_selector_glyph(self: & mut Self, glyph: u32)` - Set the glyph value to replace not-found variation-selector characters with.
- `fn language(self: &Self) -> Option<Language>` - Get the buffer language.
- `fn guess_segment_properties(self: & mut Self)` - Guess the segment properties (direction, language, script) for the
- `fn set_flags(self: & mut Self, flags: BufferFlags)` - Set the flags for this buffer.
- `fn flags(self: &Self) -> BufferFlags` - Get the flags for this buffer.
- `fn set_cluster_level(self: & mut Self, cluster_level: BufferClusterLevel)` - Set the cluster level of the buffer.
- `fn cluster_level(self: &Self) -> BufferClusterLevel` - Retrieve the cluster level of the buffer.
- `fn reset_clusters(self: & mut Self)` - Resets clusters.
- `fn clear(self: & mut Self)` - Clear the contents of the buffer.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> UnicodeBuffer`




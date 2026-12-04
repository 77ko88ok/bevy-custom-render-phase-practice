**read_fonts > tables > os2**

# Module: tables::os2

## Contents

**Structs**

- [`Os2`](#os2) - [`OS/2`](https://docs.microsoft.com/en-us/typography/opentype/spec/os2)
- [`SelectionFlags`](#selectionflags) - OS/2 [selection flags](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#fsselection)

**Statics**

- [`OS2_UNICODE_RANGES`](#os2_unicode_ranges)

---

## read_fonts::tables::os2::OS2_UNICODE_RANGES

*Static*

```rust
static OS2_UNICODE_RANGES: [(u32, u32, u8); 169]
```



## read_fonts::tables::os2::Os2

*Struct*

[`OS/2`](https://docs.microsoft.com/en-us/typography/opentype/spec/os2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16`
- `fn x_avg_char_width(self: &Self) -> i16` - [Average weighted escapement](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#xavgcharwidth).
- `fn us_weight_class(self: &Self) -> u16` - [Weight class](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#usweightclass).
- `fn us_width_class(self: &Self) -> u16` - [Width class](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#uswidthclass).
- `fn fs_type(self: &Self) -> u16` - [Type flags](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#fstype).
- `fn y_subscript_x_size(self: &Self) -> i16` - The recommended horizontal size in font design units for subscripts for
- `fn y_subscript_y_size(self: &Self) -> i16` - The recommended vertical size in font design units for subscripts for
- `fn y_subscript_x_offset(self: &Self) -> i16` - The recommended horizontal offset in font design units for subscripts
- `fn y_subscript_y_offset(self: &Self) -> i16` - The recommended vertical offset in font design units for subscripts
- `fn y_superscript_x_size(self: &Self) -> i16` - The recommended horizontal size in font design units for superscripts
- `fn y_superscript_y_size(self: &Self) -> i16` - The recommended vertical size in font design units for superscripts
- `fn y_superscript_x_offset(self: &Self) -> i16` - The recommended horizontal offset in font design units for superscripts
- `fn y_superscript_y_offset(self: &Self) -> i16` - The recommended vertical offset in font design units for superscripts
- `fn y_strikeout_size(self: &Self) -> i16` - Thickness of the strikeout stroke in font design units.
- `fn y_strikeout_position(self: &Self) -> i16` - The position of the top of the strikeout stroke relative to the
- `fn s_family_class(self: &Self) -> i16` - [Font-family class and subclass](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#sfamilyclass).
- `fn panose_10(self: &Self) -> &'a [u8]` - [PANOSE classification number](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#panose).
- `fn ul_unicode_range_1(self: &Self) -> u32` - [Unicode Character Range](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#ulunicoderange1-bits-031ulunicoderange2-bits-3263ulunicoderange3-bits-6495ulunicoderange4-bits-96127).
- `fn ul_unicode_range_2(self: &Self) -> u32` - Unicode Character Range (bits 32-63).
- `fn ul_unicode_range_3(self: &Self) -> u32` - Unicode Character Range (bits 64-95).
- `fn ul_unicode_range_4(self: &Self) -> u32` - Unicode Character Range (bits 96-127).
- `fn ach_vend_id(self: &Self) -> Tag` - [Font Vendor Identification](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#achvendid).
- `fn fs_selection(self: &Self) -> SelectionFlags` - [Font selection flags](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#fsselection).
- `fn us_first_char_index(self: &Self) -> u16` - The minimum Unicode index (character code) in this font.
- `fn us_last_char_index(self: &Self) -> u16` - The maximum Unicode index (character code) in this font.
- `fn s_typo_ascender(self: &Self) -> i16` - The typographic ascender for this font.
- `fn s_typo_descender(self: &Self) -> i16` - The typographic descender for this font.
- `fn s_typo_line_gap(self: &Self) -> i16` - The typographic line gap for this font.
- `fn us_win_ascent(self: &Self) -> u16` - The “Windows ascender” metric.
- `fn us_win_descent(self: &Self) -> u16` - The “Windows descender” metric.
- `fn ul_code_page_range_1(self: &Self) -> Option<u32>` - Code page character range bits 0-31.
- `fn ul_code_page_range_2(self: &Self) -> Option<u32>` - Code page character range bits 32-63.
- `fn sx_height(self: &Self) -> Option<i16>` - This metric specifies the distance between the baseline and the
- `fn s_cap_height(self: &Self) -> Option<i16>` - This metric specifies the distance between the baseline and the
- `fn us_default_char(self: &Self) -> Option<u16>` - This is the Unicode codepoint, in UTF-16 encoding, of a character that
- `fn us_break_char(self: &Self) -> Option<u16>` - This is the Unicode codepoint, in UTF-16 encoding, of a character that
- `fn us_max_context(self: &Self) -> Option<u16>` - This field is used for fonts with multiple optical styles.
- `fn us_lower_optical_point_size(self: &Self) -> Option<u16>` - This field is used for fonts with multiple optical styles.
- `fn us_upper_optical_point_size(self: &Self) -> Option<u16>` - This field is used for fonts with multiple optical styles.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn x_avg_char_width_byte_range(self: &Self) -> Range<usize>`
- `fn us_weight_class_byte_range(self: &Self) -> Range<usize>`
- `fn us_width_class_byte_range(self: &Self) -> Range<usize>`
- `fn fs_type_byte_range(self: &Self) -> Range<usize>`
- `fn y_subscript_x_size_byte_range(self: &Self) -> Range<usize>`
- `fn y_subscript_y_size_byte_range(self: &Self) -> Range<usize>`
- `fn y_subscript_x_offset_byte_range(self: &Self) -> Range<usize>`
- `fn y_subscript_y_offset_byte_range(self: &Self) -> Range<usize>`
- `fn y_superscript_x_size_byte_range(self: &Self) -> Range<usize>`
- `fn y_superscript_y_size_byte_range(self: &Self) -> Range<usize>`
- `fn y_superscript_x_offset_byte_range(self: &Self) -> Range<usize>`
- `fn y_superscript_y_offset_byte_range(self: &Self) -> Range<usize>`
- `fn y_strikeout_size_byte_range(self: &Self) -> Range<usize>`
- `fn y_strikeout_position_byte_range(self: &Self) -> Range<usize>`
- `fn s_family_class_byte_range(self: &Self) -> Range<usize>`
- `fn panose_10_byte_range(self: &Self) -> Range<usize>`
- `fn ul_unicode_range_1_byte_range(self: &Self) -> Range<usize>`
- `fn ul_unicode_range_2_byte_range(self: &Self) -> Range<usize>`
- `fn ul_unicode_range_3_byte_range(self: &Self) -> Range<usize>`
- `fn ul_unicode_range_4_byte_range(self: &Self) -> Range<usize>`
- `fn ach_vend_id_byte_range(self: &Self) -> Range<usize>`
- `fn fs_selection_byte_range(self: &Self) -> Range<usize>`
- `fn us_first_char_index_byte_range(self: &Self) -> Range<usize>`
- `fn us_last_char_index_byte_range(self: &Self) -> Range<usize>`
- `fn s_typo_ascender_byte_range(self: &Self) -> Range<usize>`
- `fn s_typo_descender_byte_range(self: &Self) -> Range<usize>`
- `fn s_typo_line_gap_byte_range(self: &Self) -> Range<usize>`
- `fn us_win_ascent_byte_range(self: &Self) -> Range<usize>`
- `fn us_win_descent_byte_range(self: &Self) -> Range<usize>`
- `fn ul_code_page_range_1_byte_range(self: &Self) -> Range<usize>`
- `fn ul_code_page_range_2_byte_range(self: &Self) -> Range<usize>`
- `fn sx_height_byte_range(self: &Self) -> Range<usize>`
- `fn s_cap_height_byte_range(self: &Self) -> Range<usize>`
- `fn us_default_char_byte_range(self: &Self) -> Range<usize>`
- `fn us_break_char_byte_range(self: &Self) -> Range<usize>`
- `fn us_max_context_byte_range(self: &Self) -> Range<usize>`
- `fn us_lower_optical_point_size_byte_range(self: &Self) -> Range<usize>`
- `fn us_upper_optical_point_size_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::os2::SelectionFlags

*Struct*

OS/2 [selection flags](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#fsselection)

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u16` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u16) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** Copy, Eq, Zeroable, AnyBitPattern

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: SelectionFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`




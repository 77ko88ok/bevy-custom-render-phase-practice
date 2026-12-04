**read_fonts > tables > cpal > Cpal**

# Module: tables::cpal::Cpal

## Contents

**Functions**

- [`color_records_array_offset`](#color_records_array_offset) - Offset from the beginning of CPAL table to the first
- [`palette_entry_labels_array_offset`](#palette_entry_labels_array_offset) - Offset from the beginning of CPAL table to the [Palette Entry Labels Array][].
- [`palette_labels_array_offset`](#palette_labels_array_offset) - Offset from the beginning of CPAL table to the [Palette Labels Array][].
- [`palette_types_array_offset`](#palette_types_array_offset) - Offset from the beginning of CPAL table to the [Palette Types Array][].

---

## read_fonts::tables::cpal::Cpal::color_records_array_offset

*Function*

Offset from the beginning of CPAL table to the first
ColorRecord.

```rust
fn color_records_array_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::cpal::Cpal::palette_entry_labels_array_offset

*Function*

Offset from the beginning of CPAL table to the [Palette Entry Labels Array][].

This is an array of 'name' table IDs (typically in the font-specific name
ID range) that specify user interface strings associated with  each palette
entry, e.g. “Outline”, “Fill”. This set of palette entry labels applies
to all palettes in the font. Use  0xFFFF if no name ID is provided for a
palette entry.

[Palette Entry Labels Array]: https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-entry-label-array

```rust
fn palette_entry_labels_array_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::cpal::Cpal::palette_labels_array_offset

*Function*

Offset from the beginning of CPAL table to the [Palette Labels Array][].

This is an array of 'name' table IDs (typically in the font-specific name
ID range) that specify user interface strings associated with  each palette.
Use 0xFFFF if no name ID is provided for a palette.

[Palette Labels Array]: https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-labels-array

```rust
fn palette_labels_array_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::cpal::Cpal::palette_types_array_offset

*Function*

Offset from the beginning of CPAL table to the [Palette Types Array][].

This is an array of 32-bit flag fields that describe properties of each palette.

[Palette Types Array]: https://learn.microsoft.com/en-us/typography/opentype/spec/cpal#palette-type-array

```rust
fn palette_types_array_offset(self: &Self) -> Option<Nullable<Offset32>>
```




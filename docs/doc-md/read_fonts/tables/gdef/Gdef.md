**read_fonts > tables > gdef > Gdef**

# Module: tables::gdef::Gdef

## Contents

**Functions**

- [`attach_list_offset`](#attach_list_offset) - Offset to attachment point list table, from beginning of GDEF
- [`glyph_class_def_offset`](#glyph_class_def_offset) - Offset to class definition table for glyph type, from beginning
- [`item_var_store_offset`](#item_var_store_offset) - Offset to the Item Variation Store table, from beginning of
- [`lig_caret_list_offset`](#lig_caret_list_offset) - Offset to ligature caret list table, from beginning of GDEF
- [`mark_attach_class_def_offset`](#mark_attach_class_def_offset) - Offset to class definition table for mark attachment type, from
- [`mark_glyph_sets_def_offset`](#mark_glyph_sets_def_offset) - Offset to the table of mark glyph set definitions, from

---

## read_fonts::tables::gdef::Gdef::attach_list_offset

*Function*

Offset to attachment point list table, from beginning of GDEF
header (may be NULL)

```rust
fn attach_list_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::gdef::Gdef::glyph_class_def_offset

*Function*

Offset to class definition table for glyph type, from beginning
of GDEF header (may be NULL)

```rust
fn glyph_class_def_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::gdef::Gdef::item_var_store_offset

*Function*

Offset to the Item Variation Store table, from beginning of
GDEF header (may be NULL)

```rust
fn item_var_store_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::gdef::Gdef::lig_caret_list_offset

*Function*

Offset to ligature caret list table, from beginning of GDEF
header (may be NULL)

```rust
fn lig_caret_list_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::gdef::Gdef::mark_attach_class_def_offset

*Function*

Offset to class definition table for mark attachment type, from
beginning of GDEF header (may be NULL)

```rust
fn mark_attach_class_def_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::gdef::Gdef::mark_glyph_sets_def_offset

*Function*

Offset to the table of mark glyph set definitions, from
beginning of GDEF header (may be NULL)

```rust
fn mark_glyph_sets_def_offset(self: &Self) -> Option<Nullable<Offset16>>
```




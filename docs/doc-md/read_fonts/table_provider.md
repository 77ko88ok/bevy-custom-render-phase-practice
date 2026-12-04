**read_fonts > table_provider**

# Module: table_provider

## Contents

**Traits**

- [`TableProvider`](#tableprovider) - An interface for accessing tables from a font (or font-like object)
- [`TopLevelTable`](#topleveltable) - A table that has an associated tag.

---

## read_fonts::table_provider::TableProvider

*Trait*

An interface for accessing tables from a font (or font-like object)

**Methods:**

- `data_for_tag`
- `expect_data_for_tag`
- `expect_table`
- `head`
- `name`
- `hhea`
- `vhea`
- `hmtx`
- `hdmx`
- `vmtx`
- `vorg`
- `fvar`
- `avar`
- `hvar`
- `vvar`
- `mvar`
- `maxp`
- `os2`
- `post`
- `gasp`
- `loca`: is_long can be optionally provided, if known, otherwise we look it up in head.
- `glyf`
- `gvar`
- `cvt`: Returns the array of entries for the control value table which is used
- `cvar`
- `cff`
- `cff2`
- `cmap`
- `gdef`
- `gpos`
- `gsub`
- `feat`
- `ltag`
- `ankr`
- `trak`
- `morx`
- `kerx`
- `kern`
- `colr`
- `cpal`
- `cblc`
- `cbdt`
- `eblc`
- `ebdt`
- `sbix`
- `stat`
- `svg`
- `varc`
- `meta`
- `base`
- `dsig`



## read_fonts::table_provider::TopLevelTable

*Trait*

A table that has an associated tag.

This is true of top-level tables, but not their various subtables.

**Methods:**

- `TAG`: The table's tag.




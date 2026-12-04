**read_fonts > tables > gdef > LigCaretList**

# Module: tables::gdef::LigCaretList

## Contents

**Functions**

- [`coverage_offset`](#coverage_offset) - Offset to Coverage table - from beginning of LigCaretList table
- [`lig_glyph_offsets`](#lig_glyph_offsets) - Array of offsets to LigGlyph tables, from beginning of

---

## read_fonts::tables::gdef::LigCaretList::coverage_offset

*Function*

Offset to Coverage table - from beginning of LigCaretList table

```rust
fn coverage_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gdef::LigCaretList::lig_glyph_offsets

*Function*

Array of offsets to LigGlyph tables, from beginning of
LigCaretList table —in Coverage Index order

```rust
fn lig_glyph_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```




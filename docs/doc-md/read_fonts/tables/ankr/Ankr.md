**read_fonts > tables > ankr > Ankr**

# Module: tables::ankr::Ankr

## Contents

**Functions**

- [`lookup_table_offset`](#lookup_table_offset) - Offset to the table's lookup table; currently this is always `0x0000000C`.

---

## read_fonts::tables::ankr::Ankr::lookup_table_offset

*Function*

Offset to the table's lookup table; currently this is always `0x0000000C`.

Lookup values are two byte offsets into the glyph data table.

```rust
fn lookup_table_offset(self: &Self) -> Offset32
```




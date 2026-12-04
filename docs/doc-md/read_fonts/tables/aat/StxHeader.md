**read_fonts > tables > aat > StxHeader**

# Module: tables::aat::StxHeader

## Contents

**Functions**

- [`class_table_offset`](#class_table_offset) - Byte offset from the beginning of the state table to the class subtable.
- [`entry_table_offset`](#entry_table_offset) - Byte offset from the beginning of the state table to the entry subtable.
- [`state_array_offset`](#state_array_offset) - Byte offset from the beginning of the state table to the state array.

---

## read_fonts::tables::aat::StxHeader::class_table_offset

*Function*

Byte offset from the beginning of the state table to the class subtable.

```rust
fn class_table_offset(self: &Self) -> Offset32
```



## read_fonts::tables::aat::StxHeader::entry_table_offset

*Function*

Byte offset from the beginning of the state table to the entry subtable.

```rust
fn entry_table_offset(self: &Self) -> Offset32
```



## read_fonts::tables::aat::StxHeader::state_array_offset

*Function*

Byte offset from the beginning of the state table to the state array.

```rust
fn state_array_offset(self: &Self) -> Offset32
```




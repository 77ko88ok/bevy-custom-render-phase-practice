**read_fonts > tables > gdef > AttachList**

# Module: tables::gdef::AttachList

## Contents

**Functions**

- [`attach_point_offsets`](#attach_point_offsets) - Array of offsets to AttachPoint tables-from beginning of
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table - from beginning of AttachList table

---

## read_fonts::tables::gdef::AttachList::attach_point_offsets

*Function*

Array of offsets to AttachPoint tables-from beginning of
AttachList table-in Coverage Index order

```rust
fn attach_point_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



## read_fonts::tables::gdef::AttachList::coverage_offset

*Function*

Offset to Coverage table - from beginning of AttachList table

```rust
fn coverage_offset(self: &Self) -> Offset16
```




**read_fonts > tables > hvar > Hvar**

# Module: tables::hvar::Hvar

## Contents

**Functions**

- [`advance_width_mapping_offset`](#advance_width_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for advance widths (may be NULL).
- [`item_variation_store_offset`](#item_variation_store_offset) - Offset in bytes from the start of this table to the item variation store table.
- [`lsb_mapping_offset`](#lsb_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for left side bearings (may be NULL).
- [`rsb_mapping_offset`](#rsb_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for right side bearings (may be NULL).

---

## read_fonts::tables::hvar::Hvar::advance_width_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for advance widths (may be NULL).

```rust
fn advance_width_mapping_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::hvar::Hvar::item_variation_store_offset

*Function*

Offset in bytes from the start of this table to the item variation store table.

```rust
fn item_variation_store_offset(self: &Self) -> Offset32
```



## read_fonts::tables::hvar::Hvar::lsb_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for left side bearings (may be NULL).

```rust
fn lsb_mapping_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::hvar::Hvar::rsb_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for right side bearings (may be NULL).

```rust
fn rsb_mapping_offset(self: &Self) -> Nullable<Offset32>
```




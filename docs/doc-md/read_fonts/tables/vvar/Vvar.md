**read_fonts > tables > vvar > Vvar**

# Module: tables::vvar::Vvar

## Contents

**Functions**

- [`advance_height_mapping_offset`](#advance_height_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for advance heights (may be NULL).
- [`bsb_mapping_offset`](#bsb_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for bottom side bearings (may be NULL).
- [`item_variation_store_offset`](#item_variation_store_offset) - Offset in bytes from the start of this table to the item variation store table.
- [`tsb_mapping_offset`](#tsb_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for top side bearings (may be NULL).
- [`v_org_mapping_offset`](#v_org_mapping_offset) - Offset in bytes from the start of this table to the delta-set index mapping for Y coordinates of vertical origins (may be NULL).

---

## read_fonts::tables::vvar::Vvar::advance_height_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for advance heights (may be NULL).

```rust
fn advance_height_mapping_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::vvar::Vvar::bsb_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for bottom side bearings (may be NULL).

```rust
fn bsb_mapping_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::vvar::Vvar::item_variation_store_offset

*Function*

Offset in bytes from the start of this table to the item variation store table.

```rust
fn item_variation_store_offset(self: &Self) -> Offset32
```



## read_fonts::tables::vvar::Vvar::tsb_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for top side bearings (may be NULL).

```rust
fn tsb_mapping_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::vvar::Vvar::v_org_mapping_offset

*Function*

Offset in bytes from the start of this table to the delta-set index mapping for Y coordinates of vertical origins (may be NULL).

```rust
fn v_org_mapping_offset(self: &Self) -> Nullable<Offset32>
```




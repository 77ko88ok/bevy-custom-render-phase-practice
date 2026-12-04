**read_fonts > tables > mvar > Mvar**

# Module: tables::mvar::Mvar

## Contents

**Functions**

- [`item_variation_store_offset`](#item_variation_store_offset) - Offset in bytes from the start of this table to the item variation store table. If valueRecordCount is zero, set to zero; if valueRecordCount is greater than zero, must be greater than zero.

---

## read_fonts::tables::mvar::Mvar::item_variation_store_offset

*Function*

Offset in bytes from the start of this table to the item variation store table. If valueRecordCount is zero, set to zero; if valueRecordCount is greater than zero, must be greater than zero.

```rust
fn item_variation_store_offset(self: &Self) -> Nullable<Offset16>
```




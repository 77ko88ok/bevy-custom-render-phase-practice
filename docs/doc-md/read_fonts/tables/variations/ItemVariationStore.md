**read_fonts > tables > variations > ItemVariationStore**

# Module: tables::variations::ItemVariationStore

## Contents

**Functions**

- [`item_variation_data_offsets`](#item_variation_data_offsets) - Offsets in bytes from the start of the item variation store to
- [`variation_region_list_offset`](#variation_region_list_offset) - Offset in bytes from the start of the item variation store to

---

## read_fonts::tables::variations::ItemVariationStore::item_variation_data_offsets

*Function*

Offsets in bytes from the start of the item variation store to
each item variation data subtable.

```rust
fn item_variation_data_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset32>>]
```



## read_fonts::tables::variations::ItemVariationStore::variation_region_list_offset

*Function*

Offset in bytes from the start of the item variation store to
the variation region list.

```rust
fn variation_region_list_offset(self: &Self) -> Offset32
```




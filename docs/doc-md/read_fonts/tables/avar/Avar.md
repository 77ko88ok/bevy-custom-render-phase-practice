**read_fonts > tables > avar > Avar**

# Module: tables::avar::Avar

## Contents

**Functions**

- [`axis_index_map_offset`](#axis_index_map_offset) - Offset to DeltaSetIndexMap table (may be NULL).
- [`var_store_offset`](#var_store_offset) - Offset to ItemVariationStore (may be NULL).

---

## read_fonts::tables::avar::Avar::axis_index_map_offset

*Function*

Offset to DeltaSetIndexMap table (may be NULL).

```rust
fn axis_index_map_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::avar::Avar::var_store_offset

*Function*

Offset to ItemVariationStore (may be NULL).

```rust
fn var_store_offset(self: &Self) -> Option<Nullable<Offset32>>
```




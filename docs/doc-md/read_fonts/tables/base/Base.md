**read_fonts > tables > base > Base**

# Module: tables::base::Base

## Contents

**Functions**

- [`horiz_axis_offset`](#horiz_axis_offset) - Offset to horizontal Axis table, from beginning of BASE table (may be NULL)
- [`item_var_store_offset`](#item_var_store_offset) - Offset to Item Variation Store table, from beginning of BASE table (may be null)
- [`vert_axis_offset`](#vert_axis_offset) - Offset to vertical Axis table, from beginning of BASE table (may be NULL)

---

## read_fonts::tables::base::Base::horiz_axis_offset

*Function*

Offset to horizontal Axis table, from beginning of BASE table (may be NULL)

```rust
fn horiz_axis_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::base::Base::item_var_store_offset

*Function*

Offset to Item Variation Store table, from beginning of BASE table (may be null)

```rust
fn item_var_store_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::base::Base::vert_axis_offset

*Function*

Offset to vertical Axis table, from beginning of BASE table (may be NULL)

```rust
fn vert_axis_offset(self: &Self) -> Nullable<Offset16>
```




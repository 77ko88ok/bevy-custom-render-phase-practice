**read_fonts > tables > base > BaseValues**

# Module: tables::base::BaseValues

## Contents

**Functions**

- [`base_coord_offsets`](#base_coord_offsets) - Array of offsets to BaseCoord tables, from beginning of

---

## read_fonts::tables::base::BaseValues::base_coord_offsets

*Function*

Array of offsets to BaseCoord tables, from beginning of
BaseValues table — order matches baselineTags array in the
BaseTagList

```rust
fn base_coord_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```




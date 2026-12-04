**read_fonts > tables > base > MinMax**

# Module: tables::base::MinMax

## Contents

**Functions**

- [`max_coord_offset`](#max_coord_offset) - Offset to BaseCoord table that defines maximum extent value,
- [`min_coord_offset`](#min_coord_offset) - Offset to BaseCoord table that defines the minimum extent

---

## read_fonts::tables::base::MinMax::max_coord_offset

*Function*

Offset to BaseCoord table that defines maximum extent value,
from the beginning of MinMax table (may be NULL)

```rust
fn max_coord_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::base::MinMax::min_coord_offset

*Function*

Offset to BaseCoord table that defines the minimum extent
value, from the beginning of MinMax table (may be NULL)

```rust
fn min_coord_offset(self: &Self) -> Nullable<Offset16>
```




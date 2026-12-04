**read_fonts > tables > base > BaseCoordFormat3**

# Module: tables::base::BaseCoordFormat3

## Contents

**Functions**

- [`device_offset`](#device_offset) - Offset to Device table (non-variable font) / Variation Index

---

## read_fonts::tables::base::BaseCoordFormat3::device_offset

*Function*

Offset to Device table (non-variable font) / Variation Index
table (variable font) for X or Y value, from beginning of
BaseCoord table (may be NULL).

```rust
fn device_offset(self: &Self) -> Nullable<Offset16>
```




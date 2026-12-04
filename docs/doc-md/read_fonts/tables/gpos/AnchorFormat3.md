**read_fonts > tables > gpos > AnchorFormat3**

# Module: tables::gpos::AnchorFormat3

## Contents

**Functions**

- [`x_device_offset`](#x_device_offset) - Offset to Device table (non-variable font) / VariationIndex
- [`y_device_offset`](#y_device_offset) - Offset to Device table (non-variable font) / VariationIndex

---

## read_fonts::tables::gpos::AnchorFormat3::x_device_offset

*Function*

Offset to Device table (non-variable font) / VariationIndex
table (variable font) for X coordinate, from beginning of
Anchor table (may be NULL)

```rust
fn x_device_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::gpos::AnchorFormat3::y_device_offset

*Function*

Offset to Device table (non-variable font) / VariationIndex
table (variable font) for Y coordinate, from beginning of
Anchor table (may be NULL)

```rust
fn y_device_offset(self: &Self) -> Nullable<Offset16>
```




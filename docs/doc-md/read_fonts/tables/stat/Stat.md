**read_fonts > tables > stat > Stat**

# Module: tables::stat::Stat

## Contents

**Functions**

- [`design_axes_offset`](#design_axes_offset) - Offset in bytes from the beginning of the STAT table to the
- [`offset_to_axis_value_offsets`](#offset_to_axis_value_offsets) - Offset in bytes from the beginning of the STAT table to the

---

## read_fonts::tables::stat::Stat::design_axes_offset

*Function*

Offset in bytes from the beginning of the STAT table to the
start of the design axes array. If designAxisCount is zero, set
to zero; if designAxisCount is greater than zero, must be
greater than zero.

```rust
fn design_axes_offset(self: &Self) -> Offset32
```



## read_fonts::tables::stat::Stat::offset_to_axis_value_offsets

*Function*

Offset in bytes from the beginning of the STAT table to the
start of the design axes value offsets array. If axisValueCount
is zero, set to zero; if axisValueCount is greater than zero,
must be greater than zero.

```rust
fn offset_to_axis_value_offsets(self: &Self) -> Nullable<Offset32>
```




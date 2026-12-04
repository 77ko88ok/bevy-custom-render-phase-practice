**read_fonts > tables > stat > AxisValueArray**

# Module: tables::stat::AxisValueArray

## Contents

**Functions**

- [`axis_value_offsets`](#axis_value_offsets) - Array of offsets to axis value tables, in bytes from the start

---

## read_fonts::tables::stat::AxisValueArray::axis_value_offsets

*Function*

Array of offsets to axis value tables, in bytes from the start
of the axis value offsets array.

```rust
fn axis_value_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```




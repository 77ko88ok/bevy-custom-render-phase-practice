**read_fonts > tables > fvar > Fvar**

# Module: tables::fvar::Fvar

## Contents

**Functions**

- [`axis_instance_arrays_offset`](#axis_instance_arrays_offset) - Offset in bytes from the beginning of the table to the start of the VariationAxisRecord array. The

---

## read_fonts::tables::fvar::Fvar::axis_instance_arrays_offset

*Function*

Offset in bytes from the beginning of the table to the start of the VariationAxisRecord array. The
InstanceRecord array directly follows.

```rust
fn axis_instance_arrays_offset(self: &Self) -> Offset16
```




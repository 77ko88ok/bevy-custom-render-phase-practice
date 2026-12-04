**read_fonts > tables > sbix > Sbix**

# Module: tables::sbix::Sbix

## Contents

**Functions**

- [`strike_offsets`](#strike_offsets) - Offsets from the beginning of the 'sbix' table to data for each individual bitmap strike.

---

## read_fonts::tables::sbix::Sbix::strike_offsets

*Function*

Offsets from the beginning of the 'sbix' table to data for each individual bitmap strike.

```rust
fn strike_offsets(self: &Self) -> &'a [BigEndian<Offset32>]
```




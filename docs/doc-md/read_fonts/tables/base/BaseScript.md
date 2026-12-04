**read_fonts > tables > base > BaseScript**

# Module: tables::base::BaseScript

## Contents

**Functions**

- [`base_values_offset`](#base_values_offset) - Offset to BaseValues table, from beginning of BaseScript table (may be NULL)
- [`default_min_max_offset`](#default_min_max_offset) - Offset to MinMax table, from beginning of BaseScript table (may be NULL)

---

## read_fonts::tables::base::BaseScript::base_values_offset

*Function*

Offset to BaseValues table, from beginning of BaseScript table (may be NULL)

```rust
fn base_values_offset(self: &Self) -> Nullable<Offset16>
```



## read_fonts::tables::base::BaseScript::default_min_max_offset

*Function*

Offset to MinMax table, from beginning of BaseScript table (may be NULL)

```rust
fn default_min_max_offset(self: &Self) -> Nullable<Offset16>
```




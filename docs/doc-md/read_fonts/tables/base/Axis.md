**read_fonts > tables > base > Axis**

# Module: tables::base::Axis

## Contents

**Functions**

- [`base_script_list_offset`](#base_script_list_offset) - Offset to BaseScriptList table, from beginning of Axis table
- [`base_tag_list_offset`](#base_tag_list_offset) - Offset to BaseTagList table, from beginning of Axis table (may

---

## read_fonts::tables::base::Axis::base_script_list_offset

*Function*

Offset to BaseScriptList table, from beginning of Axis table

```rust
fn base_script_list_offset(self: &Self) -> Offset16
```



## read_fonts::tables::base::Axis::base_tag_list_offset

*Function*

Offset to BaseTagList table, from beginning of Axis table (may
be NULL)

```rust
fn base_tag_list_offset(self: &Self) -> Nullable<Offset16>
```




**read_fonts > tables > gpos > Gpos**

# Module: tables::gpos::Gpos

## Contents

**Functions**

- [`feature_list_offset`](#feature_list_offset) - Offset to FeatureList table, from beginning of GPOS table
- [`feature_variations_offset`](#feature_variations_offset)
- [`lookup_list_offset`](#lookup_list_offset) - Offset to LookupList table, from beginning of GPOS table
- [`script_list_offset`](#script_list_offset) - Offset to ScriptList table, from beginning of GPOS table

---

## read_fonts::tables::gpos::Gpos::feature_list_offset

*Function*

Offset to FeatureList table, from beginning of GPOS table

```rust
fn feature_list_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gpos::Gpos::feature_variations_offset

*Function*

```rust
fn feature_variations_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::gpos::Gpos::lookup_list_offset

*Function*

Offset to LookupList table, from beginning of GPOS table

```rust
fn lookup_list_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gpos::Gpos::script_list_offset

*Function*

Offset to ScriptList table, from beginning of GPOS table

```rust
fn script_list_offset(self: &Self) -> Offset16
```




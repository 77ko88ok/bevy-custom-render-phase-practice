**read_fonts > tables > gsub > Gsub**

# Module: tables::gsub::Gsub

## Contents

**Functions**

- [`feature_list_offset`](#feature_list_offset) - Offset to FeatureList table, from beginning of GSUB table
- [`feature_variations_offset`](#feature_variations_offset) - Offset to FeatureVariations table, from beginning of the GSUB
- [`lookup_list_offset`](#lookup_list_offset) - Offset to LookupList table, from beginning of GSUB table
- [`script_list_offset`](#script_list_offset) - Offset to ScriptList table, from beginning of GSUB table

---

## read_fonts::tables::gsub::Gsub::feature_list_offset

*Function*

Offset to FeatureList table, from beginning of GSUB table

```rust
fn feature_list_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gsub::Gsub::feature_variations_offset

*Function*

Offset to FeatureVariations table, from beginning of the GSUB
table (may be NULL)

```rust
fn feature_variations_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::gsub::Gsub::lookup_list_offset

*Function*

Offset to LookupList table, from beginning of GSUB table

```rust
fn lookup_list_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gsub::Gsub::script_list_offset

*Function*

Offset to ScriptList table, from beginning of GSUB table

```rust
fn script_list_offset(self: &Self) -> Offset16
```




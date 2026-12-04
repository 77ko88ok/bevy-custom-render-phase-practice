**read_fonts > tables > colr > Colr**

# Module: tables::colr::Colr

## Contents

**Functions**

- [`base_glyph_list_offset`](#base_glyph_list_offset) - Offset to BaseGlyphList table.
- [`base_glyph_records_offset`](#base_glyph_records_offset) - Offset to baseGlyphRecords array (may be NULL).
- [`clip_list_offset`](#clip_list_offset) - Offset to ClipList table (may be NULL).
- [`item_variation_store_offset`](#item_variation_store_offset) - Offset to ItemVariationStore (may be NULL).
- [`layer_list_offset`](#layer_list_offset) - Offset to LayerList table (may be NULL).
- [`layer_records_offset`](#layer_records_offset) - Offset to layerRecords array (may be NULL).
- [`v0_layer`](#v0_layer) - Returns the COLRv0 layer at the given index.
- [`var_index_map_offset`](#var_index_map_offset) - Offset to DeltaSetIndexMap table (may be NULL).

---

## read_fonts::tables::colr::Colr::base_glyph_list_offset

*Function*

Offset to BaseGlyphList table.

```rust
fn base_glyph_list_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::colr::Colr::base_glyph_records_offset

*Function*

Offset to baseGlyphRecords array (may be NULL).

```rust
fn base_glyph_records_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::colr::Colr::clip_list_offset

*Function*

Offset to ClipList table (may be NULL).

```rust
fn clip_list_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::colr::Colr::item_variation_store_offset

*Function*

Offset to ItemVariationStore (may be NULL).

```rust
fn item_variation_store_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::colr::Colr::layer_list_offset

*Function*

Offset to LayerList table (may be NULL).

```rust
fn layer_list_offset(self: &Self) -> Option<Nullable<Offset32>>
```



## read_fonts::tables::colr::Colr::layer_records_offset

*Function*

Offset to layerRecords array (may be NULL).

```rust
fn layer_records_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::colr::Colr::v0_layer

*Function*

Returns the COLRv0 layer at the given index.

The layer is represented by a tuple containing the glyph identifier of
the associated outline and the palette color index.

```rust
fn v0_layer(self: &Self, index: usize) -> Result<(GlyphId16, u16), ReadError>
```



## read_fonts::tables::colr::Colr::var_index_map_offset

*Function*

Offset to DeltaSetIndexMap table (may be NULL).

```rust
fn var_index_map_offset(self: &Self) -> Option<Nullable<Offset32>>
```




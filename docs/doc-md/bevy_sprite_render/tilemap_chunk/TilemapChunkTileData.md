**bevy_sprite_render > tilemap_chunk > TilemapChunkTileData**

# Module: tilemap_chunk::TilemapChunkTileData

## Contents

**Functions**

- [`from_y_down_tiles`](#from_y_down_tiles) - Creates a [`TilemapChunkTileData`] by converting tile data from Y-down format to Y-up format.

---

## bevy_sprite_render::tilemap_chunk::TilemapChunkTileData::from_y_down_tiles

*Function*

Creates a [`TilemapChunkTileData`] by converting tile data from Y-down format to Y-up format.

```rust
fn from_y_down_tiles(chunk_size: UVec2, data: Vec<Option<TileData>>) -> Self
```




# lewton

A `vorbis` decoder, written in Rust.

If you "just" want to decode `ogg/vorbis` files, take a look into
the `inside_ogg` module (make sure you haven't disabled the `ogg` feature).

For lower level, per-packet usage, you can have a look at the `audio` and `header`
modules.

## Modules

### [`lewton`](lewton.md)

*1 enum, 4 modules*

### [`audio`](audio.md)

*1 enum, 1 struct, 3 functions*

### [`header`](header.md)

*1 enum, 1 type alias, 3 functions, 3 structs*

### [`huffman_tree`](huffman_tree.md)

*1 enum*

### [`inside_ogg`](inside_ogg.md)

*1 function, 1 struct*

### [`samples`](samples.md)

*1 struct, 2 traits*


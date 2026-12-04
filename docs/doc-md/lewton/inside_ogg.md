**lewton > inside_ogg**

# Module: inside_ogg

## Contents

**Structs**

- [`OggStreamReader`](#oggstreamreader) - Reading ogg/vorbis files or streams

**Functions**

- [`read_headers`](#read_headers) - Reads the three vorbis headers from an ogg stream as well as stream serial information

---

## lewton::inside_ogg::OggStreamReader

*Struct*

Reading ogg/vorbis files or streams

This is a small helper struct to help reading ogg/vorbis files
or streams in that format.

It only supports the main use case of pure audio ogg files streams.
Reading a file where vorbis is only one of multiple streams, like
in the case of ogv, is not supported.

If you need support for this, you need to use the lower level methods
instead.

**Generic Parameters:**
- T

**Fields:**
- `ident_hdr: IdentHeader`
- `comment_hdr: CommentHeader`
- `setup_hdr: SetupHeader`

**Methods:**

- `fn new(rdr: T) -> Result<Self, VorbisError>` - Constructs a new OggStreamReader from a given implementation of `Read + Seek`.
- `fn from_ogg_reader(rdr: PacketReader<T>) -> Result<Self, VorbisError>` - Constructs a new OggStreamReader from a given Ogg PacketReader.
- `fn into_inner(self: Self) -> PacketReader<T>`
- `fn read_dec_packet(self: & mut Self) -> Result<Option<Vec<Vec<i16>>>, VorbisError>` - Reads and decompresses an audio packet from the stream.
- `fn read_dec_packet_generic<S>(self: & mut Self) -> Result<Option<S>, VorbisError>` - Reads and decompresses an audio packet from the stream (generic).
- `fn read_dec_packet_itl(self: & mut Self) -> Result<Option<Vec<i16>>, VorbisError>` - Reads and decompresses an audio packet from the stream (interleaved).
- `fn stream_serial(self: &Self) -> u32` - Returns the stream serial of the current stream
- `fn get_last_absgp(self: &Self) -> Option<u64>` - Returns the absolute granule position of the last read page.
- `fn seek_absgp_pg(self: & mut Self, absgp: u64) -> Result<(), VorbisError>` - Seeks to the specified absolute granule position, with a page granularity.



## lewton::inside_ogg::read_headers

*Function*

Reads the three vorbis headers from an ogg stream as well as stream serial information

Please note that this function doesn't work well with async
I/O. In order to support this use case, enable the `async_ogg` feature,
and use the `HeadersReader` struct instead.

```rust
fn read_headers<'a, T>(rdr: & mut ogg::PacketReader<T>) -> Result<(::header::HeaderSet, u32), VorbisError>
```




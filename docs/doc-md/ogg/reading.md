**ogg > reading**

# Module: reading

## Contents

**Structs**

- [`BasePacketReader`](#basepacketreader) - Low level struct for reading from an Ogg stream.
- [`OggPage`](#oggpage) - Contains a fully parsed OGG page.
- [`PacketReader`](#packetreader) - Reader for packets from an Ogg stream.
- [`PageParser`](#pageparser) - Helper struct for parsing pages

**Enums**

- [`OggReadError`](#oggreaderror) - Error that can be raised when decoding an Ogg transport.

---

## ogg::reading::BasePacketReader

*Struct*

Low level struct for reading from an Ogg stream.

Note that most times you'll want the higher level `PacketReader` struct.

It takes care of most of the internal parsing and logic, you
will only have to take care of handing over your data.

Essentially, it manages a cache of package data for each logical
bitstream, and when the cache of every logical bistream is empty,
it asks for a fresh page. You will then need to feed the struct
one via the `push_page` function.

All functions on this struct are async ready.
They get their data fed, instead of calling and blocking
in order to get it.

**Methods:**

- `fn new() -> Self` - Constructs a new blank `BasePacketReader`.
- `fn read_packet(self: & mut Self) -> Option<Packet>` - Extracts a packet from the cache, if the cache contains valid packet data,
- `fn push_page(self: & mut Self, page: OggPage) -> Result<(), OggReadError>` - Pushes a given Ogg page, updating the internal structures
- `fn update_after_seek(self: & mut Self)` - Reset the internal state after a seek



## ogg::reading::OggPage

*Struct*

Contains a fully parsed OGG page.

**Tuple Struct**: `()`



## ogg::reading::OggReadError

*Enum*

Error that can be raised when decoding an Ogg transport.

**Variants:**
- `NoCapturePatternFound` - The capture pattern for a new page was not found
- `InvalidStreamStructVer(u8)` - Invalid stream structure version, with the given one
- `HashMismatch(u32, u32)` - Mismatch of the hash value with (expected, calculated) value.
- `ReadError(io::Error)` - I/O error occured.
- `InvalidData` - Some constraint required by the spec was not met.

**Trait Implementations:**

- **From**
  - `fn from(err: io::Error) -> OggReadError`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> Result<(), FmtError>`
- **Error**
  - `fn description(self: &Self) -> &str`
  - `fn cause(self: &Self) -> Option<&dyn error::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ogg::reading::PacketReader

*Struct*

Reader for packets from an Ogg stream.

This reads codec packets belonging to several different logical streams from one physical Ogg container stream.

This reader is not async ready. It does not keep its internal state
consistent when it encounters the `WouldBlock` error kind.
If you desire async functionality, consider enabling the `async` feature
and look into the async module.

**Generic Parameters:**
- T

**Methods:**

- `fn new(rdr: T) -> PacketReader<T>` - Constructs a new `PacketReader` with a given `Read`.
- `fn into_inner(self: Self) -> T` - Returns the wrapped reader, consuming the `PacketReader`.
- `fn read_packet(self: & mut Self) -> Result<Option<Packet>, OggReadError>` - Reads a packet, and returns it on success.
- `fn read_packet_expected(self: & mut Self) -> Result<Packet, OggReadError>` - Reads a packet, and returns it on success.
- `fn seek_bytes(self: & mut Self, pos: SeekFrom) -> Result<u64, Error>` - Seeks the underlying reader
- `fn seek_absgp(self: & mut Self, stream_serial: Option<u32>, pos_goal: u64) -> Result<bool, OggReadError>` - Seeks to absolute granule pos
- `fn delete_unread_packets(self: & mut Self)` - Resets the internal state by deleting all



## ogg::reading::PageParser

*Struct*

Helper struct for parsing pages

It's created using the `new` function and then it's fed more data via the `parse_segments`
and `parse_packet_data` functions, each called exactly once and in that precise order.

Then later code uses the `OggPage` returned by the `parse_packet_data` function.

**Methods:**

- `fn new(header_buf: [u8; 27]) -> Result<(PageParser, usize), OggReadError>` - Creates a new Page parser
- `fn parse_segments(self: & mut Self, segments_buf: Vec<u8>) -> usize` - Parses the segments buffer, and returns the requested size
- `fn parse_packet_data(self: Self, packet_data: Vec<u8>) -> Result<OggPage, OggReadError>` - Parses the packets data and verifies the checksum.




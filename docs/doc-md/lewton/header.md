**lewton > header**

# Module: header

## Contents

**Structs**

- [`CommentHeader`](#commentheader) - Representation of the comment header
- [`IdentHeader`](#identheader) - Representation for the identification header
- [`SetupHeader`](#setupheader)

**Enums**

- [`HeaderReadError`](#headerreaderror) - Errors that can occur during Header decoding

**Functions**

- [`read_header_comment`](#read_header_comment) - Reading the Comment header
- [`read_header_ident`](#read_header_ident) - Reading the Identification header
- [`read_header_setup`](#read_header_setup) - Reading the setup header.

**Type Aliases**

- [`HeaderSet`](#headerset) - The set of the three Vorbis headers

---

## lewton::header::CommentHeader

*Struct*

Representation of the comment header

The comment header is the second of the three
headers inside each vorbis stream.

It contains text comment metadata
about the stream, encoded as key-value pairs,
and the vendor name.

**Fields:**
- `vendor: String` - An identification string of the
- `comment_list: Vec<(String, String)>` - A key-value list of the comments

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lewton::header::HeaderReadError

*Enum*

Errors that can occur during Header decoding

**Variants:**
- `EndOfPacket`
- `NotVorbisHeader` - If the passed data don't start with the "vorbis"
- `UnsupportedVorbisVersion`
- `HeaderBadFormat` - If the header violates the vorbis spec
- `HeaderBadType(u8)` - The given packet indeed seems to be a vorbis header,
- `HeaderIsAudio` - The given packet does not seem to be a header as per vorbis spec,
- `Utf8DecodeError`
- `BufferNotAddressable` - If the needed memory isn't addressable by us

**Traits:** Error

**Trait Implementations:**

- **From**
  - `fn from(err: Error) -> HeaderReadError`
- **From**
  - `fn from(_: ()) -> HeaderReadError`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **From**
  - `fn from(_: FromUtf8Error) -> HeaderReadError`



## lewton::header::HeaderSet

*Type Alias*: `(IdentHeader, CommentHeader, SetupHeader)`

The set of the three Vorbis headers



## lewton::header::IdentHeader

*Struct*

Representation for the identification header

The identification header is the first of the three
headers inside each vorbis stream.

It covers basic information about the stream.

**Fields:**
- `audio_channels: u8` - The number of audio channels in the stream
- `audio_sample_rate: u32` - The sample rate of the stream
- `bitrate_maximum: i32` - The maximum bit rate of the stream
- `bitrate_nominal: i32` - The nominal bit rate of the stream
- `bitrate_minimum: i32` - The minimum bit rate of the stream
- `blocksize_0: u8`
- `blocksize_1: u8`



## lewton::header::SetupHeader

*Struct*



## lewton::header::read_header_comment

*Function*

Reading the Comment header

You should call this function with the second packet in the stream.

The function does not check whether the comment field names consist
of characters `0x20` through `0x7D` (`0x3D` excluded), as the vorbis
spec requires.

```rust
fn read_header_comment(packet: &[u8]) -> Result<CommentHeader, HeaderReadError>
```



## lewton::header::read_header_ident

*Function*

Reading the Identification header

If it returns Err(sth) when being called with the first packet in a stream,
the whole stream is to be considered undecodable as per the Vorbis spec.
The function returns Err(`HeaderReadError::HeaderBadType`) if the header type
doesn't match the ident header.

```rust
fn read_header_ident(packet: &[u8]) -> Result<IdentHeader, HeaderReadError>
```



## lewton::header::read_header_setup

*Function*

Reading the setup header.

The audio channel and blocksize info needed by the function
can be obtained from the ident header.

```rust
fn read_header_setup(packet: &[u8], audio_channels: u8, blocksizes: (u8, u8)) -> Result<SetupHeader, HeaderReadError>
```




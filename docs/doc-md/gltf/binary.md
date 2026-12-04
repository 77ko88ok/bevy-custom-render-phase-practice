**gltf > binary**

# Module: binary

## Contents

**Structs**

- [`Glb`](#glb) - Binary glTF contents.
- [`Header`](#header) - The header section of a .glb file.

**Enums**

- [`ChunkType`](#chunktype) - GLB chunk type.
- [`Error`](#error) - Represents a Glb loader error.

---

## gltf::binary::ChunkType

*Enum*

GLB chunk type.

**Variants:**
- `Json` - `JSON` chunk.
- `Bin` - `BIN` chunk.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::binary::Error

*Enum*

Represents a Glb loader error.

**Variants:**
- `Io(::std::io::Error)` - Io error occured.
- `Version(u32)` - Unsupported version.
- `Magic([u8; 4])` - Magic says that file is not glTF.
- `Length{ length: u32, length_read: usize }` - Length specified in GLB header exceeeds that of slice.
- `ChunkLength{ ty: ChunkType, length: u32, length_read: usize }` - Stream ended before we could read the chunk.
- `ChunkType(ChunkType)` - Chunk of this chunkType was not expected.
- `UnknownChunkType([u8; 4])` - Unknown chunk type.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## gltf::binary::Glb

*Struct*

Binary glTF contents.

**Generic Parameters:**
- 'a

**Fields:**
- `header: Header` - The header section of the `.glb` file.
- `json: std::borrow::Cow<'a, [u8]>` - The JSON section of the `.glb` file.
- `bin: Option<std::borrow::Cow<'a, [u8]>>` - The optional BIN section of the `.glb` file.

**Methods:**

- `fn to_writer<W>(self: &Self, writer: W) -> Result<(), crate::Error>` - Writes binary glTF to a writer.
- `fn to_vec(self: &Self) -> Result<Vec<u8>, crate::Error>` - Writes binary glTF to a byte vector.
- `fn from_slice(data: &'a [u8]) -> Result<Self, crate::Error>` - Splits loaded GLB into its three chunks.
- `fn from_reader<R>(reader: R) -> Result<Self, crate::Error>` - Reads binary glTF from a generic stream of data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::binary::Header

*Struct*

The header section of a .glb file.

**Fields:**
- `magic: [u8; 4]` - Must be `b"glTF"`.
- `version: u32` - Must be `2`.
- `length: u32` - Must match the length of the parent .glb file.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




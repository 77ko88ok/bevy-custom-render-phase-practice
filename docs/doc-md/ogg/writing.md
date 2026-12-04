**ogg > writing**

# Module: writing

## Contents

**Structs**

- [`PacketWriter`](#packetwriter) - Writer for packets into an Ogg stream.

**Enums**

- [`PacketWriteEndInfo`](#packetwriteendinfo) - Specifies whether to end something with the write of the packet.

---

## ogg::writing::PacketWriteEndInfo

*Enum*

Specifies whether to end something with the write of the packet.

If you want to end a stream you need to inform the Ogg `PacketWriter`
about this. This is the enum to do so.

Also, Codecs sometimes have special requirements to put
the first packet of the whole stream into its own page.
The `EndPage` variant can be used for this.

**Variants:**
- `NormalPacket` - No ends here, just a normal packet
- `EndPage` - Force-end the current page
- `EndStream` - End the whole logical stream.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## ogg::writing::PacketWriter

*Struct*

Writer for packets into an Ogg stream.

Note that the functionality of this struct isn't as well tested as for
the `PacketReader` struct.

**Generic Parameters:**
- T

**Methods:**

- `fn get_current_offs(self: & mut Self) -> Result<u64, io::Error>`
- `fn new(wtr: T) -> Self`
- `fn into_inner(self: Self) -> T`
- `fn inner(self: &Self) -> &T` - Access the interior writer
- `fn inner_mut(self: & mut Self) -> & mut T` - Access the interior writer mutably
- `fn write_packet(self: & mut Self, pck_cont: Box<[u8]>, serial: u32, inf: PacketWriteEndInfo, absgp: u64) -> result::Result<(), io::Error>` - Write a packet




**ogg**

# Module: ogg

## Contents

**Modules**

- [`reading`](#reading) - Reading logic
- [`writing`](#writing) - Writing logic

**Structs**

- [`Packet`](#packet) - Ogg packet representation.

---

## ogg::Packet

*Struct*

Ogg packet representation.

For the Ogg format, packets are the logically smallest subdivision it handles.

Every packet belongs to a *logical* bitstream. The *logical* bitstreams then form a *physical* bitstream, with the data combined in multiple different ways.

Every logical bitstream is identified by the serial number its pages have stored. The Packet struct contains a field for that number as well, so that one can find out which logical bitstream the Packet belongs to.

**Fields:**
- `data: Vec<u8>` - The data the `Packet` contains

**Methods:**

- `fn first_in_page(self: &Self) -> bool` - Returns whether the packet is the first one starting in the page
- `fn first_in_stream(self: &Self) -> bool` - Returns whether the packet is the first one of the entire stream
- `fn last_in_page(self: &Self) -> bool` - Returns whether the packet is the last one starting in the page
- `fn last_in_stream(self: &Self) -> bool` - Returns whether the packet is the last one of the entire stream
- `fn absgp_page(self: &Self) -> u64` - Returns the absolute granule position of the page the packet ended in.
- `fn stream_serial(self: &Self) -> u32` - Returns the serial number that uniquely identifies the logical bitstream.



## Module: reading

Reading logic



## Module: writing

Writing logic




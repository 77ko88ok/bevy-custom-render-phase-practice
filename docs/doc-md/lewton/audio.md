**lewton > audio**

# Module: audio

## Contents

**Structs**

- [`PreviousWindowRight`](#previouswindowright) - The right part of the previous window

**Enums**

- [`AudioReadError`](#audioreaderror)

**Functions**

- [`get_decoded_sample_count`](#get_decoded_sample_count) - Returns the per-channel sample count of a packet if it were decoded.
- [`read_audio_packet`](#read_audio_packet) - Main audio packet decoding function
- [`read_audio_packet_generic`](#read_audio_packet_generic) - Main audio packet decoding function

---

## lewton::audio::AudioReadError

*Enum*

**Variants:**
- `EndOfPacket`
- `AudioBadFormat`
- `AudioIsHeader`
- `BufferNotAddressable` - If the needed memory isn't addressable by us

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **From**
  - `fn from(_: ()) -> AudioReadError`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lewton::audio::PreviousWindowRight

*Struct*

The right part of the previous window

This is the only state that needs to be changed
once the headers are read.

**Methods:**

- `fn new() -> Self` - Initialisation for new streams
- `fn is_empty(self: &Self) -> bool` - If the state is still uninitialized



## lewton::audio::get_decoded_sample_count

*Function*

Returns the per-channel sample count of a packet if it were decoded.

This operation is very cheap and doesn't involve actual decoding of the packet.

Note: for the first packet in a stream, or in other instances when
the `PreviousWindowRight` is reset, the decoding functions will return
0 samples for that packet, while this function returns a different number.
Please use the `PreviousWindowRight::is_empty` function or other methods
to check for this case.

```rust
fn get_decoded_sample_count(ident: &::header::IdentHeader, setup: &::header::SetupHeader, packet: &[u8]) -> Result<usize, AudioReadError>
```



## lewton::audio::read_audio_packet

*Function*

Main audio packet decoding function

Pass your info to this function to get your raw packet data decoded.

Panics if the passed PreviousWindowRight struct doesn't match the info
from the ident header.

```rust
fn read_audio_packet(ident: &::header::IdentHeader, setup: &::header::SetupHeader, packet: &[u8], pwr: & mut PreviousWindowRight) -> Result<Vec<Vec<i16>>, AudioReadError>
```



## lewton::audio::read_audio_packet_generic

*Function*

Main audio packet decoding function

Pass your info to this function to get your raw packet data decoded.

Panics if the passed PreviousWindowRight struct doesn't match the info
from the ident header.

```rust
fn read_audio_packet_generic<S>(ident: &::header::IdentHeader, setup: &::header::SetupHeader, packet: &[u8], pwr: & mut PreviousWindowRight) -> Result<S, AudioReadError>
```




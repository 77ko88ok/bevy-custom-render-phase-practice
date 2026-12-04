**rodio > source > channel_volume > ChannelVolume**

# Module: source::channel_volume::ChannelVolume

## Contents

**Functions**

- [`set_volume`](#set_volume) - Sets the volume for a given channel number. Will panic if channel number

---

## rodio::source::channel_volume::ChannelVolume::set_volume

*Function*

Sets the volume for a given channel number. Will panic if channel number
is invalid.

```rust
fn set_volume(self: & mut Self, channel: usize, volume: Float)
```




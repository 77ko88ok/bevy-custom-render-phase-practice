**ruzstd > decoding > frame_decoder > FrameDecoder**

# Module: decoding::frame_decoder::FrameDecoder

## Contents

**Functions**

- [`decode_blocks`](#decode_blocks) - Decodes blocks from a reader. It requires that the framedecoder has been initialized first.
- [`init`](#init) - init() will allocate all needed buffers if it is the first time this decoder is used
- [`set_max_window_size`](#set_max_window_size) - Sets the maximum window size, in bytes, this decoder accepts. Frames

---

## ruzstd::decoding::frame_decoder::FrameDecoder::decode_blocks

*Function*

Decodes blocks from a reader. It requires that the framedecoder has been initialized first.
The Strategy influences how many blocks will be decoded before the function returns
This is important if you want to manage memory consumption carefully. If you don't care
about that you can just choose the strategy "All" and have all blocks of the frame decoded into the buffer

```rust
fn decode_blocks<impl Read>(self: & mut Self, source: impl Trait, strat: BlockDecodingStrategy) -> Result<bool, FrameDecoderError>
```



## ruzstd::decoding::frame_decoder::FrameDecoder::init

*Function*

init() will allocate all needed buffers if it is the first time this decoder is used
else they just reset these buffers with not further allocations

Note that all bytes currently in the decodebuffer from any previous frame will be lost. Collect them with collect()/collect_to_writer()

equivalent to reset()

```rust
fn init<impl Read>(self: & mut Self, source: impl Trait) -> Result<(), FrameDecoderError>
```



## ruzstd::decoding::frame_decoder::FrameDecoder::set_max_window_size

*Function*

Sets the maximum window size, in bytes, this decoder accepts. Frames
declaring a larger window are rejected with
[FrameDecoderError::WindowSizeTooBig].

The default ([DEFAULT_MAX_WINDOW_SIZE], 100mb) bounds allocation for
untrusted input. Raising it reintroduces that large-allocation risk, so
only do so for sources you trust. Mirrors `ZSTD_d_windowLogMax` in libzstd.

Clamped to the spec's maximum window size.

```rust
fn set_max_window_size(self: & mut Self, max_window_size: u64)
```




**ruzstd > encoding > frame_compressor > FrameCompressor**

# Module: encoding::frame_compressor::FrameCompressor

## Contents

**Functions**

- [`compress`](#compress) - Compress the uncompressed data from the provided source as one Zstd frame and write it to the provided drain

---

## ruzstd::encoding::frame_compressor::FrameCompressor::compress

*Function*

Compress the uncompressed data from the provided source as one Zstd frame and write it to the provided drain

This will repeatedly call [Read::read] on the source to fill up blocks until the source returns 0 on the read call.
Also [Write::write_all] will be called on the drain after each block has been encoded.

To avoid endlessly encoding from a potentially endless source (like a network socket) you can use the
[Read::take] function

```rust
fn compress(self: & mut Self)
```




**png > encoder > Writer**

# Module: encoder::Writer

## Contents

**Functions**

- [`finish`](#finish) - Consume the stream writer with validation.
- [`into_stream_writer`](#into_stream_writer) - Turn this into a stream writer for image data.
- [`reset_frame_position`](#reset_frame_position) - Set the frame position to (0, 0).
- [`set_blend_op`](#set_blend_op) - Set the blend operation for the following frames.
- [`set_dispose_op`](#set_dispose_op) - Set the dispose operation for the following frames.
- [`set_frame_delay`](#set_frame_delay) - Set the fraction of time the following frames are going to be displayed,
- [`set_frame_position`](#set_frame_position) - Set the position of the following frames.
- [`stream_writer`](#stream_writer) - Create a stream writer.
- [`stream_writer_with_size`](#stream_writer_with_size) - Create a stream writer with custom buffer size.

---

## png::encoder::Writer::finish

*Function*

Consume the stream writer with validation.

Unlike a simple drop this ensures that the final chunk was written correctly. When other
validation options (chunk sequencing) had been turned on in the configuration then it will
also do a check on their correctness _before_ writing the final chunk.

```rust
fn finish(self: Self) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::into_stream_writer

*Function*

Turn this into a stream writer for image data.

This allows you to create images that do not fit in memory. The default
chunk size is 4K, use [`stream_writer_with_size`] to set another chunk
size.

[`stream_writer_with_size`]: Self::stream_writer_with_size

```rust
fn into_stream_writer(self: Self) -> result::Result<StreamWriter<'static, W>, EncodingError>
```



## png::encoder::Writer::reset_frame_position

*Function*

Set the frame position to (0, 0).

Equivalent to calling [`set_frame_position(0, 0)`].

This method will return an error if the image is not animated.

[`set_frame_position(0, 0)`]: Writer::set_frame_position

```rust
fn reset_frame_position(self: & mut Self) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::set_blend_op

*Function*

Set the blend operation for the following frames.

The blend operation specifies whether the frame is to be alpha blended
into the current output buffer content, or whether it should completely
replace its region in the output buffer.

See the [`BlendOp`] documentation for the possible values and their effects.

*Note that for the first frame the two blend modes are functionally
equivalent due to the clearing of the output buffer at the beginning
of each play.*

This method will return an error if the image is not animated.

```rust
fn set_blend_op(self: & mut Self, op: BlendOp) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::set_dispose_op

*Function*

Set the dispose operation for the following frames.

The dispose operation specifies how the output buffer should be changed
at the end of the delay (before rendering the next frame)

See the [`DisposeOp`] documentation for the possible values and their effects.

*Note that if the first frame uses [`DisposeOp::Previous`]
it will be treated as [`DisposeOp::Background`].*

This method will return an error if the image is not animated.

```rust
fn set_dispose_op(self: & mut Self, op: DisposeOp) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::set_frame_delay

*Function*

Set the fraction of time the following frames are going to be displayed,
in seconds

If the denominator is 0, it is to be treated as if it were 100
(that is, the numerator then specifies 1/100ths of a second).
If the value of the numerator is 0 the decoder should render the next frame
as quickly as possible, though viewers may impose a reasonable lower bound.

This method will return an error if the image is not animated.

```rust
fn set_frame_delay(self: & mut Self, numerator: u16, denominator: u16) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::set_frame_position

*Function*

Set the position of the following frames.

An error will be returned if:
- The image is not animated;

- The selected position, considering also the current frame dimension,
  goes outside the image boundaries;


```rust
fn set_frame_position(self: & mut Self, x: u32, y: u32) -> result::Result<(), EncodingError>
```



## png::encoder::Writer::stream_writer

*Function*

Create a stream writer.

This allows you to create images that do not fit in memory. The default
chunk size is 4K, use `stream_writer_with_size` to set another chunk
size.

This borrows the writer which allows for manually appending additional
chunks after the image data has been written.

```rust
fn stream_writer(self: & mut Self) -> result::Result<StreamWriter<W>, EncodingError>
```



## png::encoder::Writer::stream_writer_with_size

*Function*

Create a stream writer with custom buffer size.

See [`stream_writer`].

[`stream_writer`]: Self::stream_writer

```rust
fn stream_writer_with_size(self: & mut Self, size: usize) -> result::Result<StreamWriter<W>, EncodingError>
```




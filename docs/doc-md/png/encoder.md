**png > encoder**

# Module: encoder

## Contents

**Structs**

- [`Encoder`](#encoder) - PNG Encoder.
- [`FormatError`](#formaterror)
- [`StreamWriter`](#streamwriter) - Streaming PNG writer
- [`Writer`](#writer) - PNG writer

**Enums**

- [`EncodingError`](#encodingerror)

---

## png::encoder::Encoder

*Struct*

PNG Encoder.

This configures the PNG format options such as animation chunks, palette use, color types,
auxiliary chunks etc.

FIXME: Configuring APNG might be easier (less individual errors) if we had an _adapter_ which
borrows this mutably but guarantees that `info.frame_control` is not `None`.

**Generic Parameters:**
- 'a
- W

**Methods:**

- `fn new(w: W, width: u32, height: u32) -> Encoder<'static, W>`
- `fn with_info(w: W, info: Info<'a>) -> result::Result<Encoder<'a, W>, EncodingError>`
- `fn set_animated(self: & mut Self, num_frames: u32, num_plays: u32) -> result::Result<(), EncodingError>` - Specify that the image is animated.
- `fn set_sep_def_img(self: & mut Self, sep_def_img: bool) -> result::Result<(), EncodingError>` - Mark the first animated frame as a 'separate default image'.
- `fn set_palette<T>(self: & mut Self, palette: T)` - Sets the raw byte contents of the PLTE chunk. This method accepts
- `fn set_trns<T>(self: & mut Self, trns: T)` - Sets the raw byte contents of the tRNS chunk. This method accepts
- `fn set_source_gamma(self: & mut Self, source_gamma: ScaledFloat)` - Set the display gamma of the source system on which the image was generated or last edited.
- `fn set_source_chromaticities(self: & mut Self, source_chromaticities: super::SourceChromaticities)` - Set the chromaticities for the source system's display channels (red, green, blue) and the whitepoint
- `fn set_source_srgb(self: & mut Self, rendering_intent: super::SrgbRenderingIntent)` - Mark the image data as conforming to the SRGB color space with the specified rendering intent.
- `fn write_header(self: Self) -> result::Result<Writer<W>, EncodingError>` - Start encoding by writing the header data.
- `fn set_color(self: & mut Self, color: ColorType)` - Set the color of the encoded image.
- `fn set_depth(self: & mut Self, depth: BitDepth)` - Set the indicated depth of the image data.
- `fn set_compression(self: & mut Self, compression: Compression)` - Set compression parameters, see [`Compression`] for the available options.
- `fn set_deflate_compression(self: & mut Self, compression: DeflateCompression)` - Provides in-depth customization of DEFLATE compression options.
- `fn set_filter(self: & mut Self, filter: Filter)` - Set the used filter type.
- `fn set_frame_delay(self: & mut Self, numerator: u16, denominator: u16) -> result::Result<(), EncodingError>` - Set the fraction of time every frame is going to be displayed, in seconds.
- `fn set_blend_op(self: & mut Self, op: BlendOp) -> result::Result<(), EncodingError>` - Set the blend operation for every frame.
- `fn set_dispose_op(self: & mut Self, op: DisposeOp) -> result::Result<(), EncodingError>` - Set the dispose operation for every frame.
- `fn set_pixel_dims(self: & mut Self, pixel_dims: Option<PixelDimensions>)`
- `fn add_text_chunk(self: & mut Self, keyword: String, text: String) -> result::Result<(), EncodingError>` - Convenience function to add tEXt chunks to [`Info`] struct
- `fn add_ztxt_chunk(self: & mut Self, keyword: String, text: String) -> result::Result<(), EncodingError>` - Convenience function to add zTXt chunks to [`Info`] struct
- `fn add_itxt_chunk(self: & mut Self, keyword: String, text: String) -> result::Result<(), EncodingError>` - Convenience function to add iTXt chunks to [`Info`] struct
- `fn validate_sequence(self: & mut Self, validate: bool)` - Validate the written image sequence.



## png::encoder::EncodingError

*Enum*

**Variants:**
- `IoError(io::Error)`
- `Format(FormatError)`
- `Parameter(crate::common::ParameterError)`
- `LimitsExceeded`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> result::Result<(), fmt::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(err: io::Error) -> EncodingError`
- **Error**
  - `fn cause(self: &Self) -> Option<&dyn error::Error>`



## png::encoder::FormatError

*Struct*



## png::encoder::StreamWriter

*Struct*

Streaming PNG writer

This may silently fail in the destructor, so it is a good idea to call
[`finish`] or [`flush`] before dropping.

[`finish`]: Self::finish
[`flush`]: Write::flush

**Generic Parameters:**
- 'a
- W

**Methods:**

- `fn set_filter(self: & mut Self, filter: Filter)` - Set the used filter type.
- `fn set_frame_delay(self: & mut Self, numerator: u16, denominator: u16) -> result::Result<(), EncodingError>` - Set the fraction of time the following frames are going to be displayed,
- `fn set_frame_dimension(self: & mut Self, width: u32, height: u32) -> result::Result<(), EncodingError>` - Set the dimension of the following frames.
- `fn set_frame_position(self: & mut Self, x: u32, y: u32) -> result::Result<(), EncodingError>` - Set the position of the following frames.
- `fn reset_frame_dimension(self: & mut Self) -> result::Result<(), EncodingError>` - Set the frame dimension to occupy all the image, starting from
- `fn reset_frame_position(self: & mut Self) -> result::Result<(), EncodingError>` - Set the frame position to (0, 0).
- `fn set_blend_op(self: & mut Self, op: BlendOp) -> result::Result<(), EncodingError>` - Set the blend operation for the following frames.
- `fn set_dispose_op(self: & mut Self, op: DisposeOp) -> result::Result<(), EncodingError>` - Set the dispose operation for the following frames.
- `fn finish(self: Self) -> result::Result<(), EncodingError>` - Consume the stream writer with validation.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Write**
  - `fn write(self: & mut Self, data: &[u8]) -> io::Result<usize>`
  - `fn flush(self: & mut Self) -> io::Result<()>`



## png::encoder::Writer

*Struct*

PNG writer

Progresses through the image by writing images, frames, or raw individual chunks. This is
constructed through [`Encoder::write_header()`].

FIXME: Writing of animated chunks might be clearer if we had an _adapter_ that you would call
to guarantee the next image to be prefaced with a fcTL-chunk, and all other chunks would be
guaranteed to be `IDAT`/not affected by APNG's frame control.

**Generic Parameters:**
- W

**Methods:**

- `fn write_chunk(self: & mut Self, name: ChunkType, data: &[u8]) -> result::Result<(), EncodingError>` - Write a raw chunk of PNG data.
- `fn write_text_chunk<T>(self: & mut Self, text_chunk: &T) -> result::Result<(), EncodingError>`
- `fn write_image_data(self: & mut Self, data: &[u8]) -> result::Result<(), EncodingError>` - Writes the next image data.
- `fn set_filter(self: & mut Self, filter: Filter)` - Set the used filter type.
- `fn set_frame_delay(self: & mut Self, numerator: u16, denominator: u16) -> result::Result<(), EncodingError>` - Set the fraction of time the following frames are going to be displayed,
- `fn set_frame_dimension(self: & mut Self, width: u32, height: u32) -> result::Result<(), EncodingError>` - Set the dimension of the following frames.
- `fn set_frame_position(self: & mut Self, x: u32, y: u32) -> result::Result<(), EncodingError>` - Set the position of the following frames.
- `fn reset_frame_dimension(self: & mut Self) -> result::Result<(), EncodingError>` - Set the frame dimension to occupy all the image, starting from
- `fn reset_frame_position(self: & mut Self) -> result::Result<(), EncodingError>` - Set the frame position to (0, 0).
- `fn set_blend_op(self: & mut Self, op: BlendOp) -> result::Result<(), EncodingError>` - Set the blend operation for the following frames.
- `fn set_dispose_op(self: & mut Self, op: DisposeOp) -> result::Result<(), EncodingError>` - Set the dispose operation for the following frames.
- `fn stream_writer(self: & mut Self) -> result::Result<StreamWriter<W>, EncodingError>` - Create a stream writer.
- `fn stream_writer_with_size(self: & mut Self, size: usize) -> result::Result<StreamWriter<W>, EncodingError>` - Create a stream writer with custom buffer size.
- `fn into_stream_writer(self: Self) -> result::Result<StreamWriter<'static, W>, EncodingError>` - Turn this into a stream writer for image data.
- `fn into_stream_writer_with_size(self: Self, size: usize) -> result::Result<StreamWriter<'static, W>, EncodingError>` - Turn this into a stream writer with custom buffer size.
- `fn finish(self: Self) -> result::Result<(), EncodingError>` - Consume the stream writer with validation.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`




**png > decoder > Reader**

# Module: decoder::Reader

## Contents

**Functions**

- [`info`](#info) - Get information on the image.
- [`next_frame`](#next_frame) - Decodes the next frame into `buf`.
- [`next_interlaced_row`](#next_interlaced_row) - Returns the next processed row of the image.
- [`next_row`](#next_row) - Returns the next processed row of the image (discarding [`InterlaceInfo`]).
- [`output_line_size`](#output_line_size) - Returns the number of bytes required to hold a deinterlaced row.
- [`read_row`](#read_row) - Reads the next row of the image into the provided `output_buffer`.

---

## png::decoder::Reader::info

*Function*

Get information on the image.

The structure will change as new frames of an animated image are decoded.

```rust
fn info(self: &Self) -> &Info<'static>
```



## png::decoder::Reader::next_frame

*Function*

Decodes the next frame into `buf`.

Note that this decodes raw subframes that need to be mixed according to blend-op and
dispose-op by the caller.

The caller must always provide a buffer large enough to hold a complete frame (the APNG
specification restricts subframes to the dimensions given in the image header). The region
that has been written be checked afterwards by calling [`Reader::info`] after a successful call and
inspecting the `frame_control` data. This requirement may be lifted in a later version of
`png`.

Output lines will be written in row-major, packed matrix with width and height of the read
frame (or subframe), all samples are in big endian byte order where this matters.

```rust
fn next_frame(self: & mut Self, buf: & mut [u8]) -> Result<OutputInfo, DecodingError>
```



## png::decoder::Reader::next_interlaced_row

*Function*

Returns the next processed row of the image.

See also [`Reader::read_row`], which reads into a caller-provided buffer.

```rust
fn next_interlaced_row(self: & mut Self) -> Result<Option<InterlacedRow>, DecodingError>
```



## png::decoder::Reader::next_row

*Function*

Returns the next processed row of the image (discarding [`InterlaceInfo`]).

See also [`Reader::read_row`], which reads into a caller-provided buffer.

```rust
fn next_row(self: & mut Self) -> Result<Option<Row>, DecodingError>
```



## png::decoder::Reader::output_line_size

*Function*

Returns the number of bytes required to hold a deinterlaced row.

Returns `None` if the output buffer does not fit into the memory space of the machine,
otherwise returns the byte length in `Some`. The length is smaller than [`isize::MAX`].

```rust
fn output_line_size(self: &Self, width: u32) -> Option<usize>
```



## png::decoder::Reader::read_row

*Function*

Reads the next row of the image into the provided `output_buffer`.
`Ok(None)` will be returned if the current image frame has no more rows.

`output_buffer` needs to be long enough to accommodate [`Reader::output_line_size`] for
[`Info::width`] (initial interlaced rows may need less than that).

See also [`Reader::next_row`] and [`Reader::next_interlaced_row`], which read into a
`Reader`-owned buffer.

```rust
fn read_row(self: & mut Self, output_buffer: & mut [u8]) -> Result<Option<InterlaceInfo>, DecodingError>
```




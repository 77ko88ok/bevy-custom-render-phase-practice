**png > encoder > Encoder**

# Module: encoder::Encoder

## Contents

**Functions**

- [`set_animated`](#set_animated) - Specify that the image is animated.
- [`set_compression`](#set_compression) - Set compression parameters, see [`Compression`] for the available options.
- [`set_sep_def_img`](#set_sep_def_img) - Mark the first animated frame as a 'separate default image'.
- [`write_header`](#write_header) - Start encoding by writing the header data.

---

## png::encoder::Encoder::set_animated

*Function*

Specify that the image is animated.

`num_frames` controls how many frames the animation has, while
`num_plays` controls how many times the animation should be
repeated until it stops, if it's zero then it will repeat
infinitely.

When this method is returns successfully then the images written will be encoded as fdAT
chunks, except for the first image that is still encoded as `IDAT`. You can control if the
first frame should be treated as an animation frame with [`Encoder::set_sep_def_img()`].

This method returns an error if `num_frames` is 0.

```rust
fn set_animated(self: & mut Self, num_frames: u32, num_plays: u32) -> result::Result<(), EncodingError>
```



## png::encoder::Encoder::set_compression

*Function*

Set compression parameters, see [`Compression`] for the available options.

```rust
fn set_compression(self: & mut Self, compression: Compression)
```



## png::encoder::Encoder::set_sep_def_img

*Function*

Mark the first animated frame as a 'separate default image'.

In APNG each animated frame is preceded by a special control chunk, `fcTL`. It's up to the
encoder to decide if the first image, the standard `IDAT` data, should be part of the
animation by emitting this chunk or by not doing so. A default image that is _not_ part of
the animation is often interpreted as a thumbnail.

This method will return an error when animation control was not configured
(which is done by calling [`Encoder::set_animated`]).

```rust
fn set_sep_def_img(self: & mut Self, sep_def_img: bool) -> result::Result<(), EncodingError>
```



## png::encoder::Encoder::write_header

*Function*

Start encoding by writing the header data.

The remaining data can be supplied by methods on the returned [`Writer`].

```rust
fn write_header(self: Self) -> result::Result<Writer<W>, EncodingError>
```




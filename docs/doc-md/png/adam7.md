**png > adam7**

# Module: adam7

## Contents

**Structs**

- [`Adam7Info`](#adam7info) - Describes which stage of

**Enums**

- [`Adam7Variant`](#adam7variant) - The algorithm to use when progressively filling pixel data from Adam7 interlaced passes.

**Functions**

- [`expand_pass`](#expand_pass) - Copies pixels from `interlaced_row` into the right location in `img`.
- [`expand_pass_splat`](#expand_pass_splat) - Expand pass, but also ensure that after each pass the whole image has been initialized up to

---

## png::adam7::Adam7Info

*Struct*

Describes which stage of
[the Adam7 algorithm](https://en.wikipedia.org/wiki/Adam7_algorithm)
applies to a decoded row.

See also [`Reader::next_interlaced_row`].

**Methods:**

- `fn new(pass: u8, line: u32, width: u32) -> Self` - Creates a new `Adam7Info`.  May panic if the arguments are out of range (e.g. if `pass` is

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## png::adam7::Adam7Variant

*Enum*

The algorithm to use when progressively filling pixel data from Adam7 interlaced passes.

Adam7 interlacing is a technique optionally used in PNG by which only a sub-sample of pixel
data is encoded in the beginning of the image data chunks, followed by progressively larger
subsets of the data in subsequent passes. Therefore a 'rough image' is available after ust a
very tiny fraction of the data has been read which can be advantageous for loading an image
from a slow IO medium while optimizing time-to-first-meaningful-paint and then replacing the
presented data as it is streamed in.

There are trade-offs to make here. The strictly necessary requirement for an implementation is
that the exact image is recovered after all passes are applied. However the intermediate states
of the output are left to the implementation, as long as it follows the restriction of
resulting in the intended image when all passes have been applied.

**Variants:**
- `Sparse` - This is the adam7 de-interlace we do by default. Only pixels related to the pass are
- `Splat` - A variant of the Adam7 de-interlace that ensures that all pixels are initialized after each

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::adam7::expand_pass

*Function*

Copies pixels from `interlaced_row` into the right location in `img`.

First bytes of `img` should belong to the top-left corner of the currently decoded frame.

`img_row_stride` specifies an offset in bytes between subsequent rows of `img`.
This can be the width of the current frame being decoded, but this is not required - a bigger
stride may be useful if the frame being decoded is a sub-region of `img`.

`interlaced_row` and `interlace_info` typically come from
[`Reader::next_interlaced_row`], but this is not required.  In particular, before
calling `expand_interlaced_row` one may need to expand the decoded row, so that its format and
`bits_per_pixel` matches that of `img`.  Note that in initial Adam7 passes the `interlaced_row`
may contain less pixels that the width of the frame being decoded (e.g. it contains only 1/8th
of pixels in the initial pass).

Example:

```
use png::{expand_interlaced_row, Adam7Info};
let info = Adam7Info::new(5, 0, 8);
let mut img = vec![0; 8 * 8];
let row = vec![1, 2, 3, 4];
expand_interlaced_row(&mut img, 8, &row, &info, 8);
assert_eq!(&img, &[
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 2, 0, 3, 0, 4, 0,  // <= this is where the 1st line of 5s appears
    0, 0, 0, 0, 0, 0, 0, 0,  //    in the schematic drawing of the passes at
    0, 0, 0, 0, 0, 0, 0, 0,  //    https://en.wikipedia.org/wiki/Adam7_algorithm
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
]);
```

```rust
fn expand_pass(img: & mut [u8], img_row_stride: usize, interlaced_row: &[u8], interlace_info: &Adam7Info, bits_per_pixel: u8)
```



## png::adam7::expand_pass_splat

*Function*

Expand pass, but also ensure that after each pass the whole image has been initialized up to
the data available. In constrast to `expand_pass` there are no holes left in the image.

For instance, consider the first pass which is an eighth subsampling of the original image.
Here's a side by-side of pixel data written from each of the two algorithms:

```text
normal:   splat:
1-------  11111111
--------  11111111
--------  11111111
--------  11111111
--------  11111111
--------  11111111
--------  11111111
```

Data written in previous passes must not be modified. We 'weave' the data of passes and repeat
them in the neighbouring pixels until their subsampling alignment. For details, see the
`x_repeat` and `y_repeat` data. Thus the 4th pass would look like this:

```text
normal:   splat:
--4---4-  --44--44
--------  --44--44
--------  --44--44
--4---4-  --44--44
--------  --44--44
--------  --44--44
--------  --44--44
```


```rust
fn expand_pass_splat(img: & mut [u8], img_row_stride: usize, interlaced_row: &[u8], interlace_info: &Adam7Info, bits_per_pixel: u8)
```




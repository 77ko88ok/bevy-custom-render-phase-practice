**zeno > path_data**

# Module: path_data

## Contents

**Functions**

- [`apply`](#apply) - Applies the style and transform to the path and emits the result to the
- [`bounds`](#bounds) - Computes the bounding box of the path.
- [`length`](#length) - Computes the total length of the path.

**Traits**

- [`PathData`](#pathdata) - Trait for types that represent path data.

---

## zeno::path_data::PathData

*Trait*

Trait for types that represent path data.

A primary design goal for this crate is to be agnostic with regard to
storage of path data. This trait provides the abstraction to make that
possible.

All path data is consumed internally as an iterator over path
[commands](Command) and as such, this trait is similar to
the `IntoIterator` trait, but restricted to iterators of commands and
without consuming itself.

Implementations of this trait are provided for SVG path data (in the form
of strings), slices/vectors of commands, and the common point and
verb list structure (as the tuple `(&[Point], &[Verb])`).

As such, these paths are all equivalent:

```rust
use zeno::{Command, PathData, Point, Verb};

// SVG path data
let path1 = "M1,2 L3,4";

// Slice of commands
let path2 = &[
    Command::MoveTo(Point::new(1.0, 2.0)),
    Command::LineTo(Point::new(3.0, 4.0)),
][..];

// Tuple of slices to points and verbs
let path3 = (
    &[Point::new(1.0, 2.0), Point::new(3.0, 4.0)][..],
    &[Verb::MoveTo, Verb::LineTo][..],
);

assert!(path1.commands().eq(path2.commands()));
assert!(path2.commands().eq(path3.commands()));
```

Implementing `PathData` is similar to implementing `IntoIterator`:

```rust
use zeno::{Command, PathData};

pub struct MyPath {
    data: Vec<Command>
}

impl<'a> PathData for &'a MyPath {
    // Copied here because PathData expects Commands by value
    type Commands = std::iter::Copied<std::slice::Iter<'a, Command>>;

    fn commands(&self) -> Self::Commands {
        self.data.iter().copied()
    }
}
```

The provided `copy_into()` method evaluates the command iterator and
submits the commands to a sink. You should also implement this if you
have a more direct method of dispatching to a sink as rasterizer
performance can be sensitive to latencies here.

**Methods:**

- `Commands`: Command iterator.
- `commands`: Returns an iterator over the commands described by the path data.
- `copy_to`: Copies the path data into the specified sink.



## zeno::path_data::apply

*Function*

Applies the style and transform to the path and emits the result to the
specified sink.

```rust
fn apply<'a, impl PathData, impl Into<Style<'a>>, impl PathBuilder>(data: impl Trait, style: impl Trait, transform: Option<super::geometry::Transform>, sink: & mut impl Trait) -> Fill
```



## zeno::path_data::bounds

*Function*

Computes the bounding box of the path.

```rust
fn bounds<'a, impl PathData, impl Into<Style<'a>>>(data: impl Trait, style: impl Trait, transform: Option<super::geometry::Transform>) -> super::geometry::Bounds
```



## zeno::path_data::length

*Function*

Computes the total length of the path.

```rust
fn length<impl PathData>(data: impl Trait, transform: Option<super::geometry::Transform>) -> f32
```




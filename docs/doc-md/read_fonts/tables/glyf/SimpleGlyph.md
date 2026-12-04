**read_fonts > tables > glyf > SimpleGlyph**

# Module: tables::glyf::SimpleGlyph

## Contents

**Functions**

- [`num_points`](#num_points) - Returns the total number of points.
- [`points`](#points) - Returns an iterator over the points in the glyph.
- [`read_points_fast`](#read_points_fast) - Reads points and flags into the provided buffers.

---

## read_fonts::tables::glyf::SimpleGlyph::num_points

*Function*

Returns the total number of points.

```rust
fn num_points(self: &Self) -> usize
```



## read_fonts::tables::glyf::SimpleGlyph::points

*Function*

Returns an iterator over the points in the glyph.

## Performance

This is slower than [read_points_fast](Self::read_points_fast) but
provides access to the points without requiring a preallocated buffer.

```rust
fn points(self: &Self) -> impl Trait
```



## read_fonts::tables::glyf::SimpleGlyph::read_points_fast

*Function*

Reads points and flags into the provided buffers.

Drops all flag bits except on-curve. The lengths of the buffers must be
equal to the value returned by [num_points](Self::num_points).

## Performance

As the name implies, this is faster than using the iterator returned by
[points](Self::points) so should be used when it is possible to
preallocate buffers.

```rust
fn read_points_fast<C>(self: &Self, points: & mut [Point<C>], flags: & mut [PointFlags]) -> Result<(), ReadError>
```




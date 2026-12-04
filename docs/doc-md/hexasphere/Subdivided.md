**hexasphere > Subdivided**

# Module: Subdivided

## Contents

**Functions**

- [`calculate_values`](#calculate_values)
- [`get_all_indices`](#get_all_indices)
- [`get_all_line_indices`](#get_all_line_indices)
- [`get_line_indices`](#get_line_indices)
- [`raw_data`](#raw_data)
- [`raw_points`](#raw_points)
- [`subdivide`](#subdivide)

---

## hexasphere::Subdivided::calculate_values

*Function*


Recalculate data after [`Self::subdivide()`].


```rust
fn calculate_values<impl FnMut(Vec3A) -> T>(self: & mut Self, generator: impl Trait)
```



## hexasphere::Subdivided::get_all_indices

*Function*


Gets the indices for the triangles making up the subdivided shape.

Each element of the returned [`Vec`] is an index into [`Self::raw_data`]
or [`Self::raw_points`] specifying the position of a triangle vertex.
The first three elements specify the three vertices of a triangle
to be drawn, and the next three elements specify another triangle,
and so on.

Together, these triangles cover the entire surface of the shape.


```rust
fn get_all_indices(self: &Self) -> Vec<u32>
```



## hexasphere::Subdivided::get_all_line_indices

*Function*


Returns a vector of indices for the wireframe of the subdivided mesh.

Each element in the returned [`Vec`] is an index into [`Self::raw_data`]
or [`Self::raw_points`] specifying the position of a triangle vertex.
The indices are formatted as "line strips"; that is, each vertex
should be connected to the previous by a line, except where a break is
specified.

The `breaks` function is run every time there is a necessary break in
the line strip. Use this to, for example, swap out the buffer using
[`std::mem::take`], or push a special break-marking index into the buffer.

`delta` is added to all of the indices pushed into the buffer, and
is generally intended to be used together with `breaks` to allow a
marker index at zero.
This marker index might be used to refer to a vertex with position
set to NaN, or parsed in some other way by the graphics API the indices
are fed to.


```rust
fn get_all_line_indices<impl FnMut(&mut Vec<u32>)>(self: &Self, delta: usize, breaks: impl Trait) -> Vec<u32>
```



## hexasphere::Subdivided::get_line_indices

*Function*


Appends indices for the wireframe of the subdivided form of
the specified main triangle to `buffer`.

This is equivalent to [`Self::get_all_line_indices`] except that it
selects a single main triangle from the base shape. See its documentation
for the format of the result, and how to use `delta` and `breaks`.


```rust
fn get_line_indices<impl FnMut(&mut Vec<u32>)>(self: &Self, buffer: & mut Vec<u32>, triangle: usize, delta: usize, breaks: impl Trait)
```



## hexasphere::Subdivided::raw_data

*Function*


Returns the custom data for each vertex created by the generator function.

The length of this slice is equal to the number of vertices in the subdivided shape.


```rust
fn raw_data(self: &Self) -> &[T]
```



## hexasphere::Subdivided::raw_points

*Function*


The vertex positions created by the subdivision process.


```rust
fn raw_points(self: &Self) -> &[Vec3A]
```



## hexasphere::Subdivided::subdivide

*Function*


Increases the current subdivision count by `amount`.

After calling this, you must call [`Self::calculate_values()`]
to compute new vertex data.


```rust
fn subdivide(self: & mut Self, amount: usize)
```




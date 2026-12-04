**wgpu**

# Module: wgpu

## Contents

**Modules**

- [`util`](#util) - Utility structures and functions that are built on top of the main `wgpu` API.

**Macros**

- [`include_spirv_raw`](#include_spirv_raw) - Macro to load raw SPIR-V data statically, for use with [`Features::PASSTHROUGH_SHADERS`].
- [`include_wgsl`](#include_wgsl) - Load WGSL source code from a file at compile time.
- [`vertex_attr_array`](#vertex_attr_array) - Macro to produce an array of [`VertexAttribute`].

---

## wgpu::include_spirv_raw

*Declarative Macro*

Macro to load raw SPIR-V data statically, for use with [`Features::PASSTHROUGH_SHADERS`].

It ensures the word alignment as well as the magic number.

[`Features::PASSTHROUGH_SHADERS`]: crate::Features::PASSTHROUGH_SHADERS

```rust
macro_rules! include_spirv_raw {
    ($($token:tt)*) => { ... };
}
```



## wgpu::include_wgsl

*Declarative Macro*

Load WGSL source code from a file at compile time.

The loaded path is relative to the path of the file containing the macro call, in the same way
as [`include_str!`] operates.

```ignore
fn main() {
    let module: ShaderModuleDescriptor = include_wgsl!("shader.wgsl");
}
```

```rust
macro_rules! include_wgsl {
    ($($token:tt)*) => { ... };
}
```



## Module: util

Utility structures and functions that are built on top of the main `wgpu` API.

Nothing in this module is a part of the WebGPU API specification;
they are unique to the `wgpu` library.



## wgpu::vertex_attr_array

*Declarative Macro*

Macro to produce an array of [`VertexAttribute`].

The input is a sequence of pairs of shader locations (expression of type [`u32`]) and
variant names of [`VertexFormat`].

The return value has type `[VertexAttribute; N]`, where `N` is the number of inputs.

Offsets are calculated automatically,
using the assumption that there is no padding or other data between attributes.

# Example

```
// Suppose that this is our vertex format:
#[repr(C, packed)]
struct Vertex {
    foo: [f32; 2],
    bar: f32,
    baz: [u16; 4],
}

// Then these attributes match it:
let attrs = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Float32,
    2 => Uint16x4,
];

// Here's the full data structure the macro produced:
use wgpu::{VertexAttribute as A, VertexFormat as F};
assert_eq!(attrs, [
    A { format: F::Float32x2, offset:  0, shader_location: 0, },
    A { format: F::Float32,   offset:  8, shader_location: 1, },
    A { format: F::Uint16x4,  offset: 12, shader_location: 2, },
]);
```

See [`VertexBufferLayout`] for an example building on this one.

```rust
macro_rules! vertex_attr_array {
    ($($location:expr => $format:ident),* $(,)?) => { ... };
}
```




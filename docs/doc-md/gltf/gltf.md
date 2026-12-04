**gltf**

# Module: gltf

## Contents

**Modules**

- [`accessor`](#accessor) - Accessors for reading vertex attributes from buffer views.
- [`animation`](#animation) - Animations, their channels, targets, and samplers.
- [`binary`](#binary) - Primitives for working with binary glTF.
- [`buffer`](#buffer) - Buffers and buffer views.
- [`camera`](#camera) - Cameras and their projections.
- [`image`](#image) - Images that may be used by textures.
- [`iter`](#iter) - Iterators for walking the glTF node hierarchy.
- [`khr_lights_punctual`](#khr_lights_punctual) - Support for the `KHR_lights_punctual` extension.
- [`material`](#material) - Material properties of primitives.
- [`mesh`](#mesh) - Meshes and their primitives.
- [`scene`](#scene) - The glTF node heirarchy.
- [`skin`](#skin) - Mesh skinning primitives.
- [`texture`](#texture) - Textures and their samplers.

**Structs**

- [`Document`](#document) - glTF JSON wrapper.
- [`Gltf`](#gltf) - glTF JSON wrapper plus binary payload.

**Enums**

- [`Error`](#error) - Represents a runtime error.

**Type Aliases**

- [`Result`](#result) - Result type for convenience.

---

## gltf::Document

*Struct*

glTF JSON wrapper.

**Tuple Struct**: `()`

**Methods:**

- `fn from_json(json: json::Root) -> Result<Self>` - Loads glTF from pre-deserialized JSON.
- `fn from_json_without_validation(json: json::Root) -> Self` - Loads glTF from pre-deserialized JSON without performing
- `fn into_json(self: Self) -> json::Root` - Unwraps the glTF document.
- `fn as_json(self: &Self) -> &json::Root` - Unwraps the glTF document, without consuming it.
- `fn accessors(self: &Self) -> iter::Accessors` - Returns an `Iterator` that visits the accessors of the glTF asset.
- `fn animations(self: &Self) -> iter::Animations` - Returns an `Iterator` that visits the animations of the glTF asset.
- `fn buffers(self: &Self) -> iter::Buffers` - Returns an `Iterator` that visits the pre-loaded buffers of the glTF asset.
- `fn cameras(self: &Self) -> iter::Cameras` - Returns an `Iterator` that visits the cameras of the glTF asset.
- `fn default_scene(self: &Self) -> Option<Scene>` - Returns the default scene, if provided.
- `fn extensions_used(self: &Self) -> iter::ExtensionsUsed` - Returns the extensions referenced in this .document file.
- `fn extensions_required(self: &Self) -> iter::ExtensionsRequired` - Returns the extensions required to load and render this asset.
- `fn images(self: &Self) -> iter::Images` - Returns an `Iterator` that visits the pre-loaded images of the glTF asset.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn lights(self: &Self) -> Option<iter::Lights>` - Returns an `Iterator` that visits the lights of the glTF asset as defined by the
- `fn materials(self: &Self) -> iter::Materials` - Returns an `Iterator` that visits the materials of the glTF asset.
- `fn meshes(self: &Self) -> iter::Meshes` - Returns an `Iterator` that visits the meshes of the glTF asset.
- `fn nodes(self: &Self) -> iter::Nodes` - Returns an `Iterator` that visits the nodes of the glTF asset.
- `fn samplers(self: &Self) -> iter::Samplers` - Returns an `Iterator` that visits the samplers of the glTF asset.
- `fn scenes(self: &Self) -> iter::Scenes` - Returns an `Iterator` that visits the scenes of the glTF asset.
- `fn skins(self: &Self) -> iter::Skins` - Returns an `Iterator` that visits the skins of the glTF asset.
- `fn textures(self: &Self) -> iter::Textures` - Returns an `Iterator` that visits the textures of the glTF asset.
- `fn views(self: &Self) -> iter::Views` - Returns an `Iterator` that visits the pre-loaded buffer views of the glTF

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::Error

*Enum*

Represents a runtime error.

**Variants:**
- `Binary(binary::Error)` - GLB parsing error.
- `Deserialize(json::Error)` - JSON deserialization error.
- `Io(std::io::Error)` - Standard I/O error.
- `Validation(Vec<(json::Path, json::validation::Error)>)` - glTF validation error.

**Traits:** Error

**Trait Implementations:**

- **From**
  - `fn from(err: json::Error) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(err: binary::Error) -> Self`
- **From**
  - `fn from(errs: Vec<(json::Path, json::validation::Error)>) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(err: std::io::Error) -> Self`



## gltf::Gltf

*Struct*

glTF JSON wrapper plus binary payload.

**Fields:**
- `document: Document` - The glTF JSON wrapper.
- `blob: Option<Vec<u8>>` - The glTF binary payload in the case of binary glTF.

**Methods:**

- `fn open<P>(path: P) -> Result<Self>` - Convenience function that loads glTF from the file system.
- `fn from_reader_without_validation<R>(reader: R) -> Result<Self>` - Loads glTF from a reader without performing validation checks.
- `fn from_reader<R>(reader: R) -> Result<Self>` - Loads glTF from a reader.
- `fn from_slice_without_validation(slice: &[u8]) -> Result<Self>` - Loads glTF from a slice of bytes without performing validation
- `fn from_slice(slice: &[u8]) -> Result<Self>` - Loads glTF from a slice of bytes.

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## gltf::Result

*Type Alias*: `result::Result<T, Error>`

Result type for convenience.



## Module: accessor

Accessors for reading vertex attributes from buffer views.
# Basic usage

Visiting the accessors of a glTF asset.

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
# let gltf = gltf::Gltf::open("examples/Box.gltf")?;
for accessor in gltf.accessors() {
    println!("Accessor #{}", accessor.index());
    println!("offset: {:?}", accessor.offset());
    println!("count: {}", accessor.count());
    println!("data_type: {:?}", accessor.data_type());
    println!("dimensions: {:?}", accessor.dimensions());
}
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```

# Utility functions

Reading the values from the `vec3` accessors of a glTF asset.

## Note

The [`Iter`] utility is a low-level iterator intended for use in special
cases. The average user is expected to use reader abstractions such as
[`mesh::Reader`].

[`Iter`]: struct.Iter.html
[`mesh::Reader`]: ../mesh/struct.Reader.html

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
# use gltf::accessor::{DataType, Dimensions, Iter};
let (gltf, buffers, _) = gltf::import("examples/Box.gltf")?;
let get_buffer_data = |buffer: gltf::Buffer| buffers.get(buffer.index()).map(|x| &*x.0);
for accessor in gltf.accessors() {
    match (accessor.data_type(), accessor.dimensions()) {
        (DataType::F32, Dimensions::Vec3) => {
            if let Some(iter) = Iter::<[f32; 3]>::new(accessor, get_buffer_data) {
                for item in iter {
                    println!("{:?}", item);
                }
            }
        }
        _ => {},
    }
}
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```



## Module: animation

Animations, their channels, targets, and samplers.



## Module: binary

Primitives for working with binary glTF.



## Module: buffer

Buffers and buffer views.



## Module: camera

Cameras and their projections.



## Module: image

Images that may be used by textures.



## Module: iter

Iterators for walking the glTF node hierarchy.



## Module: khr_lights_punctual

Support for the `KHR_lights_punctual` extension.



## Module: material

Material properties of primitives.



## Module: mesh

Meshes and their primitives.
# Basic usage

Listing the attributes of each mesh primitive in a glTF asset.

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
# let gltf = gltf::Gltf::open("examples/Box.gltf")?;
for mesh in gltf.meshes() {
   println!("Mesh #{}", mesh.index());
   for primitive in mesh.primitives() {
       println!("- Primitive #{}", primitive.index());
       for (semantic, _) in primitive.attributes() {
           println!("-- {:?}", semantic);
       }
   }
}
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```

# Reader utility

Printing the vertex positions of each primitive of each mesh in
a glTF asset.

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
let (gltf, buffers, _) = gltf::import("examples/Box.gltf")?;
for mesh in gltf.meshes() {
   println!("Mesh #{}", mesh.index());
   for primitive in mesh.primitives() {
       println!("- Primitive #{}", primitive.index());
       let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
       if let Some(iter) = reader.read_positions() {
           for vertex_position in iter {
               println!("{:?}", vertex_position);
           }
       }
   }
}
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```



## Module: scene

The glTF node heirarchy.



## Module: skin

Mesh skinning primitives.



## Module: texture

Textures and their samplers.




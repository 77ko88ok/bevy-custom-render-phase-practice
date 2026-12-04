# gltf

glTF 2.0 loader

This crate is intended to load [glTF 2.0], a file format designed for the
efficient runtime transmission of 3D scenes. The crate aims to provide
rustic utilities that make working with glTF simple and intuitive.

# Installation

Add `gltf` to your `Cargo.toml`:

```toml
[dependencies.gltf]
version = "1"
```

# Examples

## Basic usage

Walking the node hierarchy.

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
# use gltf::Gltf;
let gltf = Gltf::open("examples/Box.gltf")?;
for scene in gltf.scenes() {
    for node in scene.nodes() {
        println!(
            "Node #{} has {} children",
            node.index(),
            node.children().count(),
        );
    }
}
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```

## Import function

Reading a glTF document plus its buffers and images from the
file system.

```
# fn run() -> Result<(), Box<dyn std::error::Error>> {
let (document, buffers, images) = gltf::import("examples/Box.gltf")?;
assert_eq!(buffers.len(), document.buffers().count());
assert_eq!(images.len(), document.images().count());
# Ok(())
# }
# fn main() {
#    let _ = run().expect("runtime error");
# }
```

### Note

This function is provided as a convenience for loading glTF and associated
resources from the file system. It is suitable for real world use but may
not be suitable for all real world use cases. More complex import scenarios
such downloading from web URLs are not handled by this function. These
scenarios are delegated to the user.

You can read glTF without loading resources by constructing the [`Gltf`]
(standard glTF) or [`Glb`] (binary glTF) data structures explicitly. Buffer
and image data can then be imported separately using [`import_buffers`] and
[`import_images`] respectively.

[glTF 2.0]: https://www.khronos.org/gltf
[`Gltf`]: struct.Gltf.html
[`Glb`]: struct.Glb.html
[`Node`]: struct.Node.html
[`Scene`]: struct.Scene.html

## Modules

### [`gltf`](gltf.md)

*1 enum, 1 type alias, 13 modules, 2 structs*

### [`accessor`](accessor.md)

*1 struct, 2 modules*

### [`accessor::sparse`](accessor/sparse.md)

*1 enum, 3 structs*

### [`accessor::util`](accessor/util.md)

*1 trait, 2 enums, 2 structs*

### [`animation`](animation.md)

*2 modules, 4 structs*

### [`animation::iter`](animation/iter.md)

*2 structs*

### [`animation::util`](animation/util.md)

*1 struct, 2 modules, 3 enums, 3 type aliases*

### [`animation::util::morph_target_weights`](animation/util/morph_target_weights.md)

*1 trait, 6 structs*

### [`animation::util::rotations`](animation/util/rotations.md)

*1 trait, 6 structs*

### [`binary`](binary.md)

*2 enums, 2 structs*

### [`buffer`](buffer.md)

*1 enum, 2 structs*

### [`camera`](camera.md)

*1 enum, 3 structs*

### [`image`](image.md)

*1 enum, 1 struct*

### [`iter`](iter.md)

*16 structs*

### [`khr_lights_punctual`](khr_lights_punctual.md)

*1 enum, 1 struct*

### [`material`](material.md)

*7 structs*

### [`mesh`](mesh.md)

*2 modules, 2 type aliases, 5 structs*

### [`mesh::iter`](mesh/iter.md)

*3 structs*

### [`mesh::util`](mesh/util.md)

*1 struct, 5 enums, 5 modules, 6 type aliases*

### [`mesh::util::colors`](mesh/util/colors.md)

*1 trait, 7 structs*

### [`mesh::util::indices`](mesh/util/indices.md)

*1 trait, 2 structs*

### [`mesh::util::joints`](mesh/util/joints.md)

*1 trait, 2 structs*

### [`mesh::util::tex_coords`](mesh/util/tex_coords.md)

*1 trait, 4 structs*

### [`mesh::util::weights`](mesh/util/weights.md)

*1 trait, 4 structs*

### [`scene`](scene.md)

*1 enum, 1 module, 2 structs*

### [`scene::iter`](scene/iter.md)

*2 structs*

### [`skin`](skin.md)

*1 struct, 2 modules*

### [`skin::iter`](skin/iter.md)

*1 struct*

### [`skin::util`](skin/util.md)

*1 struct, 1 type alias*

### [`texture`](texture.md)

*4 structs*


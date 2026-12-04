**bevy_gltf > label**

# Module: label

## Contents

**Enums**

- [`GltfAssetLabel`](#gltfassetlabel) - Labels that can be used to load part of a glTF

---

## bevy_gltf::label::GltfAssetLabel

*Enum*

Labels that can be used to load part of a glTF

You can use [`GltfAssetLabel::from_asset`] to add it to an asset path

```
# use bevy_ecs::prelude::*;
# use bevy_asset::prelude::*;
# use bevy_world_serialization::prelude::*;
# use bevy_gltf::prelude::*;

fn load_gltf_scene(asset_server: Res<AssetServer>) {
    let gltf_scene: Handle<WorldAsset> = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/FlightHelmet/FlightHelmet.gltf"));
}
```

Or when formatting a string for the path

```
# use bevy_ecs::prelude::*;
# use bevy_asset::prelude::*;
# use bevy_world_serialization::prelude::*;
# use bevy_gltf::prelude::*;

fn load_gltf_scene(asset_server: Res<AssetServer>) {
    let gltf_scene: Handle<WorldAsset> = asset_server.load(format!("models/FlightHelmet/FlightHelmet.gltf#{}", GltfAssetLabel::Scene(0)));
}
```

**Variants:**
- `Scene(usize)` - `Scene{}`: glTF Scene as a Bevy [`WorldAsset`](bevy_world_serialization::WorldAsset)
- `Node(usize)` - `Node{}`: glTF Node as a [`GltfNode`](crate::GltfNode)
- `Mesh(usize)` - `Mesh{}`: glTF Mesh as a [`GltfMesh`](crate::GltfMesh)
- `Primitive{ mesh: usize, primitive: usize }` - `Mesh{}/Primitive{}`: glTF Primitive as a Bevy [`Mesh`](bevy_mesh::Mesh)
- `Texture(usize)` - `Texture{}`: glTF Texture as a Bevy [`Image`](bevy_image::prelude::Image)
- `Material{ index: usize, is_scale_inverted: bool }` - `Material{}`: glTF Material as Bevy [`GltfMaterial`](crate::GltfMaterial)
- `DefaultMaterial` - `DefaultMaterial`: glTF's default Material
- `Animation(usize)` - `Animation{}`: glTF Animation as Bevy [`AnimationClip`](bevy_animation::AnimationClip)
- `Skin(usize)` - `Skin{}`: glTF mesh skin as [`GltfSkin`](crate::GltfSkin)
- `InverseBindMatrices(usize)` - `Skin{}/InverseBindMatrices`: glTF mesh skin matrices as Bevy

**Methods:**

- `fn from_asset<impl Into<AssetPath<'static>>>(self: &Self, path: impl Trait) -> AssetPath<'static>` - Add this label to an asset path

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`




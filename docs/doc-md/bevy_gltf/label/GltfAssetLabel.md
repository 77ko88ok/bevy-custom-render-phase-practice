**bevy_gltf > label > GltfAssetLabel**

# Module: label::GltfAssetLabel

## Contents

**Functions**

- [`from_asset`](#from_asset) - Add this label to an asset path

---

## bevy_gltf::label::GltfAssetLabel::from_asset

*Function*

Add this label to an asset path

```
# use bevy_ecs::prelude::*;
# use bevy_asset::prelude::*;
# use bevy_world_serialization::prelude::*;
# use bevy_gltf::prelude::*;

fn load_gltf_scene(asset_server: Res<AssetServer>) {
    let gltf_scene: Handle<WorldAsset> = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/FlightHelmet/FlightHelmet.gltf"));
}
```

```rust
fn from_asset<impl Into<AssetPath<'static>>>(self: &Self, path: impl Trait) -> AssetPath<'static>
```




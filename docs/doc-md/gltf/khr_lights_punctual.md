**gltf > khr_lights_punctual**

# Module: khr_lights_punctual

## Contents

**Structs**

- [`Light`](#light) - A light in the scene.

**Enums**

- [`Kind`](#kind) - Light subcategory.

---

## gltf::khr_lights_punctual::Kind

*Enum*

Light subcategory.

**Variants:**
- `Directional` - Directional lights are light sources that act as though they are infinitely far away
- `Point` - Point lights emit light in all directions from their position in space; rotation and
- `Spot{ inner_cone_angle: f32, outer_cone_angle: f32 }` - Spot lights emit light in a cone in the direction of the local -z axis. The angle and



## gltf::khr_lights_punctual::Light

*Struct*

A light in the scene.

**Generic Parameters:**
- 'a

**Methods:**

- `fn color(self: &Self) -> [f32; 3]` - Color of the light source.
- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn extras(self: &Self) -> &'a Extras` - Optional application specific data.
- `fn intensity(self: &Self) -> f32` - Intensity of the light source. `point` and `spot` lights use luminous intensity
- `fn range(self: &Self) -> Option<f32>` - A distance cutoff at which the light's intensity may be considered to have reached
- `fn kind(self: &Self) -> Kind` - Specifies the light subcategory.




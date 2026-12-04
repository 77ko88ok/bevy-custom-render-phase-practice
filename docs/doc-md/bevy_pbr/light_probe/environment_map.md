**bevy_pbr > light_probe > environment_map**

# Module: light_probe::environment_map

## Contents

**Structs**

- [`EnvironmentMapIds`](#environmentmapids) - Like [`EnvironmentMapLight`], but contains asset IDs instead of handles.
- [`EnvironmentMapViewLightProbeInfo`](#environmentmapviewlightprobeinfo) - Information about the environment map attached to the view, if any. This is

---

## bevy_pbr::light_probe::environment_map::EnvironmentMapIds

*Struct*

Like [`EnvironmentMapLight`], but contains asset IDs instead of handles.

This is for use in the render app.

**Fields:**
- `diffuse: bevy_asset::AssetId<bevy_image::Image>` - The blurry image that represents diffuse radiance surrounding a region.
- `specular: bevy_asset::AssetId<bevy_image::Image>` - The typically-sharper, mipmapped image that represents specular radiance

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExtractInstance**
  - `fn extract(item: QueryItem<<Self as >::QueryData>) -> Option<Self>`



## bevy_pbr::light_probe::environment_map::EnvironmentMapViewLightProbeInfo

*Struct*

Information about the environment map attached to the view, if any. This is
a global environment map that lights everything visible in the view, as
opposed to a light probe which affects only a specific area.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`




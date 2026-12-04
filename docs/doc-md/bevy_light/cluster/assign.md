**bevy_light > cluster > assign**

# Module: cluster::assign

## Contents

**Enums**

- [`ClusterableObjectType`](#clusterableobjecttype) - Data needed to assign objects to clusters that's specific to the type of

**Functions**

- [`calculate_cluster_factors`](#calculate_cluster_factors)

---

## bevy_light::cluster::assign::ClusterableObjectType

*Enum*

Data needed to assign objects to clusters that's specific to the type of
clusterable object.

**Variants:**
- `PointLight{ shadow_maps_enabled: bool, volumetric: bool }` - Data needed to assign point lights to clusters.
- `SpotLight{ shadow_maps_enabled: bool, volumetric: bool, outer_angle: f32 }` - Data needed to assign spot lights to clusters.
- `RectLight` - Marks that the clusterable object is a rectangle light.
- `ReflectionProbe` - Marks that the clusterable object is a reflection probe.
- `IrradianceVolume` - Marks that the clusterable object is an irradiance volume.
- `Decal` - Marks that the clusterable object is a decal.

**Methods:**

- `fn ordering(self: &Self) -> (u8, bool, bool)` - Returns a tuple that can be sorted to obtain the order in which indices

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_light::cluster::assign::calculate_cluster_factors

*Function*

```rust
fn calculate_cluster_factors(near: f32, far: f32, z_slices: f32, is_orthographic: bool) -> bevy_math::Vec2
```




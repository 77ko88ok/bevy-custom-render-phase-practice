**bevy_pbr > light_probe**

# Module: light_probe

## Contents

**Modules**

- [`environment_map`](#environment_map) - Environment maps and reflection probes.
- [`generate`](#generate) - Like [`EnvironmentMapLight`], but filtered in realtime from a cubemap.
- [`irradiance_volume`](#irradiance_volume) - Irradiance volumes, also known as voxel global illumination.

**Structs**

- [`LightProbePlugin`](#lightprobeplugin) - Adds support for light probes: cuboid bounding regions that apply global
- [`LightProbesBuffer`](#lightprobesbuffer) - A GPU buffer that stores information about all light probes.
- [`LightProbesUniform`](#lightprobesuniform) - A per-view shader uniform that specifies all the light probes that the view
- [`RenderLightProbeFlags`](#renderlightprobeflags) - Various flags that can be associated with light probes.
- [`RenderViewLightProbes`](#renderviewlightprobes) - A component, part of the render world, that stores the mapping from asset ID
- [`ViewLightProbesUniformOffset`](#viewlightprobesuniformoffset) - A component attached to each camera in the render world that stores the

**Traits**

- [`LightProbeComponent`](#lightprobecomponent) - A trait implemented by all components that represent light probes.

**Constants**

- [`MAX_VIEW_LIGHT_PROBES`](#max_view_light_probes) - The maximum number of each type of light probe that each view will consider.

---

## bevy_pbr::light_probe::LightProbeComponent

*Trait*

A trait implemented by all components that represent light probes.

Currently, the two light probe types are [`EnvironmentMapLight`] and
[`IrradianceVolume`], for reflection probes and irradiance volumes
respectively.

Most light probe systems are written to be generic over the type of light
probe. This allows much of the code to be shared and enables easy addition
of more light probe types (e.g. real-time reflection planes) in the future.

**Methods:**

- `AssetId`: Holds [`AssetId`]s of the texture or textures that this light probe
- `ViewLightProbeInfo`: If the light probe can be attached to the view itself (as opposed to a
- `QueryData`: Any additional query data needed to determine the
- `id`: Returns the asset ID or asset IDs of the texture or textures referenced
- `intensity`: Returns the intensity of this light probe.
- `flags`: Returns the appropriate value of [`RenderLightProbeFlags`] for this
- `create_render_view_light_probes`: Creates an instance of [`RenderViewLightProbes`] containing all the
- `get_world_from_light_matrix`: Given the matrix value of the `GlobalTransform` of the light probe,
- `parallax_correction_bounds`: Returns the appropriate parallax correction bounds, as half extents in



## bevy_pbr::light_probe::LightProbePlugin

*Struct*

Adds support for light probes: cuboid bounding regions that apply global
illumination to objects within them.

This also adds support for view environment maps: diffuse and specular
cubemaps applied to all objects that a view renders.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::light_probe::LightProbesBuffer

*Struct*

A GPU buffer that stores information about all light probes.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::light_probe::LightProbesUniform

*Struct*

A per-view shader uniform that specifies all the light probes that the view
takes into account.

**Traits:** ShaderSize

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::light_probe::MAX_VIEW_LIGHT_PROBES

*Constant*: `usize`

The maximum number of each type of light probe that each view will consider.

Because the fragment shader does a linear search through the list for each
fragment, this number needs to be relatively small.



## bevy_pbr::light_probe::RenderLightProbeFlags

*Struct*

Various flags that can be associated with light probes.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<RenderLightProbeFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<RenderLightProbeFlags>` - Yield a set of contained named flags values.

**Traits:** Copy, PublicFlags

**Trait Implementations:**

- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> RenderLightProbeFlags`
  - `fn all_named() -> RenderLightProbeFlags`
- **BitOr**
  - `fn bitor(self: Self, other: RenderLightProbeFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.



## bevy_pbr::light_probe::RenderViewLightProbes

*Struct*

A component, part of the render world, that stores the mapping from asset ID
or IDs to the texture index in the appropriate binding arrays.

Cubemap textures belonging to environment maps are collected into binding
arrays, and the index of each texture is presented to the shader for runtime
lookup. 3D textures belonging to reflection probes are likewise collected
into binding arrays, and the shader accesses the 3D texture by index.

This component is attached to each view in the render world, because each
view may have a different set of light probes that it considers and therefore
the texture indices are per-view.

**Generic Parameters:**
- C

**Fields:**
- `binding_index_to_textures: Vec<<C as >::AssetId>` - The list of environment maps presented to the shader, in order.
- `main_entity_to_render_light_probe_index: bevy_render::MainEntityHashMap<u32>` - A mapping from the main world entity to the index in

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::ViewLightProbesUniformOffset

*Struct*

A component attached to each camera in the render world that stores the
index of the [`LightProbesUniform`] in the [`LightProbesBuffer`].

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## Module: environment_map

Environment maps and reflection probes.

An *environment map* consists of a pair of diffuse and specular cubemaps
that together reflect the static surrounding area of a region in space. When
available, the PBR shader uses these to apply diffuse light and calculate
specular reflections.

Environment maps come in two flavors, depending on what other components the
entities they're attached to have:

1. If attached to a view, they represent the objects located a very far
   distance from the view, in a similar manner to a skybox. Essentially, these
   *view environment maps* represent a higher-quality replacement for
   [`AmbientLight`](bevy_light::AmbientLight) for outdoor scenes. The indirect light from such
   environment maps are added to every point of the scene, including
   interior enclosed areas.

2. If attached to a [`bevy_light::LightProbe`], environment maps represent the immediate
   surroundings of a specific location in the scene. These types of
   environment maps are known as *reflection probes*.

Typically, environment maps are static (i.e. "baked", calculated ahead of
time) and so only reflect fixed static geometry. The environment maps must
be pre-filtered into a pair of cubemaps, one for the diffuse component and
one for the specular component, according to the [split-sum approximation].
To pre-filter your environment map, you can use the [glTF IBL Sampler] or
its [artist-friendly UI]. The diffuse map uses the Lambertian distribution,
while the specular map uses the GGX distribution.

The Khronos Group has [several pre-filtered environment maps] available for
you to use.

Currently, reflection probes (i.e. environment maps attached to light
probes) use binding arrays (also known as bindless textures) and
consequently aren't supported on WebGL2 or WebGPU. Environment
maps attached to views are, however, supported on all platforms.

[split-sum approximation]: https://cdn2.unrealengine.com/Resources/files/2013SiggraphPresentationsNotes-26915738.pdf

[glTF IBL Sampler]: https://github.com/KhronosGroup/glTF-IBL-Sampler

[artist-friendly UI]: https://github.com/pcwalton/gltf-ibl-sampler-egui

[several pre-filtered environment maps]: https://github.com/KhronosGroup/glTF-Sample-Environments



## Module: generate

Like [`EnvironmentMapLight`], but filtered in realtime from a cubemap.

An environment map needs to be processed to be able to support uses beyond a simple skybox,
such as reflections, and ambient light contribution.
This process is called filtering, and can either be done ahead of time (prefiltering), or
in realtime, although at a reduced quality. Prefiltering is preferred, but not always possible:
sometimes you only gain access to an environment map at runtime, for whatever reason.
Typically this is from realtime reflection probes, but can also be from other sources.

In any case, Bevy supports both modes of filtering.
This module provides realtime filtering via [`bevy_light::GeneratedEnvironmentMapLight`].
For prefiltered environment maps, see [`bevy_light::EnvironmentMapLight`].
These components are intended to be added to a camera.



## Module: irradiance_volume

Irradiance volumes, also known as voxel global illumination.

An *irradiance volume* is a cuboid voxel region consisting of
regularly-spaced precomputed samples of diffuse indirect light. They're
ideal if you have a dynamic object such as a character that can move about
static non-moving geometry such as a level in a game, and you want that
dynamic object to be affected by the light bouncing off that static
geometry.

To use irradiance volumes, you need to precompute, or *bake*, the indirect
light in your scene. Bevy doesn't currently come with a way to do this.
Fortunately, [Blender] provides a [baking tool] as part of the Eevee
renderer, and its irradiance volumes are compatible with those used by Bevy.
The [`bevy-baked-gi`] project provides a tool, `export-blender-gi`, that can
extract the baked irradiance volumes from the Blender `.blend` file and
package them up into a `.ktx2` texture for use by the engine. See the
documentation in the `bevy-baked-gi` project for more details on this
workflow.

Like all light probes in Bevy, irradiance volumes are 1×1×1 cubes, centered
on the origin, that can be arbitrarily scaled, rotated, and positioned in a
scene with the [`bevy_transform::components::Transform`] component. The 3D
voxel grid will be stretched to fill the interior of the cube, with linear
interpolation, and the illumination from the irradiance volume will apply to
all fragments within that bounding region.

Bevy's irradiance volumes are based on Valve's [*ambient cubes*] as used in
*Half-Life 2* ([Mitchell 2006, slide 27]). These encode a single color of
light from the six 3D cardinal directions and blend the sides together
according to the surface normal. For an explanation of why ambient cubes
were chosen over spherical harmonics, see [Why ambient cubes?] below.

If you wish to use a tool other than `export-blender-gi` to produce the
irradiance volumes, you'll need to pack the irradiance volumes in the
following format. The irradiance volume of resolution *(Rx, Ry, Rz)* is
expected to be a 3D texture of dimensions *(Rx, 2Ry, 3Rz)*. The unnormalized
texture coordinate *(s, t, p)* of the voxel at coordinate *(x, y, z)* with
side *S* ∈ *{-X, +X, -Y, +Y, -Z, +Z}* is as follows:

```text
s = x

t = y + ⎰  0 if S ∈ {-X, -Y, -Z}
        ⎱ Ry if S ∈ {+X, +Y, +Z}

        ⎧   0 if S ∈ {-X, +X}
p = z + ⎨  Rz if S ∈ {-Y, +Y}
        ⎩ 2Rz if S ∈ {-Z, +Z}
```

Visually, in a left-handed coordinate system with Y up, viewed from the
right, the 3D texture looks like a stacked series of voxel grids, one for
each cube side, in this order:

| **+X** | **+Y** | **+Z** |
| ------ | ------ | ------ |
| **-X** | **-Y** | **-Z** |

A terminology note: Other engines may refer to irradiance volumes as *voxel
global illumination*, *VXGI*, or simply as *light probes*. Sometimes *light
probe* refers to what Bevy calls a reflection probe. In Bevy, *light probe*
is a generic term that encompasses all cuboid bounding regions that capture
indirect illumination, whether based on voxels or not.

Note that, if binding arrays aren't supported (e.g. on WebGPU or WebGL 2),
then only the closest irradiance volume to the view will be taken into
account during rendering. The required `wgpu` features are
[`bevy_render::settings::WgpuFeatures::TEXTURE_BINDING_ARRAY`] and
[`bevy_render::settings::WgpuFeatures::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING`].

## Why ambient cubes?

This section describes the motivation behind the decision to use ambient
cubes in Bevy. It's not needed to use the feature; feel free to skip it
unless you're interested in its internal design.

Bevy uses *Half-Life 2*-style ambient cubes (usually abbreviated as *HL2*)
as the representation of irradiance for light probes instead of the
more-popular spherical harmonics (*SH*). This might seem to be a surprising
choice, but it turns out to work well for the specific case of voxel
sampling on the GPU. Spherical harmonics have two problems that make them
less ideal for this use case:

1. The level 1 spherical harmonic coefficients can be negative. That
   prevents the use of the efficient [RGB9E5 texture format], which only
   encodes unsigned floating point numbers, and forces the use of the
   less-efficient [RGBA16F format] if hardware interpolation is desired.

2. As an alternative to RGBA16F, level 1 spherical harmonics can be
   normalized and scaled to the SH0 base color, as [Frostbite] does. This
   allows them to be packed in standard LDR RGBA8 textures. However, this
   prevents the use of hardware trilinear filtering, as the nonuniform scale
   factor means that hardware interpolation no longer produces correct results.
   The 8 texture fetches needed to interpolate between voxels can be upwards of
   twice as slow as the hardware interpolation.

The following chart summarizes the costs and benefits of ambient cubes,
level 1 spherical harmonics, and level 2 spherical harmonics:

| Technique                | HW-interpolated samples | Texel fetches | Bytes per voxel | Quality |
| ------------------------ | ----------------------- | ------------- | --------------- | ------- |
| Ambient cubes            |                       3 |             0 |              24 | Medium  |
| Level 1 SH, compressed   |                       0 |            36 |              16 | Low     |
| Level 1 SH, uncompressed |                       4 |             0 |              24 | Low     |
| Level 2 SH, compressed   |                       0 |            72 |              28 | High    |
| Level 2 SH, uncompressed |                       9 |             0 |              54 | High    |

(Note that the number of bytes per voxel can be reduced using various
texture compression methods, but the overall ratios remain similar.)

From these data, we can see that ambient cubes balance fast lookups (from
leveraging hardware interpolation) with relatively-small storage
requirements and acceptable quality. Hence, they were chosen for irradiance
volumes in Bevy.

[*ambient cubes*]: https://advances.realtimerendering.com/s2006/Mitchell-ShadingInValvesSourceEngine.pdf

[spherical harmonics]: https://en.wikipedia.org/wiki/Spherical_harmonic_lighting

[RGB9E5 texture format]: https://www.khronos.org/opengl/wiki/Small_Float_Formats#RGB9_E5

[RGBA16F format]: https://www.khronos.org/opengl/wiki/Small_Float_Formats#Low-bitdepth_floats

[Frostbite]: https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/gdc2018-precomputedgiobalilluminationinfrostbite.pdf#page=53

[Mitchell 2006, slide 27]: https://advances.realtimerendering.com/s2006/Mitchell-ShadingInValvesSourceEngine.pdf#page=27

[Blender]: http://blender.org/

[baking tool]: https://docs.blender.org/manual/en/latest/render/eevee/light_probes/volume.html

[`bevy-baked-gi`]: https://github.com/pcwalton/bevy-baked-gi

[Why ambient cubes?]: #why-ambient-cubes




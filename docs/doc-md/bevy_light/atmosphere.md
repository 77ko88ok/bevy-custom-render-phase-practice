**bevy_light > atmosphere**

# Module: atmosphere

## Contents

**Structs**

- [`Atmosphere`](#atmosphere) - Atmosphere for one planet. The entity's [`GlobalTransform`] is the planet center in world space.
- [`AtmosphereTemplate`](#atmospheretemplate)
- [`ScatteringMedium`](#scatteringmedium) - An asset that defines how a material scatters light.
- [`ScatteringTerm`](#scatteringterm) - An individual element of a [`ScatteringMedium`].

**Enums**

- [`Falloff`](#falloff) - Describes how the media in a [`ScatteringTerm`] is distributed.
- [`PhaseFunction`](#phasefunction) - Describes how a [`ScatteringTerm`] scatters light in different directions.

**Functions**

- [`extract_chromatic_phase_textures`](#extract_chromatic_phase_textures) - Resolves [`PhaseFunction::ChromaticTexture`] to [`PhaseFunction::ChromaticCurve`] when the image loads.

---

## bevy_light::atmosphere::Atmosphere

*Struct*

Atmosphere for one planet. The entity's [`GlobalTransform`] is the planet center in world space.

Add `AtmosphereSettings` to each 3D camera that should use it, the nearest atmosphere is used for rendering.

If [`GlobalTransform`] is still [`Default`] when this component is first added, it is placed `radius` units directly below the origin on the `Y` axis, so that the planet's normal is roughly `Vec3::Y` around the origin, likely where your camera/scene is located. Unless you're making a game set in space, this is probably what you want. Otherwise, feel free to override this default by setting a transform manually.

The scale on [`GlobalTransform`] rescales the planet in world space. Tune it with the radius offset
when your scene uses other units, like kilometer-sized scenes.
The rotation is ignored because the atmosphere is spherically symmetric.

**Fields:**
- `inner_radius: f32` - Radius of the planet
- `outer_radius: f32` - Radius at which we consider the atmosphere to 'end' for our
- `ground_albedo: bevy_math::Vec3` - An approximation of the average albedo (or color, roughly) of the
- `medium: bevy_asset::Handle<ScatteringMedium>` - A handle to a [`ScatteringMedium`], which describes the substance

**Methods:**

- `fn earth(medium: Handle<ScatteringMedium>) -> Self` - An atmosphere like that of earth. Use this with a [`ScatteringMedium::earth`] handle.
- `fn mars(medium: Handle<ScatteringMedium>) -> Self` - Martian atmosphere; use this with a [`ScatteringMedium::mars`] handle.

**Traits:** FromTemplate

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_add() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_light::atmosphere::AtmosphereTemplate

*Struct*

**Fields:**
- `inner_radius: <f32 as bevy_ecs::template::FromTemplate>::Template`
- `outer_radius: <f32 as bevy_ecs::template::FromTemplate>::Template`
- `ground_albedo: <bevy_math::Vec3 as bevy_ecs::template::FromTemplate>::Template`
- `medium: <bevy_asset::Handle<ScatteringMedium> as bevy_ecs::template::FromTemplate>::Template`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_light::atmosphere::Falloff

*Enum*

Describes how the media in a [`ScatteringTerm`] is distributed.

This is closely related to the optical density values [`ScatteringTerm::absorption`] and
[`ScatteringTerm::scattering`]. Most media aren't the same density everywhere;
near the edge of space Earth's atmosphere is much less dense, and it absorbs
and scatters less light.

[`Falloff`] determines how the density of a medium changes as a function of
an abstract "falloff parameter" `p`. `p = 1` denotes where the medium is the
densest, i.e. at the surface of the Earth, `p = 0` denotes where the medium
fades away completely, i.e. at the edge of space, and values between scale
linearly with distance, so `p = 0.5` would be halfway between the surface
and the edge of space.

When processing a [`ScatteringMedium`], the `absorption` and `scattering` values
for each [`ScatteringTerm`] are multiplied by the value of the falloff function, `f(p)`.

**Variants:**
- `Linear` - A simple linear falloff function, which essentially
- `Exponential{ scale: f32 }` - An exponential falloff function parametrized by a proportional scale.
- `Tent{ center: f32, width: f32 }` - A tent-shaped falloff function, which produces a triangular
- `Curve(alloc::sync::Arc<dyn Curve>)` - A falloff function defined by a custom curve.

**Methods:**

- `fn from_curve<impl Curve<f32> + Send + Sync + 'static>(curve: impl Trait) -> Self` - Returns a falloff function corresponding to a custom curve.
- `fn sample(self: &Self, p: f32) -> f32` - Evaluates the falloff function at the given coordinate.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_light::atmosphere::PhaseFunction

*Enum*

Describes how a [`ScatteringTerm`] scatters light in different directions.

A [phase function] is a function `f: [-1, 1] -> [0, ∞)`, symmetric about `x=0`
whose input is the cosine of the angle between an incoming light direction and
and outgoing light direction, and whose output is the proportion of the incoming
light that is actually scattered in that direction.

The phase function has an important effect on the "look" of a medium in a scene.
Media consisting of particles of a different size or shape scatter light differently,
and our brains are very good at telling the difference. A dust cloud, which might
correspond roughly to `PhaseFunction::Mie { asymmetry: 0.8 }`, looks quite different
from the rest of the sky (atmospheric gases), which correspond to `PhaseFunction::Rayleigh`

[phase function]: https://www.pbr-book.org/4ed/Volume_Scattering/Phase_Functions

**Variants:**
- `Isotropic` - A phase function that scatters light evenly in all directions.
- `Rayleigh` - A phase function representing [Rayleigh scattering].
- `Mie{ asymmetry: f32 }` - The [Henyey-Greenstein phase function], which approximates [Mie scattering].
- `Curve(alloc::sync::Arc<dyn Curve>)` - A phase function defined by a custom curve, where the input
- `ChromaticCurve(alloc::sync::Arc<dyn Curve>)` - A wavelength-dependent (chromatic) phase function returning linear RGB
- `ChromaticTexture(bevy_asset::Handle<bevy_image::Image>)` - A chromatic phase function sampled from an N×1 texture (R,G,B per column).

**Methods:**

- `fn from_curve<impl Curve<f32> + Send + Sync + 'static>(curve: impl Trait) -> Self` - A phase function defined by a custom curve.
- `fn from_chromatic_curve<impl Curve<LinearRgba> + Send + Sync + 'static>(curve: impl Trait) -> Self` - A wavelength-dependent phase function from a curve that returns linear RGBA.
- `fn from_chromatic_texture(image: Handle<Image>) -> Self` - A chromatic phase function from an N×1 texture. Resolved to a curve when loaded.
- `fn sample(self: &Self, neg_l_dot_v: f32) -> Option<LinearRgba>` - Samples the phase function at the given value in [-1, 1].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_light::atmosphere::ScatteringMedium

*Struct*

An asset that defines how a material scatters light.

In order to calculate how light passes through a medium,
you need three pieces of information:
- how much light the medium *absorbs* per unit length
- how much light the medium *scatters* per unit length
- what *directions* the medium is likely to scatter light in.

The first two are fairly simple, and are sometimes referred to together
(accurately enough) as the medium's [optical density].

The last, defined by a [phase function], is the most important in creating
the look of a medium. Our brains are very good at noticing (if unconsciously)
that a dust storm scatters light differently than a rain cloud, for example.
See the docs on [`PhaseFunction`] for more info.

In reality, media are often composed of multiple elements that scatter light
independently, for Earth's atmosphere is composed of the gas itself, but also
suspended dust and particulate. These each scatter light differently, and are
distributed in different amounts at different altitudes. In a [`ScatteringMedium`],
these are each represented by a [`ScatteringTerm`]

## Technical Details

A [`ScatteringMedium`] is represented on the GPU by a set of two LUTs, which
are re-created every time the asset is modified. See the docs on
`bevy_pbr::GpuScatteringMedium` for more info.

[optical density]: https://en.wikipedia.org/wiki/Optical_Density
[phase function]: https://www.pbr-book.org/4ed/Volume_Scattering/Phase_Functions

**Fields:**
- `label: Option<alloc::borrow::Cow<'static, str>>` - An optional label for the medium, used when creating the LUTs on the GPU.
- `falloff_resolution: u32` - The resolution at which to sample the falloff distribution of each
- `phase_resolution: u32` - The resolution at which to sample the phase function of each scattering
- `terms: smallvec::SmallVec<[ScatteringTerm; 1]>` - The list of [`ScatteringTerm`]s that compose this [`ScatteringMedium`]

**Methods:**

- `fn new<impl IntoIterator<Item = ScatteringTerm>>(falloff_resolution: u32, phase_resolution: u32, terms: impl Trait) -> Self` - Returns a scattering medium with a default label and the
- `fn with_label<impl Into<Cow<'static, str>>>(self: Self, label: impl Trait) -> Self` - Consumes and returns this scattering medium with a new label.
- `fn with_density_multiplier(self: Self, multiplier: f32) -> Self` - Consumes and returns this scattering medium with each scattering terms'
- `fn earth(falloff_resolution: u32, phase_resolution: u32) -> Self` - Returns a scattering medium representing an earth atmosphere.
- `fn mars(falloff_resolution: u32, phase_resolution: u32, dust_phase: Handle<Image>) -> Self` - Returns a scattering medium representing a Martian atmosphere [Schneegans et al. 2024].

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_light::atmosphere::ScatteringTerm

*Struct*

An individual element of a [`ScatteringMedium`].

A [`ScatteringMedium`] can be built out of a number of simpler [`ScatteringTerm`]s,
which correspond to an individual element of the medium. For example, Earth's
atmosphere would be (roughly) composed of two [`ScatteringTerm`]s: the atmospheric
gases themselves, which extend to the edge of space, and suspended dust particles,
which are denser but lie closer to the ground.

**Fields:**
- `absorption: bevy_math::Vec3` - This term's optical absorption density, or how much light of each wavelength
- `scattering: bevy_math::Vec3` - This term's optical scattering density, or how much light of each wavelength
- `falloff: Falloff` - This term's falloff distribution. See the docs on [`Falloff`] for more info.
- `phase: PhaseFunction` - This term's [phase function], which determines the character of how it

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_light::atmosphere::extract_chromatic_phase_textures

*Function*

Resolves [`PhaseFunction::ChromaticTexture`] to [`PhaseFunction::ChromaticCurve`] when the image loads.

```rust
fn extract_chromatic_phase_textures(reader: bevy_ecs::message::MessageReader<bevy_asset::AssetEvent<bevy_image::Image>>, images: bevy_ecs::Res<bevy_asset::Assets<bevy_image::Image>>, scattering_media: bevy_ecs::ResMut<bevy_asset::Assets<ScatteringMedium>>)
```




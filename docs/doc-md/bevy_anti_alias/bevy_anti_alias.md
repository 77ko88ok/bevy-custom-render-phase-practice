**bevy_anti_alias**

# Module: bevy_anti_alias

## Contents

**Modules**

- [`contrast_adaptive_sharpening`](#contrast_adaptive_sharpening)
- [`fxaa`](#fxaa)
- [`smaa`](#smaa) - Subpixel morphological antialiasing (SMAA).
- [`taa`](#taa)

**Structs**

- [`AntiAliasPlugin`](#antialiasplugin) - Adds fxaa, smaa, taa, contrast aware sharpening, and optional dlss support.

---

## bevy_anti_alias::AntiAliasPlugin

*Struct*

Adds fxaa, smaa, taa, contrast aware sharpening, and optional dlss support.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`



## Module: contrast_adaptive_sharpening



## Module: fxaa



## Module: smaa

Subpixel morphological antialiasing (SMAA).

[SMAA] is a 2011 antialiasing technique that takes an aliased image and
smooths out the *jaggies*, making edges smoother. It's been used in numerous
games and has become a staple postprocessing technique. Compared to MSAA,
SMAA has the advantage of compatibility with deferred rendering and
reduction of GPU memory bandwidth.  Compared to FXAA, SMAA has the advantage
of improved quality, but the disadvantage of reduced performance. Compared
to TAA, SMAA has the advantage of stability and lack of *ghosting*
artifacts, but has the disadvantage of not supporting temporal accumulation,
which have made SMAA less popular when advanced photorealistic rendering
features are used in recent years.

To use SMAA, add [`Smaa`] to a [`bevy_camera::Camera`]. In a
pinch, you can simply use the default settings (via the [`Default`] trait)
for a high-quality, high-performance appearance. When using SMAA, you will
likely want set [`bevy_render::view::Msaa`] to [`bevy_render::view::Msaa::Off`]
for every camera using SMAA.

Those who have used SMAA in other engines should be aware that Bevy doesn't
yet support the following more advanced features of SMAA:

* The temporal variant.

* Depth- and chroma-based edge detection.

* Predicated thresholding.

* Compatibility with SSAA and MSAA.

[SMAA]: https://www.iryoku.com/smaa/



## Module: taa




**bevy_post_process**

# Module: bevy_post_process

## Contents

**Modules**

- [`auto_exposure`](#auto_exposure)
- [`bloom`](#bloom)
- [`dof`](#dof) - Depth of field, a postprocessing effect that simulates camera focus.
- [`effect_stack`](#effect_stack) - Miscellaneous built-in postprocessing effects.
- [`motion_blur`](#motion_blur) - Per-object, per-pixel motion blur.
- [`msaa_writeback`](#msaa_writeback)

**Structs**

- [`PostProcessPlugin`](#postprocessplugin) - Adds bloom, motion blur, depth of field, and chromatic aberration support.

---

## bevy_post_process::PostProcessPlugin

*Struct*

Adds bloom, motion blur, depth of field, and chromatic aberration support.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## Module: auto_exposure



## Module: bloom



## Module: dof

Depth of field, a postprocessing effect that simulates camera focus.

By default, Bevy renders all objects in full focus: regardless of depth, all
objects are rendered perfectly sharp (up to output resolution). Real lenses,
however, can only focus on objects at a specific distance. The distance
between the nearest and furthest objects that are in focus is known as
[depth of field], and this term is used more generally in computer graphics
to refer to the effect that simulates focus of lenses.

Attaching [`DepthOfField`] to a camera causes Bevy to simulate the
focus of a camera lens. Generally, Bevy's implementation of depth of field
is optimized for speed instead of physical accuracy. Nevertheless, the depth
of field effect in Bevy is based on physical parameters.

[Depth of field]: https://en.wikipedia.org/wiki/Depth_of_field



## Module: effect_stack

Miscellaneous built-in postprocessing effects.

Includes:

- Chromatic Aberration
- Lens Distortion
- Vignette



## Module: motion_blur

Per-object, per-pixel motion blur.

Add the [`MotionBlur`] component to a camera to enable motion blur.



## Module: msaa_writeback




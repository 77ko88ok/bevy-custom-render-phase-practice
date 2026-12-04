**bevy_core_pipeline**

# Module: bevy_core_pipeline

## Contents

**Modules**

- [`blit`](#blit)
- [`core_2d`](#core_2d)
- [`core_3d`](#core_3d)
- [`deferred`](#deferred)
- [`fullscreen_material`](#fullscreen_material) - This is mostly a pluginified version of the `custom_post_processing` example
- [`mip_generation`](#mip_generation) - Downsampling of textures to produce mipmap levels.
- [`oit`](#oit) - Order Independent Transparency (OIT) for 3d rendering. See [`OrderIndependentTransparencyPlugin`] for more details.
- [`prepass`](#prepass) - Run a prepass before the main pass to generate depth, normals, and/or motion vectors textures, sometimes called a thin g-buffer.
- [`schedule`](#schedule) - The core rendering pipelines schedules. These schedules define the "default" render graph
- [`skybox`](#skybox)
- [`tonemapping`](#tonemapping)
- [`upscaling`](#upscaling)

**Structs**

- [`CorePipelinePlugin`](#corepipelineplugin)

---

## bevy_core_pipeline::CorePipelinePlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## Module: blit



## Module: core_2d



## Module: core_3d



## Module: deferred



## Module: fullscreen_material

This is mostly a pluginified version of the `custom_post_processing` example

The plugin will create a new system that runs a fullscreen triangle.

Users need to use the [`FullscreenMaterial`] trait to define the parameters like ordering.



## Module: mip_generation

Downsampling of textures to produce mipmap levels.

This module implements variations on the [AMD FidelityFX single-pass
downsampling] shader. It's used for generating mipmaps for textures
([`MipGenerationJobs`]) and for creating hierarchical Z-buffers (the
[`experimental::depth`] module).

See the documentation for [`MipGenerationJobs`] and [`experimental::depth`]
for more information.

[AMD FidelityFX single-pass downsampling]: https://gpuopen.com/fidelityfx-spd/



## Module: oit

Order Independent Transparency (OIT) for 3d rendering. See [`OrderIndependentTransparencyPlugin`] for more details.



## Module: prepass

Run a prepass before the main pass to generate depth, normals, and/or motion vectors textures, sometimes called a thin g-buffer.
These textures are useful for various screen-space effects and reducing overdraw in the main pass.

The prepass only runs for opaque meshes or meshes with an alpha mask. Transparent meshes are ignored.

To enable the prepass, you need to add a prepass component to a [`bevy_camera::Camera3d`].

[`DepthPrepass`]
[`NormalPrepass`]
[`MotionVectorPrepass`]

The textures are automatically added to the default mesh view bindings. You can also get the raw textures
by querying the [`ViewPrepassTextures`] component on any camera with a prepass component.

The depth prepass will always run and generate the depth buffer as a side effect, but it won't copy it
to a separate texture unless the [`DepthPrepass`] is activated. This means that if any prepass component is present
it will always create a depth buffer that will be used by the main pass.

When using the default mesh view bindings you should be able to use `prepass_depth()`,
`prepass_normal()`, and `prepass_motion_vector()` to load the related textures.
These functions are defined in `bevy_pbr::prepass::utils`. See the `shader_prepass` example that shows how to use them.

The prepass runs for each `Material`. You can control if the prepass should run per-material by setting the `prepass_enabled`
flag on the `MaterialPlugin`.

Currently only works for 3D.



## Module: schedule

The core rendering pipelines schedules. These schedules define the "default" render graph
for 2D and 3D rendering in Bevy.

Rendering in Bevy is "camera driven", meaning that for each camera in the world, its
associated rendering schedule is executed. This allows different cameras to have different
rendering pipelines, for example a 3D camera with post-processing effects and a 2D camera
with a simple clear and sprite rendering.

The [`camera_driver`] system is responsible for iterating over all cameras in the world
and executing their associated schedules. In this way, the schedule for each camera is a
sub-schedule or sub-graph of the root render graph schedule.



## Module: skybox



## Module: tonemapping



## Module: upscaling




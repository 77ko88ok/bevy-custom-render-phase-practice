**glam > camera > rh**

# Module: camera::rh

## Contents

**Modules**

- [`proj`](#proj) - Projection matrix constructors.
- [`view`](#view) - View (camera) constructors for right-handed world coordinate systems.

---

## Module: proj

Projection matrix constructors.

Expects right-handed Y-up view space input.

Each sub-module targets a specific graphics API convention:

* [`opengl`] - NDC Z range **[-1, 1]**, Y-up
* [`directx`] - NDC Z range **[0, 1]**, Y-up
* [`vulkan`] - NDC Z range **[0, 1]**, Y-down



## Module: view

View (camera) constructors for right-handed world coordinate systems.

Every function transforms world space points into a right-handed Y-up
view space with X-right and -Z-forward.

* `look_at_*` targets a focal point (`center`)
* `look_to_*` targets a forward direction (`dir`)

Functions returning `Mat4`, `Affine3`, `Affine3A`, or
similar return a full view transform (rotation and translation).
Functions returning `Mat3`, `Mat3A`, or `Quat` return
only the view rotation.




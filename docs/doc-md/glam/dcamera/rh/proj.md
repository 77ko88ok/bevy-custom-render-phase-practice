**glam > dcamera > rh > proj**

# Module: dcamera::rh::proj

## Contents

**Modules**

- [`directx`](#directx) - DirectX and WebGPU NDC convention: Z range **[0, 1]**, Y-up.
- [`opengl`](#opengl) - OpenGL NDC convention: Z range **[-1, 1]**, Y-up.
- [`vulkan`](#vulkan) - Vulkan NDC convention: Z range **[0, 1]**, Y-down.

---

## Module: directx

DirectX and WebGPU NDC convention: Z range **[0, 1]**, Y-up.

Expects a right-handed Y-up view space input.

Includes standard, infinite-far, and reverse-depth variants.



## Module: opengl

OpenGL NDC convention: Z range **[-1, 1]**, Y-up.

Expects a right-handed Y-up view space input.



## Module: vulkan

Vulkan NDC convention: Z range **[0, 1]**, Y-down.

Expects a right-handed Y-up view space input.

Includes standard, infinite-far, and reverse-depth variants.




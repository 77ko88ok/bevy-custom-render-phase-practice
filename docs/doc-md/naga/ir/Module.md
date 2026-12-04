**naga > ir > Module**

# Module: ir::Module

## Contents

**Functions**

- [`generate_external_texture_types`](#generate_external_texture_types) - Generate [`SpecialTypes::external_texture_params`] and
- [`generate_predeclared_type`](#generate_predeclared_type) - Populate this module's [`SpecialTypes::predeclared_types`] type and return the handle.
- [`generate_ray_desc_type`](#generate_ray_desc_type) - Populate this module's [`SpecialTypes::ray_desc`] type.
- [`generate_ray_intersection_type`](#generate_ray_intersection_type) - Populate this module's [`SpecialTypes::ray_intersection`] type.
- [`generate_vertex_return_type`](#generate_vertex_return_type) - Make sure the types for the vertex return are in the module's type

---

## naga::ir::Module::generate_external_texture_types

*Function*

Generate [`SpecialTypes::external_texture_params`] and
[`SpecialTypes::external_texture_transfer_function`].

Other than the WGSL backend, every backend that supports external
textures does so by lowering them to a set of ordinary textures and
some parameters saying how to sample from them. These types are used
for said parameters. Note that they are not used by the IR, but
generated purely as a convenience for the backends.

[`SpecialTypes::external_texture_params`]: crate::ir::SpecialTypes::external_texture_params
[`SpecialTypes::external_texture_transfer_function`]: crate::ir::SpecialTypes::external_texture_transfer_function

```rust
fn generate_external_texture_types(self: & mut Self)
```



## naga::ir::Module::generate_predeclared_type

*Function*

Populate this module's [`SpecialTypes::predeclared_types`] type and return the handle.

[`SpecialTypes::predeclared_types`]: crate::SpecialTypes::predeclared_types

```rust
fn generate_predeclared_type(self: & mut Self, special_type: crate::PredeclaredType) -> Handle<crate::Type>
```



## naga::ir::Module::generate_ray_desc_type

*Function*

Populate this module's [`SpecialTypes::ray_desc`] type.

[`SpecialTypes::ray_desc`] is the type of the [`descriptor`] operand of
an [`Initialize`] [`RayQuery`] statement. In WGSL, it is a struct type
referred to as `RayDesc`.

Backends consume values of this type to drive platform APIs, so if you
change any its fields, you must update the backends to match. Look for
backend code dealing with [`RayQueryFunction::Initialize`].

[`SpecialTypes::ray_desc`]: crate::SpecialTypes::ray_desc
[`descriptor`]: crate::RayQueryFunction::Initialize::descriptor
[`Initialize`]: crate::RayQueryFunction::Initialize
[`RayQuery`]: crate::Statement::RayQuery
[`RayQueryFunction::Initialize`]: crate::RayQueryFunction::Initialize

```rust
fn generate_ray_desc_type(self: & mut Self) -> Handle<crate::Type>
```



## naga::ir::Module::generate_ray_intersection_type

*Function*

Populate this module's [`SpecialTypes::ray_intersection`] type.

[`SpecialTypes::ray_intersection`] is the type of a
`RayQueryGetIntersection` expression. In WGSL, it is a struct type
referred to as `RayIntersection`.

Backends construct values of this type based on platform APIs, so if you
change any its fields, you must update the backends to match. Look for
the backend's handling for [`Expression::RayQueryGetIntersection`].

[`SpecialTypes::ray_intersection`]: crate::SpecialTypes::ray_intersection
[`Expression::RayQueryGetIntersection`]: crate::Expression::RayQueryGetIntersection

```rust
fn generate_ray_intersection_type(self: & mut Self) -> Handle<crate::Type>
```



## naga::ir::Module::generate_vertex_return_type

*Function*

Make sure the types for the vertex return are in the module's type

```rust
fn generate_vertex_return_type(self: & mut Self) -> Handle<crate::Type>
```




**bevy_mesh > mesh > Mesh**

# Module: mesh::Mesh

## Contents

**Functions**

- [`compress_mesh`](#compress_mesh) - Compress the mesh with [`MeshCompressionArgs`] using `Mesh::compress_*` and `Mesh::quantize_*` methods.
- [`compressed_mesh`](#compressed_mesh) - Same as [`Self::compress_mesh`], except this is passed by value instead of by mutable reference.
- [`compute_area_weighted_normals`](#compute_area_weighted_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`compute_custom_smooth_normals`](#compute_custom_smooth_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`compute_flat_normals`](#compute_flat_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
- [`compute_normals`](#compute_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
- [`compute_smooth_normals`](#compute_smooth_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`duplicate_vertices`](#duplicate_vertices) - Duplicates the vertex attributes so that no vertices are shared.
- [`generate_tangents`](#generate_tangents) - Generate tangents for the mesh using the `mikktspace` algorithm.
- [`insert_attribute`](#insert_attribute) - Sets the data for a vertex attribute (position, normal, etc.). The name will
- [`insert_indices`](#insert_indices) - Sets the vertex indices of the mesh. They describe how triangles are constructed out of the
- [`merge`](#merge) - Merges the [`Mesh`] data of `other` with `self`. The attributes and indices of `other` will be appended to `self`.
- [`merge_duplicate_vertices`](#merge_duplicate_vertices) - Remove duplicate vertices and create the index pointing to the unique vertices.
- [`morph_target_names`](#morph_target_names) - Gets a list of all morph target names, if they exist.
- [`quantize_float32_attribute`](#quantize_float32_attribute) - Quantize `Float32`, `Float32x2` or `Float32x4` vertex attribute to the format of `quantization`.
- [`remove_attribute`](#remove_attribute) - Removes the data for a vertex attribute
- [`remove_indices`](#remove_indices) - Removes the vertex `indices` from the mesh and returns them.
- [`set_morph_target_names`](#set_morph_target_names) - Sets the names of each morph target. This should correspond to the order of the morph targets in `set_morph_targets`.
- [`set_morph_targets`](#set_morph_targets) - Set the [morph target] displacements for this mesh.
- [`try_attribute`](#try_attribute) - Retrieves the data currently set to the vertex attribute with the specified [`MeshVertexAttributeId`].
- [`try_attribute_mut`](#try_attribute_mut) - Retrieves the data currently set to the vertex attribute with the specified `name` mutably.
- [`try_attribute_option`](#try_attribute_option) - Retrieves the data currently set to the vertex attribute with the specified [`MeshVertexAttributeId`].
- [`try_attributes`](#try_attributes) - Returns an iterator that yields references to the data of each vertex attribute.
- [`try_attributes_mut`](#try_attributes_mut) - Returns an iterator that yields mutable references to the data of each vertex attribute.
- [`try_compute_area_weighted_normals`](#try_compute_area_weighted_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`try_compute_custom_smooth_normals`](#try_compute_custom_smooth_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`try_compute_flat_normals`](#try_compute_flat_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
- [`try_compute_normals`](#try_compute_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
- [`try_compute_smooth_normals`](#try_compute_smooth_normals) - Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
- [`try_contains_attribute`](#try_contains_attribute) - Returns a bool indicating if the attribute is present in this mesh's vertex data.
- [`try_duplicate_vertices`](#try_duplicate_vertices) - Duplicates the vertex attributes so that no vertices are shared.
- [`try_has_morph_targets`](#try_has_morph_targets) - Whether this mesh has morph targets.
- [`try_indices`](#try_indices) - Retrieves the vertex `indices` of the mesh.
- [`try_insert_attribute`](#try_insert_attribute) - Sets the data for a vertex attribute (position, normal, etc.). The name will
- [`try_insert_indices`](#try_insert_indices) - Sets the vertex indices of the mesh. They describe how triangles are constructed out of the
- [`try_morph_target_names`](#try_morph_target_names) - Gets a list of all morph target names, if they exist.
- [`try_morph_targets`](#try_morph_targets) - Retrieve the morph displacements for this mesh, or None if there are no
- [`try_normalize_joint_weights`](#try_normalize_joint_weights) - Normalize joint weights so they sum to 1.
- [`try_remove_attribute`](#try_remove_attribute) - Removes the data for a vertex attribute
- [`try_remove_indices`](#try_remove_indices) - Removes the vertex `indices` from the mesh and returns them.
- [`try_rotate_by`](#try_rotate_by) - Rotates the vertex positions, normals, and tangents of the mesh in place by the given [`Quat`].
- [`try_rotated_by`](#try_rotated_by) - Rotates the vertex positions, normals, and tangents of the mesh by the given [`Quat`].
- [`try_scale_by`](#try_scale_by) - Scales the vertex positions, normals, and tangents of the mesh in place by the given [`Vec3`].
- [`try_scaled_by`](#try_scaled_by) - Scales the vertex positions, normals, and tangents of the mesh by the given [`Vec3`].
- [`try_set_morph_target_names`](#try_set_morph_target_names) - Sets the names of each morph target. This should correspond to the order of the morph targets in `set_morph_targets`.
- [`try_set_morph_targets`](#try_set_morph_targets) - Set the [morph target] displacements for this mesh.
- [`try_transform_by`](#try_transform_by) - Transforms the vertex positions, normals, and tangents of the mesh in place by the given [`Transform`].
- [`try_transformed_by`](#try_transformed_by) - Transforms the vertex positions, normals, and tangents of the mesh by the given [`Transform`].
- [`try_translate_by`](#try_translate_by) - Translates the vertex positions of the mesh in place by the given [`Vec3`].
- [`try_translated_by`](#try_translated_by) - Translates the vertex positions of the mesh by the given [`Vec3`].
- [`try_with_computed_area_weighted_normals`](#try_with_computed_area_weighted_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`try_with_computed_flat_normals`](#try_with_computed_flat_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`try_with_computed_normals`](#try_with_computed_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`try_with_computed_smooth_normals`](#try_with_computed_smooth_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`try_with_duplicated_vertices`](#try_with_duplicated_vertices) - Consumes the mesh and returns a mesh with no shared vertices.
- [`try_with_inserted_attribute`](#try_with_inserted_attribute) - Consumes the mesh and returns a mesh with data set for a vertex attribute (position, normal, etc.).
- [`try_with_inserted_indices`](#try_with_inserted_indices) - Consumes the mesh and returns a mesh with the given vertex indices. They describe how triangles
- [`try_with_morph_targets`](#try_with_morph_targets) - Consumes the mesh and returns a mesh with the given [morph targets].
- [`try_with_removed_attribute`](#try_with_removed_attribute) - Consumes the mesh and returns a mesh without the data for a vertex attribute
- [`try_with_removed_indices`](#try_with_removed_indices) - Consumes the mesh and returns a mesh without the vertex `indices` of the mesh.
- [`with_computed_area_weighted_normals`](#with_computed_area_weighted_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`with_computed_smooth_normals`](#with_computed_smooth_normals) - Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
- [`with_generated_tangents`](#with_generated_tangents) - Consumes the mesh and returns a mesh with tangents generated using the `mikktspace` algorithm.
- [`with_inserted_attribute`](#with_inserted_attribute) - Consumes the mesh and returns a mesh with data set for a vertex attribute (position, normal, etc.).
- [`write_packed_vertex_buffer_data`](#write_packed_vertex_buffer_data) - Computes and write the vertex data of the mesh into a mutable byte slice.

---

## bevy_mesh::mesh::Mesh::compress_mesh

*Function*

Compress the mesh with [`MeshCompressionArgs`] using `Mesh::compress_*` and `Mesh::quantize_*` methods.

If any compression error except [`MeshAttributeCompressionError::MissingAttribute`] (which is ignored) occurs,
returns a `Vec` of the errors.

This is best-effort: any failed compression won't prevent other compressions.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`.

```rust
fn compress_mesh(self: & mut Self, args: &MeshCompressionArgs) -> Result<(), Vec<MeshAttributeCompressionError>>
```



## bevy_mesh::mesh::Mesh::compressed_mesh

*Function*

Same as [`Self::compress_mesh`], except this is passed by value instead of by mutable reference.

```rust
fn compressed_mesh(self: Self, args: &MeshCompressionArgs) -> Result<Mesh, (Mesh, Vec<MeshAttributeCompressionError>)>
```



## bevy_mesh::mesh::Mesh::compute_area_weighted_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method weights normals by the area of each triangle containing the vertex. Thus,
larger triangles will skew the normals of their vertices towards their own normal more
than smaller triangles will.

This method is actually somewhat faster than [`Mesh::compute_smooth_normals`] because an
intermediate result of triangle normal calculation is already scaled by the triangle's area.

If you would rather have the computed normals be influenced only by the angles of connected
edges, see [`Mesh::compute_smooth_normals`] instead. If you need to weight them in some
other way, see [`Mesh::compute_custom_smooth_normals`].

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_compute_area_weighted_normals`]

```rust
fn compute_area_weighted_normals(self: & mut Self)
```



## bevy_mesh::mesh::Mesh::compute_custom_smooth_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method allows you to customize how normals are weighted via the `per_triangle` parameter,
which must be a function or closure that accepts 3 parameters:
- The indices of the three vertices of the triangle as a `[usize; 3]`.
- A reference to the values of the [`Mesh::ATTRIBUTE_POSITION`] of the mesh (`&[[f32; 3]]`).
- A mutable reference to the sums of all normals so far.

See also the standard methods included in Bevy for calculating smooth normals:
- [`Mesh::compute_smooth_normals`]
- [`Mesh::compute_area_weighted_normals`]

An example that would weight each connected triangle's normal equally, thus skewing normals
towards the planes divided into the most triangles:
```
# use bevy_asset::RenderAssetUsages;
# use bevy_mesh::{Mesh, PrimitiveTopology, Meshable, MeshBuilder};
# use bevy_math::Vec3;
# use bevy_shape::Cuboid;
# let mut mesh = Cuboid::default().mesh().build();
mesh.compute_custom_smooth_normals(|[a, b, c], positions, normals| {
    let normal = Vec3::from(bevy_mesh::triangle_normal(positions[a], positions[b], positions[c]));
    for idx in [a, b, c] {
        normals[idx] += normal;
    }
});
```

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_compute_custom_smooth_normals`]

```rust
fn compute_custom_smooth_normals<impl FnMut([usize; 3], &[[f32; 3]], &mut [Vec3])>(self: & mut Self, per_triangle: impl Trait)
```



## bevy_mesh::mesh::Mesh::compute_flat_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.

# Panics
Panics if [`Indices`] are set or [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Consider calling [`Mesh::duplicate_vertices`] or exporting your mesh with normal
attributes.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_compute_flat_normals`]

FIXME: This should handle more cases since this is called as a part of gltf
mesh loading where we can't really blame users for loading meshes that might
not conform to the limitations here!

```rust
fn compute_flat_normals(self: & mut Self)
```



## bevy_mesh::mesh::Mesh::compute_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
If the mesh is indexed, this defaults to smooth normals. Otherwise, it defaults to flat
normals.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].=
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_compute_normals`]

```rust
fn compute_normals(self: & mut Self)
```



## bevy_mesh::mesh::Mesh::compute_smooth_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method weights normals by the angles of the corners of connected triangles, thus
eliminating triangle area and count as factors in the final normal. This does make it
somewhat slower than [`Mesh::compute_area_weighted_normals`] which does not need to
greedily normalize each triangle's normal or calculate corner angles.

If you would rather have the computed normals be weighted by triangle area, see
[`Mesh::compute_area_weighted_normals`] instead. If you need to weight them in some other
way, see [`Mesh::compute_custom_smooth_normals`].

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_compute_smooth_normals`]

```rust
fn compute_smooth_normals(self: & mut Self)
```



## bevy_mesh::mesh::Mesh::duplicate_vertices

*Function*

Duplicates the vertex attributes so that no vertices are shared.

This can dramatically increase the vertex count, so make sure this is what you want.
Does nothing if no [Indices] are set.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_duplicate_vertices`]

```rust
fn duplicate_vertices(self: & mut Self)
```



## bevy_mesh::mesh::Mesh::generate_tangents

*Function*

Generate tangents for the mesh using the `mikktspace` algorithm.

Sets the [`Mesh::ATTRIBUTE_TANGENT`] attribute if successful.
Requires a [`PrimitiveTopology::TriangleList`] topology and the [`Mesh::ATTRIBUTE_POSITION`], [`Mesh::ATTRIBUTE_NORMAL`] and [`Mesh::ATTRIBUTE_UV_0`] attributes set.

```rust
fn generate_tangents(self: & mut Self) -> Result<(), super::GenerateTangentsError>
```



## bevy_mesh::mesh::Mesh::insert_attribute

*Function*

Sets the data for a vertex attribute (position, normal, etc.). The name will
often be one of the associated constants such as [`Mesh::ATTRIBUTE_POSITION`].

`Aabb` of entities with modified mesh are not updated automatically.

# Panics
Panics when the format of the values does not match the attribute's format.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_insert_attribute`]

```rust
fn insert_attribute<impl Into<VertexAttributeValues>>(self: & mut Self, attribute: MeshVertexAttribute, values: impl Trait)
```



## bevy_mesh::mesh::Mesh::insert_indices

*Function*

Sets the vertex indices of the mesh. They describe how triangles are constructed out of the
vertex attributes and are therefore only useful for the [`PrimitiveTopology`] variants
that use triangles.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_insert_indices`]

```rust
fn insert_indices(self: & mut Self, indices: Indices)
```



## bevy_mesh::mesh::Mesh::merge

*Function*

Merges the [`Mesh`] data of `other` with `self`. The attributes and indices of `other` will be appended to `self`.

Note that attributes of `other` that don't exist on `self` will be ignored.

`Aabb` of entities with modified mesh are not updated automatically.

# Errors

If any of the following conditions are not met, this function errors:
* All of the vertex attributes that have the same attribute id, must also
  have the same attribute type.
  For example two attributes with the same id, but where one is a
  [`VertexAttributeValues::Float32`] and the other is a
  [`VertexAttributeValues::Float32x3`], would be invalid.
* Both meshes must have the same primitive topology.

```rust
fn merge(self: & mut Self, other: &Mesh) -> Result<(), MeshMergeError>
```



## bevy_mesh::mesh::Mesh::merge_duplicate_vertices

*Function*

Remove duplicate vertices and create the index pointing to the unique vertices.

Returns an error if the mesh data has been extracted to `RenderWorld`.
Returns an error if the mesh already has [`Indices`] set, even if there
are duplicate vertices. If deduplication is needed with indices already set,
consider calling [`Mesh::duplicate_vertices`] and then this function.

```rust
fn merge_duplicate_vertices(self: & mut Self) -> Result<(), MeshMergeDuplicateVerticesError>
```



## bevy_mesh::mesh::Mesh::morph_target_names

*Function*

Gets a list of all morph target names, if they exist.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_morph_target_names`]

```rust
fn morph_target_names(self: &Self) -> Option<&[String]>
```



## bevy_mesh::mesh::Mesh::quantize_float32_attribute

*Function*

Quantize `Float32`, `Float32x2` or `Float32x4` vertex attribute to the format of `quantization`.

Return an error if `attr_id` is missing or is not `Float32`, `Float32x2` or `Float32x4`.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`.

```rust
fn quantize_float32_attribute<impl Into<MeshVertexAttributeId>>(self: & mut Self, attr_id: impl Trait, quantization: AttributeQuantization) -> Result<& mut Mesh, MeshAttributeCompressionError>
```



## bevy_mesh::mesh::Mesh::remove_attribute

*Function*

Removes the data for a vertex attribute

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_remove_attribute`]

```rust
fn remove_attribute<impl Into<MeshVertexAttributeId>>(self: & mut Self, attribute: impl Trait) -> Option<VertexAttributeValues>
```



## bevy_mesh::mesh::Mesh::remove_indices

*Function*

Removes the vertex `indices` from the mesh and returns them.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_remove_indices`]

```rust
fn remove_indices(self: & mut Self) -> Option<Indices>
```



## bevy_mesh::mesh::Mesh::set_morph_target_names

*Function*

Sets the names of each morph target. This should correspond to the order of the morph targets in `set_morph_targets`.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_set_morph_target_names`]

```rust
fn set_morph_target_names(self: & mut Self, names: Vec<String>)
```



## bevy_mesh::mesh::Mesh::set_morph_targets

*Function*

Set the [morph target] displacements for this mesh.

[morph target]: https://en.wikipedia.org/wiki/Morph_target_animation

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_set_morph_targets`]

```rust
fn set_morph_targets(self: & mut Self, morph_targets: Vec<MorphAttributes>)
```



## bevy_mesh::mesh::Mesh::try_attribute

*Function*

Retrieves the data currently set to the vertex attribute with the specified [`MeshVertexAttributeId`].

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the attribute does not exist.

```rust
fn try_attribute<impl Into<MeshVertexAttributeId>>(self: &Self, id: impl Trait) -> Result<&VertexAttributeValues, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_attribute_mut

*Function*

Retrieves the data currently set to the vertex attribute with the specified `name` mutably.

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the attribute does not exist.

```rust
fn try_attribute_mut<impl Into<MeshVertexAttributeId>>(self: & mut Self, id: impl Trait) -> Result<& mut VertexAttributeValues, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_attribute_option

*Function*

Retrieves the data currently set to the vertex attribute with the specified [`MeshVertexAttributeId`].

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_attribute_option<impl Into<MeshVertexAttributeId>>(self: &Self, id: impl Trait) -> Result<Option<&VertexAttributeValues>, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_attributes

*Function*

Returns an iterator that yields references to the data of each vertex attribute.
Returns an error if data has been extracted to `RenderWorld`

```rust
fn try_attributes(self: &Self) -> Result<impl Trait, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_attributes_mut

*Function*

Returns an iterator that yields mutable references to the data of each vertex attribute.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_attributes_mut(self: & mut Self) -> Result<impl Trait, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_compute_area_weighted_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method weights normals by the area of each triangle containing the vertex. Thus,
larger triangles will skew the normals of their vertices towards their own normal more
than smaller triangles will.

This method is actually somewhat faster than [`Mesh::compute_smooth_normals`] because an
intermediate result of triangle normal calculation is already scaled by the triangle's area.

If you would rather have the computed normals be influenced only by the angles of connected
edges, see [`Mesh::compute_smooth_normals`] instead. If you need to weight them in some
other way, see [`Mesh::compute_custom_smooth_normals`].

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.

```rust
fn try_compute_area_weighted_normals(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_compute_custom_smooth_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method allows you to customize how normals are weighted via the `per_triangle` parameter,
which must be a function or closure that accepts 3 parameters:
- The indices of the three vertices of the triangle as a `[usize; 3]`.
- A reference to the values of the [`Mesh::ATTRIBUTE_POSITION`] of the mesh (`&[[f32; 3]]`).
- A mutable reference to the sums of all normals so far.

See also the standard methods included in Bevy for calculating smooth normals:
- [`Mesh::compute_smooth_normals`]
- [`Mesh::compute_area_weighted_normals`]

An example that would weight each connected triangle's normal equally, thus skewing normals
towards the planes divided into the most triangles:
```
# use bevy_asset::RenderAssetUsages;
# use bevy_mesh::{Mesh, PrimitiveTopology, Meshable, MeshBuilder};
# use bevy_math::Vec3;
# use bevy_shape::Cuboid;
# let mut mesh = Cuboid::default().mesh().build();
mesh.compute_custom_smooth_normals(|[a, b, c], positions, normals| {
    let normal = Vec3::from(bevy_mesh::triangle_normal(positions[a], positions[b], positions[c]));
    for idx in [a, b, c] {
        normals[idx] += normal;
    }
});
```

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.

```rust
fn try_compute_custom_smooth_normals<impl FnMut([usize; 3], &[[f32; 3]], &mut [Vec3])>(self: & mut Self, per_triangle: impl Trait) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_compute_flat_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.

# Panics
Panics if [`Indices`] are set or [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Consider calling [`Mesh::duplicate_vertices`] or exporting your mesh with normal
attributes.

FIXME: This should handle more cases since this is called as a part of gltf
mesh loading where we can't really blame users for loading meshes that might
not conform to the limitations here!

```rust
fn try_compute_flat_normals(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_compute_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of a mesh.
If the mesh is indexed, this defaults to smooth normals. Otherwise, it defaults to flat
normals.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].=

```rust
fn try_compute_normals(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_compute_smooth_normals

*Function*

Calculates the [`Mesh::ATTRIBUTE_NORMAL`] of an indexed mesh, smoothing normals for shared
vertices.

This method weights normals by the angles of the corners of connected triangles, thus
eliminating triangle area and count as factors in the final normal. This does make it
somewhat slower than [`Mesh::compute_area_weighted_normals`] which does not need to
greedily normalize each triangle's normal or calculate corner angles.

If you would rather have the computed normals be weighted by triangle area, see
[`Mesh::compute_area_weighted_normals`] instead. If you need to weight them in some other
way, see [`Mesh::compute_custom_smooth_normals`].

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.

```rust
fn try_compute_smooth_normals(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_contains_attribute

*Function*

Returns a bool indicating if the attribute is present in this mesh's vertex data.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_contains_attribute<impl Into<MeshVertexAttributeId>>(self: &Self, id: impl Trait) -> Result<bool, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_duplicate_vertices

*Function*

Duplicates the vertex attributes so that no vertices are shared.

This can dramatically increase the vertex count, so make sure this is what you want.
Does nothing if no [Indices] are set.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_duplicate_vertices(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_has_morph_targets

*Function*

Whether this mesh has morph targets.

```rust
fn try_has_morph_targets(self: &Self) -> Result<bool, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_indices

*Function*

Retrieves the vertex `indices` of the mesh.

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the attribute does not exist.

```rust
fn try_indices(self: &Self) -> Result<&Indices, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_insert_attribute

*Function*

Sets the data for a vertex attribute (position, normal, etc.). The name will
often be one of the associated constants such as [`Mesh::ATTRIBUTE_POSITION`].

`Aabb` of entities with modified mesh are not updated automatically.

Returns an error if the mesh data has been extracted to `RenderWorld`.

# Panics
Panics when the format of the values does not match the attribute's format.

```rust
fn try_insert_attribute<impl Into<VertexAttributeValues>>(self: & mut Self, attribute: MeshVertexAttribute, values: impl Trait) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_insert_indices

*Function*

Sets the vertex indices of the mesh. They describe how triangles are constructed out of the
vertex attributes and are therefore only useful for the [`PrimitiveTopology`] variants
that use triangles.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_insert_indices(self: & mut Self, indices: Indices) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_morph_target_names

*Function*

Gets a list of all morph target names, if they exist.

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the morph targets do not exist.

```rust
fn try_morph_target_names(self: &Self) -> Result<Option<&[String]>, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_morph_targets

*Function*

Retrieve the morph displacements for this mesh, or None if there are no
morph targets.

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the morph targets do not exist.

```rust
fn try_morph_targets(self: &Self) -> Result<&Vec<MorphAttributes>, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_normalize_joint_weights

*Function*

Normalize joint weights so they sum to 1.

```rust
fn try_normalize_joint_weights(self: & mut Self) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_remove_attribute

*Function*

Removes the data for a vertex attribute
Returns an error if the mesh data has been extracted to `RenderWorld`or
if the attribute does not exist.

```rust
fn try_remove_attribute<impl Into<MeshVertexAttributeId>>(self: & mut Self, attribute: impl Trait) -> Result<VertexAttributeValues, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_remove_indices

*Function*

Removes the vertex `indices` from the mesh and returns them.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_remove_indices(self: & mut Self) -> Result<Option<Indices>, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_rotate_by

*Function*

Rotates the vertex positions, normals, and tangents of the mesh in place by the given [`Quat`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_rotate_by(self: & mut Self, rotation: Quat) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_rotated_by

*Function*

Rotates the vertex positions, normals, and tangents of the mesh by the given [`Quat`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_rotated_by(self: Self, rotation: Quat) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_scale_by

*Function*

Scales the vertex positions, normals, and tangents of the mesh in place by the given [`Vec3`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_scale_by(self: & mut Self, scale: Vec3) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_scaled_by

*Function*

Scales the vertex positions, normals, and tangents of the mesh by the given [`Vec3`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_scaled_by(self: Self, scale: Vec3) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_set_morph_target_names

*Function*

Sets the names of each morph target. This should correspond to the order of the morph targets in `set_morph_targets`.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_set_morph_target_names(self: & mut Self, names: Vec<String>) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_set_morph_targets

*Function*

Set the [morph target] displacements for this mesh.

[morph targets]: https://en.wikipedia.org/wiki/Morph_target_animation

```rust
fn try_set_morph_targets(self: & mut Self, morph_targets: Vec<MorphAttributes>) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_transform_by

*Function*

Transforms the vertex positions, normals, and tangents of the mesh in place by the given [`Transform`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_transform_by(self: & mut Self, transform: Transform) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_transformed_by

*Function*

Transforms the vertex positions, normals, and tangents of the mesh by the given [`Transform`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_transformed_by(self: Self, transform: Transform) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_translate_by

*Function*

Translates the vertex positions of the mesh in place by the given [`Vec3`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_translate_by(self: & mut Self, translation: Vec3) -> Result<(), MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_translated_by

*Function*

Translates the vertex positions of the mesh by the given [`Vec3`].

`Aabb` of entities with modified mesh are not updated automatically.

```rust
fn try_translated_by(self: Self, translation: Vec3) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_computed_area_weighted_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].

(Alternatively, you can use [`Mesh::compute_area_weighted_normals`] to mutate an existing mesh in-place)

This method weights normals by the area of each triangle containing the vertex. Thus,
larger triangles will skew the normals of their vertices towards their own normal more
than smaller triangles will. If you would rather have the computed normals be influenced
only by the angles of connected edges, see [`Mesh::with_computed_smooth_normals`] instead.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.

```rust
fn try_with_computed_area_weighted_normals(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_computed_flat_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].

(Alternatively, you can use [`Mesh::compute_flat_normals`] to mutate an existing mesh in-place)

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh has indices defined

```rust
fn try_with_computed_flat_normals(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_computed_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].
If the mesh is indexed, this defaults to smooth normals. Otherwise, it defaults to flat
normals.

(Alternatively, you can use [`Mesh::compute_normals`] to mutate an existing mesh in-place)

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].

```rust
fn try_with_computed_normals(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_computed_smooth_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].

(Alternatively, you can use [`Mesh::compute_smooth_normals`] to mutate an existing mesh in-place)

This method weights normals by the angles of triangle corners connected to each vertex. If
you would rather have the computed normals be weighted by triangle area, see
[`Mesh::with_computed_area_weighted_normals`] instead.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.

```rust
fn try_with_computed_smooth_normals(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_duplicated_vertices

*Function*

Consumes the mesh and returns a mesh with no shared vertices.

This can dramatically increase the vertex count, so make sure this is what you want.
Does nothing if no [`Indices`] are set.

(Alternatively, you can use [`Mesh::try_duplicate_vertices`] to mutate an existing mesh in-place)

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_with_duplicated_vertices(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_inserted_attribute

*Function*

Consumes the mesh and returns a mesh with data set for a vertex attribute (position, normal, etc.).
The name will often be one of the associated constants such as [`Mesh::ATTRIBUTE_POSITION`].

(Alternatively, you can use [`Mesh::insert_attribute`] to mutate an existing mesh in-place)

`Aabb` of entities with modified mesh are not updated automatically.

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_with_inserted_attribute<impl Into<VertexAttributeValues>>(self: Self, attribute: MeshVertexAttribute, values: impl Trait) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_inserted_indices

*Function*

Consumes the mesh and returns a mesh with the given vertex indices. They describe how triangles
are constructed out of the vertex attributes and are therefore only useful for the
[`PrimitiveTopology`] variants that use triangles.

(Alternatively, you can use [`Mesh::try_insert_indices`] to mutate an existing mesh in-place)

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_with_inserted_indices(self: Self, indices: Indices) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_morph_targets

*Function*

Consumes the mesh and returns a mesh with the given [morph targets].

(Alternatively, you can use [`Mesh::set_morph_targets`] to mutate an existing mesh in-place)

[morph targets]: https://en.wikipedia.org/wiki/Morph_target_animation

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_with_morph_targets(self: Self, morph_targets: Vec<MorphAttributes>) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_removed_attribute

*Function*

Consumes the mesh and returns a mesh without the data for a vertex attribute

(Alternatively, you can use [`Mesh::remove_attribute`] to mutate an existing mesh in-place)

Returns an error if the mesh data has been extracted to `RenderWorld`or
if the attribute does not exist.

```rust
fn try_with_removed_attribute<impl Into<MeshVertexAttributeId>>(self: Self, attribute: impl Trait) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::try_with_removed_indices

*Function*

Consumes the mesh and returns a mesh without the vertex `indices` of the mesh.

(Alternatively, you can use [`Mesh::try_remove_indices`] to mutate an existing mesh in-place)

Returns an error if the mesh data has been extracted to `RenderWorld`.

```rust
fn try_with_removed_indices(self: Self) -> Result<Self, MeshAccessError>
```



## bevy_mesh::mesh::Mesh::with_computed_area_weighted_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].

(Alternatively, you can use [`Mesh::compute_area_weighted_normals`] to mutate an existing mesh in-place)

This method weights normals by the area of each triangle containing the vertex. Thus,
larger triangles will skew the normals of their vertices towards their own normal more
than smaller triangles will. If you would rather have the computed normals be influenced
only by the angles of connected edges, see [`Mesh::with_computed_smooth_normals`] instead.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_with_computed_area_weighted_normals`]

```rust
fn with_computed_area_weighted_normals(self: Self) -> Self
```



## bevy_mesh::mesh::Mesh::with_computed_smooth_normals

*Function*

Consumes the mesh and returns a mesh with calculated [`Mesh::ATTRIBUTE_NORMAL`].

(Alternatively, you can use [`Mesh::compute_smooth_normals`] to mutate an existing mesh in-place)

This method weights normals by the angles of triangle corners connected to each vertex. If
you would rather have the computed normals be weighted by triangle area, see
[`Mesh::with_computed_area_weighted_normals`] instead.

# Panics
Panics if [`Mesh::ATTRIBUTE_POSITION`] is not of type `float3`.
Panics if the mesh has any other topology than [`PrimitiveTopology::TriangleList`].
Panics if the mesh does not have indices defined.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_with_computed_smooth_normals`]

```rust
fn with_computed_smooth_normals(self: Self) -> Self
```



## bevy_mesh::mesh::Mesh::with_generated_tangents

*Function*

Consumes the mesh and returns a mesh with tangents generated using the `mikktspace` algorithm.

The resulting mesh will have the [`Mesh::ATTRIBUTE_TANGENT`] attribute if successful.

(Alternatively, you can use [`Mesh::generate_tangents`] to mutate an existing mesh in-place)

Requires a [`PrimitiveTopology::TriangleList`] topology and the [`Mesh::ATTRIBUTE_POSITION`], [`Mesh::ATTRIBUTE_NORMAL`] and [`Mesh::ATTRIBUTE_UV_0`] attributes set.

```rust
fn with_generated_tangents(self: Self) -> Result<Mesh, super::GenerateTangentsError>
```



## bevy_mesh::mesh::Mesh::with_inserted_attribute

*Function*

Consumes the mesh and returns a mesh with data set for a vertex attribute (position, normal, etc.).
The name will often be one of the associated constants such as [`Mesh::ATTRIBUTE_POSITION`].

(Alternatively, you can use [`Mesh::insert_attribute`] to mutate an existing mesh in-place)

`Aabb` of entities with modified mesh are not updated automatically.

# Panics
Panics when the format of the values does not match the attribute's format.
Panics when the mesh data has already been extracted to `RenderWorld`. To handle
this as an error use [`Mesh::try_with_inserted_attribute`]

```rust
fn with_inserted_attribute<impl Into<VertexAttributeValues>>(self: Self, attribute: MeshVertexAttribute, values: impl Trait) -> Self
```



## bevy_mesh::mesh::Mesh::write_packed_vertex_buffer_data

*Function*

Computes and write the vertex data of the mesh into a mutable byte slice.
The attributes are located in the order of their [`MeshVertexAttribute::id`].
This is used to transform the vertex data into a GPU friendly format.

If the vertex attributes have different lengths, they are all truncated to
the length of the smallest.

# Panics
Panics when the mesh data has already been extracted to `RenderWorld`.

```rust
fn write_packed_vertex_buffer_data(self: &Self, slice: WriteOnly<[u8]>)
```




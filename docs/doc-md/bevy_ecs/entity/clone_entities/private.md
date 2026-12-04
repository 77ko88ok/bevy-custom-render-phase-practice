**bevy_ecs > entity > clone_entities > private**

# Module: entity::clone_entities::private

## Contents

**Structs**

- [`ScalarType`](#scalartype) - Marker struct for [`FilterableIds`] implementation for single-value types.
- [`VectorType`](#vectortype) - Marker struct for [`FilterableIds`] implementation for [`IntoIterator`] types.

**Enums**

- [`FilterableId`](#filterableid) - Defines types of ids that [`EntityClonerBuilder`](`super::EntityClonerBuilder`) can filter components by.

**Traits**

- [`FilterableIds`](#filterableids) - A trait to allow [`EntityClonerBuilder`](`super::EntityClonerBuilder`) filter by any supported id type and their iterators,
- [`Marker`](#marker) - Marker trait to allow multiple blanket implementations for [`FilterableIds`].

---

## bevy_ecs::entity::clone_entities::private::FilterableId

*Enum*

Defines types of ids that [`EntityClonerBuilder`](`super::EntityClonerBuilder`) can filter components by.

**Variants:**
- `Type(core::any::TypeId)`
- `Component(crate::component::ComponentId)`
- `Bundle(crate::bundle::BundleId)`



## bevy_ecs::entity::clone_entities::private::FilterableIds

*Trait*

A trait to allow [`EntityClonerBuilder`](`super::EntityClonerBuilder`) filter by any supported id type and their iterators,
reducing the number of method permutations required for all id types.

The supported id types that can be used to filter components are defined by [`FilterableId`], which allows following types: [`TypeId`], [`ComponentId`] and [`BundleId`].

`M` is a generic marker to allow multiple blanket implementations of this trait.
This works because `FilterableId<M1>` is a different trait from `FilterableId<M2>`, so multiple blanket implementations for different `M` are allowed.
The reason this is required is because supporting `IntoIterator` requires blanket implementation, but that will conflict with implementation for `TypeId`
since `IntoIterator` can technically be implemented for `TypeId` in the future.
Functions like `allow_by_ids` rely on type inference to automatically select proper type for `M` at call site.

**Methods:**

- `filter_ids`: Takes in a function that processes all types of [`FilterableId`] one-by-one.



## bevy_ecs::entity::clone_entities::private::Marker

*Trait*

Marker trait to allow multiple blanket implementations for [`FilterableIds`].



## bevy_ecs::entity::clone_entities::private::ScalarType

*Struct*

Marker struct for [`FilterableIds`] implementation for single-value types.



## bevy_ecs::entity::clone_entities::private::VectorType

*Struct*

Marker struct for [`FilterableIds`] implementation for [`IntoIterator`] types.




**bevy_ecs > relationship > relationship_query**

# Module: relationship::relationship_query

## Contents

**Structs**

- [`AncestorIter`](#ancestoriter) - An [`Iterator`] of [`Entity`]s over the ancestors of an [`Entity`].
- [`DescendantDepthFirstIter`](#descendantdepthfirstiter) - An [`Iterator`] of [`Entity`]s over the descendants of an [`Entity`].
- [`DescendantIter`](#descendantiter) - An [`Iterator`] of [`Entity`]s over the descendants of an [`Entity`].

---

## bevy_ecs::relationship::relationship_query::AncestorIter

*Struct*

An [`Iterator`] of [`Entity`]s over the ancestors of an [`Entity`].

**Generic Parameters:**
- 'w
- 's
- D
- F
- R

**Methods:**

- `fn new(parent_query: &'w Query<'w, 's, D, F>, entity: Entity) -> Self` - Returns a new [`AncestorIter`].

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bevy_ecs::relationship::relationship_query::DescendantDepthFirstIter

*Struct*

An [`Iterator`] of [`Entity`]s over the descendants of an [`Entity`].

Traverses the hierarchy depth-first.

**Generic Parameters:**
- 'w
- 's
- D
- F
- S

**Methods:**

- `fn new(children_query: &'w Query<'w, 's, D, F>, entity: Entity) -> Self` - Returns a new [`DescendantDepthFirstIter`].

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bevy_ecs::relationship::relationship_query::DescendantIter

*Struct*

An [`Iterator`] of [`Entity`]s over the descendants of an [`Entity`].

Traverses the hierarchy breadth-first.

**Generic Parameters:**
- 'w
- 's
- D
- F
- S

**Methods:**

- `fn new(children_query: &'w Query<'w, 's, D, F>, entity: Entity) -> Self` - Returns a new [`DescendantIter`].

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`




**bevy_ecs > relationship > relationship_source_collection**

# Module: relationship::relationship_source_collection

## Contents

**Traits**

- [`OrderedRelationshipSourceCollection`](#orderedrelationshipsourcecollection) - This trait signals that a [`RelationshipSourceCollection`] is ordered.
- [`RelationshipSourceCollection`](#relationshipsourcecollection) - The internal [`Entity`] collection used by a [`RelationshipTarget`](crate::relationship::RelationshipTarget) component.

---

## bevy_ecs::relationship::relationship_source_collection::OrderedRelationshipSourceCollection

*Trait*

This trait signals that a [`RelationshipSourceCollection`] is ordered.

**Methods:**

- `insert`: Inserts the entity at a specific index.
- `remove_at`: Removes the entity at the specified index if it exists.
- `insert_stable`: Inserts the entity at a specific index.
- `remove_at_stable`: Removes the entity at the specified index if it exists.
- `sort`: Sorts the source collection.
- `insert_sorted`: Inserts the entity at the proper place to maintain sorting.
- `place_most_recent`: This places the most recently added entity at the particular index.
- `place`: This places the given entity at the particular index.
- `push_front`: Adds the entity at index 0.
- `push_back`: Adds the entity to the back of the collection.
- `pop_front`: Removes the first entity.
- `pop_back`: Removes the last entity.



## bevy_ecs::relationship::relationship_source_collection::RelationshipSourceCollection

*Trait*

The internal [`Entity`] collection used by a [`RelationshipTarget`](crate::relationship::RelationshipTarget) component.
This is not intended to be modified directly by users, as it could invalidate the correctness of relationships.

**Methods:**

- `SourceIter`: The type of iterator returned by the `iter` method.
- `new`: Creates a new empty instance.
- `with_capacity`: Returns an instance with the given pre-allocated entity `capacity`.
- `reserve`: Reserves capacity for at least `additional` more entities to be inserted.
- `add`: Adds the given `entity` to the collection.
- `remove`: Removes the given `entity` from the collection.
- `iter`: Iterates all entities in the collection.
- `len`: Returns the current length of the collection.
- `clear`: Clears the collection.
- `shrink_to_fit`: Attempts to save memory by shrinking the capacity to fit the current length.
- `is_empty`: Returns true if the collection contains no entities.
- `source_to_remove_before_add`: For one-to-one relationships, returns the entity that should be removed before adding a new one.
- `extend_from_iter`: Add multiple entities to collection at once.




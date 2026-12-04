**bevy_mesh > primitives**

# Module: primitives

## Contents

**Traits**

- [`MeshBuilder`](#meshbuilder) - A trait used to build [`Mesh`]es from a configuration
- [`Meshable`](#meshable) - A trait for shapes that can be turned into a [`Mesh`].

---

## bevy_mesh::primitives::MeshBuilder

*Trait*

A trait used to build [`Mesh`]es from a configuration

**Methods:**

- `build`: Builds a [`Mesh`] based on the configuration in `self`.



## bevy_mesh::primitives::Meshable

*Trait*

A trait for shapes that can be turned into a [`Mesh`].

**Methods:**

- `Output`: The output of [`Self::mesh`]. This will be a [`MeshBuilder`] used for creating a [`Mesh`].
- `mesh`: Creates a [`Mesh`] for a shape.




**bevy_render > render_resource > specializer**

# Module: render_resource::specializer

## Contents

**Structs**

- [`Variants`](#variants) - A cache for variants of a resource type created by a specializer.

**Traits**

- [`Specializable`](#specializable) - Defines a type that is able to be "specialized" and cached by creating and transforming
- [`Specializer`](#specializer) - Defines a type capable of "specializing" values of a type T.
- [`SpecializerKey`](#specializerkey) - Defines a type that is able to be used as a key for [`Specializer`]s

**Type Aliases**

- [`Canonical`](#canonical)

---

## bevy_render::render_resource::specializer::Canonical

*Type Alias*: `<T as SpecializerKey>::Canonical`



## bevy_render::render_resource::specializer::Specializable

*Trait*

Defines a type that is able to be "specialized" and cached by creating and transforming
its descriptor type. This is implemented for [`RenderPipeline`] and [`ComputePipeline`], and
likely will not have much utility for other types.

See docs on [`Specializer`] for more info.

**Methods:**

- `Descriptor`
- `CachedId`
- `queue`
- `get_descriptor`



## bevy_render::render_resource::specializer::Specializer

*Trait*

Defines a type capable of "specializing" values of a type T.

Specialization is the process of generating variants of a type T
from small hashable keys, and specializers themselves can be
thought of as [pure functions] from the key type to `T`, that
[memoize] their results based on the key.

<div class="warning">
Because specialization is designed for use with render and compute
pipelines, specializers act on <i>descriptors</i> of <code>T</code> rather
than produce <code>T</code> itself, but the above comparison is still valid.
</div>

Since compiling render and compute pipelines can be so slow,
specialization allows a Bevy app to detect when it would compile
a duplicate pipeline and reuse what's already in the cache. While
pipelines could all be memoized hashing each whole descriptor, this
would be much slower and could still create duplicates. In contrast,
memoizing groups of *related* pipelines based on a small hashable
key is much faster. See the docs on [`SpecializerKey`] for more info.

## Composing Specializers

This trait can be derived with `#[derive(Specializer)]` for structs whose
fields all implement [`Specializer`]. This allows for composing multiple
specializers together, and makes encapsulation and separating concerns
between specializers much nicer. One could make individual specializers
for common operations and place them in entirely separate modules, then
compose them together with a single `#[derive]`

```rust
# use bevy_ecs::error::BevyError;
# use bevy_render::render_resource::Specializer;
# use bevy_render::render_resource::SpecializerKey;
# use bevy_render::render_resource::RenderPipeline;
# use bevy_render::render_resource::RenderPipelineDescriptor;
struct A;
struct B;
#[derive(Copy, Clone, PartialEq, Eq, Hash, SpecializerKey)]
struct BKey { contrived_number: u32 };

impl Specializer<RenderPipeline> for A {
    type Key = ();

    fn specialize(
        &self,
        key: (),
        descriptor: &mut RenderPipelineDescriptor
    ) -> Result<(), BevyError>  {
#       let _ = descriptor;
        // mutate the descriptor here
        Ok(key)
    }
}

impl Specializer<RenderPipeline> for B {
    type Key = BKey;

    fn specialize(
        &self,
        key: BKey,
        descriptor: &mut RenderPipelineDescriptor
    ) -> Result<BKey, BevyError> {
#       let _ = descriptor;
        // mutate the descriptor here
        Ok(key)
    }
}

#[derive(Specializer)]
#[specialize(RenderPipeline)]
struct C {
    #[key(default)]
    a: A,
    b: B,
}

/*
The generated implementation:
impl Specializer<RenderPipeline> for C {
    type Key = BKey;
    fn specialize(
        &self,
        key: Self::Key,
        descriptor: &mut RenderPipelineDescriptor
    ) -> Result<Canonical<Self::Key>, BevyError> {
        let _ = self.a.specialize((), descriptor);
        let key = self.b.specialize(key, descriptor);
        Ok(key)
    }
}
*/
```

The key type for a composed specializer will be a tuple of the keys
of each field, and their specialization logic will be applied in field
order. Since derive macros can't have generic parameters, the derive macro
requires an additional `#[specialize(..targets)]` attribute to specify a
list of types to target for the implementation. `#[specialize(all)]` is
also allowed, and will generate a fully generic implementation at the cost
of slightly worse error messages.

Additionally, each field can optionally take a `#[key]` attribute to
specify a "key override". This will hide that field's key from being
exposed by the wrapper, and always use the value given by the attribute.
Values for this attribute may either be `default` which will use the key's
[`Default`] implementation, or a valid rust expression of the key type.

[pure functions]: https://en.wikipedia.org/wiki/Pure_function
[memoize]: https://en.wikipedia.org/wiki/Memoization

**Methods:**

- `Key`
- `specialize`



## bevy_render::render_resource::specializer::SpecializerKey

*Trait*

Defines a type that is able to be used as a key for [`Specializer`]s

<div class = "warning">
<strong>Most types should implement this trait with the included derive macro.</strong> <br/>
This generates a "canonical" key type, with <code>IS_CANONICAL = true</code>, and <code>Canonical = Self</code>
</div>

## What's a "canonical" key?

The specialization API memoizes pipelines based on the hash of each key, but this
can still produce duplicates. For example, if one used a list of vertex attributes
as a key, even if all the same attributes were present they could be in any order.
In each case, though the keys would be "different" they would produce the same
pipeline.

To address this, during specialization keys are processed into a [canonical]
(or "standard") form that represents the actual descriptor that was produced.
In the previous example, that would be the final `VertexBufferLayout` contained
by the pipeline descriptor. This new key is used by [`Variants`] to
perform additional checks for duplicates, but only if required. If a key is
canonical from the start, then there's no need.

For implementors: the main property of a canonical key is that if two keys hash
differently, they should nearly always produce different descriptors.

[canonical]: https://en.wikipedia.org/wiki/Canonicalization

**Methods:**

- `IS_CANONICAL`: Denotes whether this key is canonical or not. This should only be `true`
- `Canonical`: The canonical key type to convert this into during specialization.



## bevy_render::render_resource::specializer::Variants

*Struct*

A cache for variants of a resource type created by a specializer.
At most one resource will be created for each key.

**Generic Parameters:**
- T
- S

**Methods:**

- `fn new(specializer: S, base_descriptor: <T as >::Descriptor) -> Self` - Creates a new [`Variants`] from a [`Specializer`] and a base descriptor.
- `fn specialize(self: & mut Self, pipeline_cache: &PipelineCache, key: <S as >::Key) -> Result<<T as >::CachedId, BevyError>` - Specializes a resource given the [`Specializer`]'s key type.




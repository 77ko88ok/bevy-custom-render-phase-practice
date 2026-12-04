**bevy_ecs > query > world_query**

# Module: query::world_query

## Contents

**Traits**

- [`WorldQuery`](#worldquery) - Types that can be used as parameters in a [`Query`].

---

## bevy_ecs::query::world_query::WorldQuery

*Trait*

Types that can be used as parameters in a [`Query`].
Types that implement this should also implement either [`QueryData`] or [`QueryFilter`]

# Safety

Implementor must ensure that
[`update_component_access`], [`QueryData::provide_extra_access`], [`matches_component_set`], [`QueryData::fetch`], [`QueryFilter::filter_fetch`] and [`init_fetch`]
obey the following:

- For each component mutably accessed by [`QueryData::fetch`], [`update_component_access`] or [`QueryData::provide_extra_access`] should add write access unless read or write access has already been added, in which case it should panic.
- For each component readonly accessed by [`QueryData::fetch`] or [`QueryFilter::filter_fetch`], [`update_component_access`] or [`QueryData::provide_extra_access`] should add read access unless write access has already been added, in which case it should panic.
- If `fetch` mutably accesses the same component twice, [`update_component_access`] should panic.
- [`update_component_access`] may not add a `Without` filter for a component unless [`matches_component_set`] always returns `false` when the component set contains that component.
- [`update_component_access`] may not add a `With` filter for a component unless [`matches_component_set`] always returns `false` when the component set doesn't contain that component.
- In cases where the query represents a disjunction (such as an `Or` filter) where each element is a valid [`WorldQuery`], the following rules must be obeyed:
    - [`matches_component_set`] must be a disjunction of the element's implementations
    - [`update_component_access`] must replace the filters with a disjunction of filters
    - Each filter in that disjunction must be a conjunction of the corresponding element's filter with the previous `access`
- For each resource readonly accessed by [`init_fetch`], [`update_component_access`] should add read access.
- Mutable resource access is not allowed.
- Any access added during [`QueryData::provide_extra_access`] must be a subset of `available_access`, and must not conflict with any access in `access`.

When implementing [`update_component_access`], note that `add_read` and `add_write` both also add a `With` filter, whereas `extend_access` does not change the filters.

[`QueryData::provide_extra_access`]: crate::query::QueryData::provide_extra_access
[`QueryData::fetch`]: crate::query::QueryData::fetch
[`QueryFilter::filter_fetch`]: crate::query::QueryFilter::filter_fetch
[`init_fetch`]: Self::init_fetch
[`matches_component_set`]: Self::matches_component_set
[`Query`]: crate::system::Query
[`update_component_access`]: Self::update_component_access
[`QueryData`]: crate::query::QueryData
[`QueryFilter`]: crate::query::QueryFilter

**Methods:**

- `Fetch`: Per archetype/table state retrieved by this [`WorldQuery`] to compute [`Self::Item`](crate::query::QueryData::Item) for each entity.
- `State`: State used to construct a [`Self::Fetch`](WorldQuery::Fetch). This will be cached inside [`QueryState`](crate::query::QueryState),
- `shrink_fetch`: This function manually implements subtyping for the query fetches.
- `init_fetch`: Creates a new instance of [`Self::Fetch`](WorldQuery::Fetch),
- `IS_DENSE`: Returns true if (and only if) every table of every archetype matched by this fetch contains
- `set_archetype`: Adjusts internal state to account for the next [`Archetype`]. This will always be called on
- `set_table`: Adjusts internal state to account for the next [`Table`]. This will always be called on tables
- `update_component_access`: Adds any component accesses to the current entity used by this [`WorldQuery`] to `access`.
- `init_nested_access`: Adds any component accesses to other entities used by this [`WorldQuery`].
- `init_state`: Creates and initializes a [`State`](WorldQuery::State) for this [`WorldQuery`] type.
- `get_state`: Attempts to initialize a [`State`](WorldQuery::State) for this [`WorldQuery`] type using read-only
- `matches_component_set`: Returns `true` if this query matches a set of components. Otherwise, returns `false`.
- `update_archetypes`: Called when the query state is updating its archetype cache.




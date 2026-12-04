**bevy_ecs > schedule > node > SystemSets**

# Module: schedule::node::SystemSets

## Contents

**Functions**

- [`check_type_set_ambiguity`](#check_type_set_ambiguity) - Ensures that there are no edges to system-type sets that have multiple
- [`initialize`](#initialize) - Initializes all system sets' conditions that have not been

---

## bevy_ecs::schedule::node::SystemSets::check_type_set_ambiguity

*Function*

Ensures that there are no edges to system-type sets that have multiple
instances.

```rust
fn check_type_set_ambiguity(self: &Self, set_systems: &DagGroups<SystemSetKey, SystemKey>, ambiguous_with: &UnGraph<NodeId>, dependency: &DiGraph<NodeId>) -> Result<(), SystemTypeSetAmbiguityError>
```



## bevy_ecs::schedule::node::SystemSets::initialize

*Function*

Initializes all system sets' conditions that have not been
initialized yet. Because a system set's conditions may be appended to
multiple times, we track which conditions were added since the last
initialization and only initialize those.

```rust
fn initialize(self: & mut Self, world: & mut World)
```




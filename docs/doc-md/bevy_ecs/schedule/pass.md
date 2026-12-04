**bevy_ecs > schedule > pass**

# Module: schedule::pass

## Contents

**Structs**

- [`FlattenedDependencies`](#flatteneddependencies) - A wrapper around the directed, acyclic graph of system edges.

**Traits**

- [`ScheduleBuildPass`](#schedulebuildpass) - A pass for modular modification of the dependency graph.

---

## bevy_ecs::schedule::pass::FlattenedDependencies

*Struct*

A wrapper around the directed, acyclic graph of system edges.

This allows tracking mutations to the graph for recording build pass changes.

**Generic Parameters:**
- 'a

**Methods:**

- `fn add_edge(self: & mut Self, system_1: SystemKey, system_2: SystemKey)` - Adds an edge to the dependencies such that `system_1` runs before `system_2`.
- `fn remove_edge(self: & mut Self, system_1: SystemKey, system_2: SystemKey)` - Removes an edge going from `system_1` to `system_2` in the dependencies.
- `fn toposort(self: & mut Self) -> Result<&[SystemKey], DiGraphToposortError<SystemKey>>` - Returns a topological ordering of the graph, computing it if the graph is dirty.
- `fn toposort_and_graph(self: & mut Self) -> Result<(&[SystemKey], &DiGraph<SystemKey>), DiGraphToposortError<SystemKey>>` - Returns both the topological ordering and the underlying graph, computing the toposort if
- `fn analyze(self: & mut Self) -> Result<DagAnalysis<SystemKey>, DiGraphToposortError<SystemKey>>` - Processes the DAG and computes various properties about it.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::schedule::pass::ScheduleBuildPass

*Trait*

A pass for modular modification of the dependency graph.

**Methods:**

- `EdgeOptions`: Custom options for dependencies between sets or systems.
- `add_dependency`: Called when a dependency between sets or systems was explicitly added to the graph.
- `collapse_set`: Called while flattening the dependency graph. For each `set`, this method is called
- `build`: The implementation will be able to modify the `ScheduleGraph` here.




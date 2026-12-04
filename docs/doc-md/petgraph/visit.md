**petgraph > visit**

# Module: visit

## Contents

**Traits**

- [`Data`](#data) - Define associated data for nodes and edges
- [`EdgeCount`](#edgecount) - A graph with a known edge count.
- [`EdgeIndexable`](#edgeindexable) - The graph’s `NodeId`s map to indices
- [`EdgeRef`](#edgeref) - An edge reference.
- [`GetAdjacencyMatrix`](#getadjacencymatrix) - Create or access the adjacency matrix of a graph.
- [`GraphBase`](#graphbase) - Base graph trait: defines the associated node identifier and
- [`GraphProp`](#graphprop) - Edge kind property (directed or undirected edges)
- [`GraphRef`](#graphref) - A copyable reference to a graph.
- [`IntoEdgeReferences`](#intoedgereferences) - Access to the sequence of the graph’s edges
- [`IntoEdges`](#intoedges) - Access to the edges of each node.
- [`IntoEdgesDirected`](#intoedgesdirected) - Access to all edges of each node, in the specified direction.
- [`IntoNeighbors`](#intoneighbors) - Access to the neighbors of each node
- [`IntoNeighborsDirected`](#intoneighborsdirected) - Access to the neighbors of each node, through incoming or outgoing edges.
- [`IntoNodeIdentifiers`](#intonodeidentifiers) - Access to the sequence of the graph’s `NodeId`s.
- [`IntoNodeReferences`](#intonodereferences) - Access to the sequence of the graph’s nodes
- [`NodeCompactIndexable`](#nodecompactindexable) - The graph’s `NodeId`s map to indices, in a range without holes.
- [`NodeCount`](#nodecount) - A graph with a known node count.
- [`NodeIndexable`](#nodeindexable) - The graph’s `NodeId`s map to indices
- [`NodeRef`](#noderef) - A node reference.
- [`VisitMap`](#visitmap) - A mapping for storing the visited status for NodeId `N`.
- [`Visitable`](#visitable) - A graph that can create a map that tracks the visited status of its nodes.

---

## petgraph::visit::Data

*Trait*

Define associated data for nodes and edges

**Methods:**

- `NodeWeight`
- `EdgeWeight`



## petgraph::visit::EdgeCount

*Trait*

A graph with a known edge count.

**Methods:**

- `edge_count`: Return the number of edges in the graph.



## petgraph::visit::EdgeIndexable

*Trait*

The graph’s `NodeId`s map to indices

**Methods:**

- `edge_bound`: Return an upper bound of the edge indices in the graph
- `to_index`: Convert `a` to an integer index.
- `from_index`: Convert `i` to an edge index. `i` must be a valid value in the graph.



## petgraph::visit::EdgeRef

*Trait*

An edge reference.

Edge references are used by traits `IntoEdges` and `IntoEdgeReferences`.

**Methods:**

- `NodeId`
- `EdgeId`
- `Weight`
- `source`: The source node of the edge.
- `target`: The target node of the edge.
- `weight`: A reference to the weight of the edge.
- `id`: The edge’s identifier.



## petgraph::visit::GetAdjacencyMatrix

*Trait*

Create or access the adjacency matrix of a graph.

The implementor can either create an adjacency matrix, or it can return
a placeholder if it has the needed representation internally.

**Methods:**

- `AdjMatrix`: The associated adjacency matrix type
- `adjacency_matrix`: Create the adjacency matrix
- `is_adjacent`: Return true if there is an edge from `a` to `b`, false otherwise.



## petgraph::visit::GraphBase

*Trait*

Base graph trait: defines the associated node identifier and
edge identifier types.

**Methods:**

- `EdgeId`: edge identifier
- `NodeId`: node identifier



## petgraph::visit::GraphProp

*Trait*

Edge kind property (directed or undirected edges)

**Methods:**

- `EdgeType`: The kind of edges in the graph.
- `is_directed`



## petgraph::visit::GraphRef

*Trait*

A copyable reference to a graph.



## petgraph::visit::IntoEdgeReferences

*Trait*

Access to the sequence of the graph’s edges

**Methods:**

- `EdgeRef`
- `EdgeReferences`
- `edge_references`



## petgraph::visit::IntoEdges

*Trait*

Access to the edges of each node.

The edges are, depending on the graph’s edge type:

- `Directed`: All edges from `a`.
- `Undirected`: All edges connected to `a`, with `a` being the source of each edge.

This is an extended version of the trait `IntoNeighbors`; the former
only iterates over the target node identifiers, while this trait
yields edge references (trait [`EdgeRef`][er]).

[er]: trait.EdgeRef.html

**Methods:**

- `Edges`
- `edges`



## petgraph::visit::IntoEdgesDirected

*Trait*

Access to all edges of each node, in the specified direction.

The edges are, depending on the direction and the graph’s edge type:


- `Directed`, `Outgoing`: All edges from `a`.
- `Directed`, `Incoming`: All edges to `a`.
- `Undirected`, `Outgoing`: All edges connected to `a`, with `a` being the source of each edge.
- `Undirected`, `Incoming`: All edges connected to `a`, with `a` being the target of each edge.

This is an extended version of the trait `IntoNeighborsDirected`; the former
only iterates over the target node identifiers, while this trait
yields edge references (trait [`EdgeRef`][er]).

[er]: trait.EdgeRef.html

**Methods:**

- `EdgesDirected`
- `edges_directed`



## petgraph::visit::IntoNeighbors

*Trait*

Access to the neighbors of each node

The neighbors are, depending on the graph’s edge type:

- `Directed`: All targets of edges from `a`.
- `Undirected`: All other endpoints of edges connected to `a`.

**Methods:**

- `Neighbors`
- `neighbors`: Return an iterator of the neighbors of node `a`.



## petgraph::visit::IntoNeighborsDirected

*Trait*

Access to the neighbors of each node, through incoming or outgoing edges.

Depending on the graph’s edge type, the neighbors of a given directionality
are:

- `Directed`, `Outgoing`: All targets of edges from `a`.
- `Directed`, `Incoming`: All sources of edges to `a`.
- `Undirected`: All other endpoints of edges connected to `a`.

**Methods:**

- `NeighborsDirected`
- `neighbors_directed`



## petgraph::visit::IntoNodeIdentifiers

*Trait*

Access to the sequence of the graph’s `NodeId`s.

**Methods:**

- `NodeIdentifiers`
- `node_identifiers`



## petgraph::visit::IntoNodeReferences

*Trait*

Access to the sequence of the graph’s nodes

**Methods:**

- `NodeRef`
- `NodeReferences`
- `node_references`



## petgraph::visit::NodeCompactIndexable

*Trait*

The graph’s `NodeId`s map to indices, in a range without holes.

The graph's node identifiers correspond to exactly the indices
`0..self.node_bound()`.



## petgraph::visit::NodeCount

*Trait*

A graph with a known node count.

**Methods:**

- `node_count`



## petgraph::visit::NodeIndexable

*Trait*

The graph’s `NodeId`s map to indices

**Methods:**

- `node_bound`: Return an upper bound of the node indices in the graph
- `to_index`: Convert `a` to an integer index.
- `from_index`: Convert `i` to a node index. `i` must be a valid value in the graph.



## petgraph::visit::NodeRef

*Trait*

A node reference.

**Methods:**

- `NodeId`
- `Weight`
- `id`
- `weight`



## petgraph::visit::VisitMap

*Trait*

A mapping for storing the visited status for NodeId `N`.

**Methods:**

- `visit`: Mark `a` as visited.
- `is_visited`: Return whether `a` has been visited before.
- `unvisit`: Mark `a` as unvisited.



## petgraph::visit::Visitable

*Trait*

A graph that can create a map that tracks the visited status of its nodes.

**Methods:**

- `Map`: The associated map type
- `visit_map`: Create a new visitor map
- `reset_map`: Reset the visitor map (and resize to new size of graph if needed)




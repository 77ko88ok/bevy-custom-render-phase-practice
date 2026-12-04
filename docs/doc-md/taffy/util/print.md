**taffy > util > print**

# Module: util::print

## Contents

**Functions**

- [`print_tree`](#print_tree) - Prints a debug representation of the computed layout for a tree of nodes, starting with the passed root node.
- [`write_tree`](#write_tree) - Writes a debug representation of the computed layout to the writer, starting with the passed root node.

---

## taffy::util::print::print_tree

*Function*

Prints a debug representation of the computed layout for a tree of nodes, starting with the passed root node.

```rust
fn print_tree<impl PrintTree>(tree: &impl Trait, root: crate::tree::NodeId)
```



## taffy::util::print::write_tree

*Function*

Writes a debug representation of the computed layout to the writer, starting with the passed root node.

```rust
fn write_tree<impl io::Write, impl PrintTree>(writer: impl Trait, tree: &impl Trait, root: crate::tree::NodeId) -> io::Result<()>
```




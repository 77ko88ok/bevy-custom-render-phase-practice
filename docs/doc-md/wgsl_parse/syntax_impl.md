**wgsl_parse > syntax_impl**

# Module: syntax_impl

## Contents

**Enums**

- [`ModulePathParseError`](#modulepathparseerror)

**Traits**

- [`SyntaxNode`](#syntaxnode) - Trait implemented for all syntax node types.

---

## wgsl_parse::syntax_impl::ModulePathParseError

*Enum*

**Variants:**
- `Empty`
- `MisplacedPackage`
- `MisplacedSelf`
- `MisplacedSuper`



## wgsl_parse::syntax_impl::SyntaxNode

*Trait*

Trait implemented for all syntax node types.

This trait is useful for generic implementations over different syntax node types.
Node types that do not have a span, an ident, or attributes return `None`.

**Methods:**

- `span`: Span of a syntax node.
- `ident`: Identifier, if the syntax node is a declaration.
- `attributes`: List all attributes of a syntax node.
- `attributes_mut`: List all attributes of a syntax node.
- `contains_attribute`: Whether the node contains an attribute.
- `retain_attributes_mut`: Remove attributes with predicate.




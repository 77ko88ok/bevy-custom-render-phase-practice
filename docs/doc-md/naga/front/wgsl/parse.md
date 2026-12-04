**naga > front > wgsl > parse**

# Module: front::wgsl::parse

## Contents

**Structs**

- [`Options`](#options) - Configuration for the whole parser run.

---

## naga::front::wgsl::parse::Options

*Struct*

Configuration for the whole parser run.

**Fields:**
- `parse_doc_comments: bool` - Controls whether the parser should parse doc comments.
- `capabilities: crate::valid::Capabilities` - Capabilities to enable during parsing.

**Methods:**

- `fn new() -> Self` - Creates a new default [`Options`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`




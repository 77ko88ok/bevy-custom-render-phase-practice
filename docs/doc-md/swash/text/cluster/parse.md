**swash > text > cluster > parse**

# Module: text::cluster::parse

## Contents

**Structs**

- [`Parser`](#parser) - Parser that accepts a sequence of characters and outputs character clusters.

---

## swash::text::cluster::parse::Parser

*Struct*

Parser that accepts a sequence of characters and outputs character clusters.

**Generic Parameters:**
- I

**Methods:**

- `fn new(script: Script, tokens: I) -> Self` - Creates a new cluster parser for the specified script and iterator
- `fn next(self: & mut Self, cluster: & mut CharCluster) -> bool` - Parses the next cluster.




**sysinfo > common > system > ProcessRefreshKind**

# Module: common::system::ProcessRefreshKind

## Contents

**Functions**

- [`everything`](#everything) - Creates a new `ProcessRefreshKind` with every refresh set to `true` or

---

## sysinfo::common::system::ProcessRefreshKind::everything

*Function*

Creates a new `ProcessRefreshKind` with every refresh set to `true` or
[`UpdateKind::OnlyIfNotSet`].

```
use sysinfo::{ProcessRefreshKind, UpdateKind};

let r = ProcessRefreshKind::everything();

assert_eq!(r.cpu(), true);
assert_eq!(r.user(), UpdateKind::OnlyIfNotSet);
```

```rust
fn everything() -> Self
```




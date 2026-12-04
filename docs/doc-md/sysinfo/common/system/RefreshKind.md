**sysinfo > common > system > RefreshKind**

# Module: common::system::RefreshKind

## Contents

**Functions**

- [`everything`](#everything) - Creates a new `RefreshKind` with every refresh set to `true`/`Some(...)`.
- [`processes`](#processes) - Returns the value of the "processes" refresh kind.

---

## sysinfo::common::system::RefreshKind::everything

*Function*

Creates a new `RefreshKind` with every refresh set to `true`/`Some(...)`.

```
use sysinfo::RefreshKind;

let r = RefreshKind::everything();

assert_eq!(r.processes().is_some(), true);
assert_eq!(r.memory().is_some(), true);
assert_eq!(r.cpu().is_some(), true);
```

```rust
fn everything() -> Self
```



## sysinfo::common::system::RefreshKind::processes

*Function*

Returns the value of the "processes" refresh kind.

```
use sysinfo::{RefreshKind, ProcessRefreshKind};

let r = RefreshKind::nothing();
assert_eq!(r.processes().is_some(), false);

let r = r.with_processes(ProcessRefreshKind::everything());
assert_eq!(r.processes().is_some(), true);

let r = r.without_processes();
assert_eq!(r.processes().is_some(), false);
```

```rust
fn processes(self: &Self) -> Option<ProcessRefreshKind>
```




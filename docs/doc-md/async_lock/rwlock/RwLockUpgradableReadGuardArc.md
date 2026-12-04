**async_lock > rwlock > RwLockUpgradableReadGuardArc**

# Module: rwlock::RwLockUpgradableReadGuardArc

## Contents

**Functions**

- [`upgrade`](#upgrade) - Upgrades into a write lock.

---

## async_lock::rwlock::RwLockUpgradableReadGuardArc::upgrade

*Function*

Upgrades into a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use std::sync::Arc;
use async_lock::{RwLock, RwLockUpgradableReadGuardArc};

let lock = Arc::new(RwLock::new(1));

let reader = lock.upgradable_read_arc().await;
assert_eq!(*reader, 1);

let mut writer = RwLockUpgradableReadGuardArc::upgrade(reader).await;
*writer = 2;
# })
```

```rust
fn upgrade(guard: Self) -> UpgradeArc<T>
```




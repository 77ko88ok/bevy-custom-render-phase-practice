**async_lock > rwlock > RwLockUpgradableReadGuard**

# Module: rwlock::RwLockUpgradableReadGuard

## Contents

**Functions**

- [`upgrade`](#upgrade) - Upgrades into a write lock.

---

## async_lock::rwlock::RwLockUpgradableReadGuard::upgrade

*Function*

Upgrades into a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::{RwLock, RwLockUpgradableReadGuard};

let lock = RwLock::new(1);

let reader = lock.upgradable_read().await;
assert_eq!(*reader, 1);

let mut writer = RwLockUpgradableReadGuard::upgrade(reader).await;
*writer = 2;
# })
```

```rust
fn upgrade(guard: Self) -> Upgrade<'a, T>
```




**spin > rwlock > RwLockUpgradableGuard**

# Module: rwlock::RwLockUpgradableGuard

## Contents

**Functions**

- [`try_upgrade`](#try_upgrade) - Tries to upgrade an upgradeable lock guard to a writable lock guard.
- [`upgrade`](#upgrade) - Upgrades an upgradeable lock guard to a writable lock guard.

---

## spin::rwlock::RwLockUpgradableGuard::try_upgrade

*Function*

Tries to upgrade an upgradeable lock guard to a writable lock guard.

```
let mylock = spin::RwLock::new(0);
let upgradeable = mylock.upgradeable_read(); // Readable, but not yet writable

match upgradeable.try_upgrade() {
    Ok(writable) => /* upgrade successful - use writable lock guard */ (),
    Err(upgradeable) => /* upgrade unsuccessful */ (),
};
```

```rust
fn try_upgrade(self: Self) -> Result<RwLockWriteGuard<'rwlock, T, R>, Self>
```



## spin::rwlock::RwLockUpgradableGuard::upgrade

*Function*

Upgrades an upgradeable lock guard to a writable lock guard.

```
let mylock = spin::RwLock::new(0);

let upgradeable = mylock.upgradeable_read(); // Readable, but not yet writable
let writable = upgradeable.upgrade();
```

```rust
fn upgrade(self: Self) -> RwLockWriteGuard<'rwlock, T, R>
```




**wesl > package > PackageBuilder**

# Module: package::PackageBuilder

## Contents

**Functions**

- [`scan_root`](#scan_root) - Read all files to include in the package, starting from the package root directory.

---

## wesl::package::PackageBuilder::scan_root

*Function*

Read all files to include in the package, starting from the package root directory.

The package will include all `.wesl` and `.wgsl` files reachable from the package root, recursively.

```rust
fn scan_root<impl AsRef<Path>>(self: Self, pkg_root_dir: impl Trait) -> Result<Package, ScanDirectoryError>
```




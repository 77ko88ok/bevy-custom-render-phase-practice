**bevy_platform > sync**

# Module: sync

## Contents

**Modules**

- [`atomic`](#atomic) - Provides various atomic alternatives to language primitives.

---

## Module: atomic

Provides various atomic alternatives to language primitives.

Certain platforms lack complete atomic support, requiring the use of a fallback
such as `portable-atomic`.
Using these types will ensure the correct atomic provider is used without the need for
feature gates in your own code.




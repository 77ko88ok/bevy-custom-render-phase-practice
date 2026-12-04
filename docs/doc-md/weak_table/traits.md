**weak_table > traits**

# Module: traits

## Contents

**Traits**

- [`WeakElement`](#weakelement) - Interface for elements that can be stored in weak hash tables.
- [`WeakKey`](#weakkey) - Interface for elements that can act as keys in weak hash tables.

---

## weak_table::traits::WeakElement

*Trait*

Interface for elements that can be stored in weak hash tables.

This trait applies to the weak version of a reference-counted pointer; it can be used to
convert a weak pointer into a strong pointer and back. For example, the impl for
`std::rc::Weak<T>` defines the `Strong` associated type as `std::rc::Rc<T>`. Then method
`new` can be used to downgrade an `Rc<T>` to a `Weak<T>`, and method `view` can be used to
upgrade a `Weak<T>` into an `Rc<T>`, if it's still alive. If we think of the weak pointer as
what is stored, then the strong pointer is a temporary view of it.

**Methods:**

- `Strong`: The type at which a weak element can be viewed.
- `new`: Constructs a weak pointer from a strong pointer.
- `view`: Acquires a strong pointer from a weak pointer.
- `is_expired`: Is the given weak element expired?
- `clone`: Clones a strong pointer.



## weak_table::traits::WeakKey

*Trait*

Interface for elements that can act as keys in weak hash tables.

To use an element as a weak hash map key or weak hash set element), the hash table
needs to be able to view the actual key values to hash and compare them. This trait
provides the necessary mechanism.

**Methods:**

- `Key`: The underlying key type.
- `with_key`: Allows borrowing a view of the key, via a callback.
- `hash`: Hashes the key `view` into the given `Hasher`.
- `equals`: Returns whether the key `view` equals the given `key`.




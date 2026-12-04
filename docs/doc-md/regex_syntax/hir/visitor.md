**regex_syntax > hir > visitor**

# Module: hir::visitor

## Contents

**Functions**

- [`visit`](#visit) - Executes an implementation of `Visitor` in constant stack space.

**Traits**

- [`Visitor`](#visitor) - A trait for visiting the high-level IR (HIR) in depth first order.

---

## regex_syntax::hir::visitor::Visitor

*Trait*

A trait for visiting the high-level IR (HIR) in depth first order.

The principle aim of this trait is to enable callers to perform case
analysis on a high-level intermediate representation of a regular
expression without necessarily using recursion. In particular, this permits
callers to do case analysis with constant stack usage, which can be
important since the size of an HIR may be proportional to end user input.

Typical usage of this trait involves providing an implementation and then
running it using the [`visit`] function.

**Methods:**

- `Output`: The result of visiting an HIR.
- `Err`: An error that visiting an HIR might return.
- `finish`: All implementors of `Visitor` must provide a `finish` method, which
- `start`: This method is called before beginning traversal of the HIR.
- `visit_pre`: This method is called on an `Hir` before descending into child `Hir`
- `visit_post`: This method is called on an `Hir` after descending all of its child
- `visit_alternation_in`: This method is called between child nodes of an alternation.
- `visit_concat_in`: This method is called between child nodes of a concatenation.



## regex_syntax::hir::visitor::visit

*Function*

Executes an implementation of `Visitor` in constant stack space.

This function will visit every node in the given `Hir` while calling
appropriate methods provided by the [`Visitor`] trait.

The primary use case for this method is when one wants to perform case
analysis over an `Hir` without using a stack size proportional to the depth
of the `Hir`. Namely, this method will instead use constant stack space,
but will use heap space proportional to the size of the `Hir`. This may be
desirable in cases where the size of `Hir` is proportional to end user
input.

If the visitor returns an error at any point, then visiting is stopped and
the error is returned.

```rust
fn visit<V>(hir: &crate::hir::Hir, visitor: V) -> Result<<V as >::Output, <V as >::Err>
```




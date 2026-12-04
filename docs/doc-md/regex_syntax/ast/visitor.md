**regex_syntax > ast > visitor**

# Module: ast::visitor

## Contents

**Functions**

- [`visit`](#visit) - Executes an implementation of `Visitor` in constant stack space.

**Traits**

- [`Visitor`](#visitor) - A trait for visiting an abstract syntax tree (AST) in depth first order.

---

## regex_syntax::ast::visitor::Visitor

*Trait*

A trait for visiting an abstract syntax tree (AST) in depth first order.

The principle aim of this trait is to enable callers to perform case
analysis on an abstract syntax tree without necessarily using recursion.
In particular, this permits callers to do case analysis with constant stack
usage, which can be important since the size of an abstract syntax tree
may be proportional to end user input.

Typical usage of this trait involves providing an implementation and then
running it using the [`visit`] function.

Note that the abstract syntax tree for a regular expression is quite
complex. Unless you specifically need it, you might be able to use the much
simpler [high-level intermediate representation](crate::hir::Hir) and its
[corresponding `Visitor` trait](crate::hir::Visitor) instead.

**Methods:**

- `Output`: The result of visiting an AST.
- `Err`: An error that visiting an AST might return.
- `finish`: All implementors of `Visitor` must provide a `finish` method, which
- `start`: This method is called before beginning traversal of the AST.
- `visit_pre`: This method is called on an `Ast` before descending into child `Ast`
- `visit_post`: This method is called on an `Ast` after descending all of its child
- `visit_alternation_in`: This method is called between child nodes of an
- `visit_concat_in`: This method is called between child nodes of a concatenation.
- `visit_class_set_item_pre`: This method is called on every [`ClassSetItem`](ast::ClassSetItem)
- `visit_class_set_item_post`: This method is called on every [`ClassSetItem`](ast::ClassSetItem)
- `visit_class_set_binary_op_pre`: This method is called on every
- `visit_class_set_binary_op_post`: This method is called on every
- `visit_class_set_binary_op_in`: This method is called between the left hand and right hand child nodes



## regex_syntax::ast::visitor::visit

*Function*

Executes an implementation of `Visitor` in constant stack space.

This function will visit every node in the given `Ast` while calling the
appropriate methods provided by the [`Visitor`] trait.

The primary use case for this method is when one wants to perform case
analysis over an `Ast` without using a stack size proportional to the depth
of the `Ast`. Namely, this method will instead use constant stack size, but
will use heap space proportional to the size of the `Ast`. This may be
desirable in cases where the size of `Ast` is proportional to end user
input.

If the visitor returns an error at any point, then visiting is stopped and
the error is returned.

```rust
fn visit<V>(ast: &crate::ast::Ast, visitor: V) -> Result<<V as >::Output, <V as >::Err>
```




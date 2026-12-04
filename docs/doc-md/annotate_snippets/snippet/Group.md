**annotate_snippets > snippet > Group**

# Module: snippet::Group

## Contents

**Functions**

- [`with_level`](#with_level) - Create a title-less group with a primary [`Level`] for [`AnnotationKind::Primary`]
- [`with_title`](#with_title) - Create group with a [`Title`], deriving [`AnnotationKind::Primary`] from its [`Level`]

---

## annotate_snippets::snippet::Group::with_level

*Function*

Create a title-less group with a primary [`Level`] for [`AnnotationKind::Primary`]

# Example

```rust
# #[allow(clippy::needless_doctest_main)]
use annotate_snippets::{AnnotationKind, Group, Level, Renderer, Snippet, renderer::DecorStyle};

fn main() {
    let source = r#"# Docstring followed by a newline

def foobar(door, bar={}):
    """
    """
"#;

    let report = &[Group::with_level(Level::NOTE)
        .element(
            Snippet::source(source)
                .fold(false)
                .annotation(AnnotationKind::Primary.span(56..58).label("B006")),
        )
        .element(Level::HELP.message("Replace with `None`; initialize within function"))];

    let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
    anstream::println!("{}", renderer.render(report));
}
```
<svg width="740px" height="200px" xmlns="http://www.w3.org/2000/svg">
  <style>
    .fg { fill: #AAAAAA }
    .bg { fill: #000000 }
    .fg-bright-blue { fill: #5555FF }
    .fg-bright-green { fill: #55FF55 }
    .container {
      padding: 0 10px;
      line-height: 18px;
    }
    .bold { font-weight: bold; }
    tspan {
      font: 14px SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace;
      white-space: pre;
      line-height: 18px;
    }
  </style>

  <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />

  <text xml:space="preserve" class="container fg">
    <tspan x="10px" y="28px"><tspan> </tspan><tspan class="fg-bright-blue bold"> ╭▸ </tspan>
</tspan>
    <tspan x="10px" y="46px"><tspan class="fg-bright-blue bold">1</tspan><tspan> </tspan><tspan class="fg-bright-blue bold">│</tspan><tspan> # Docstring followed by a newline</tspan>
</tspan>
    <tspan x="10px" y="64px"><tspan class="fg-bright-blue bold">2</tspan><tspan> </tspan><tspan class="fg-bright-blue bold">│</tspan>
</tspan>
    <tspan x="10px" y="82px"><tspan class="fg-bright-blue bold">3</tspan><tspan> </tspan><tspan class="fg-bright-blue bold">│</tspan><tspan> def foobar(door, bar={}):</tspan>
</tspan>
    <tspan x="10px" y="100px"><tspan>  </tspan><tspan class="fg-bright-blue bold">│</tspan><tspan>                      </tspan><tspan class="fg-bright-green bold">━━</tspan><tspan> </tspan><tspan class="fg-bright-green bold">B006</tspan>
</tspan>
    <tspan x="10px" y="118px"><tspan class="fg-bright-blue bold">4</tspan><tspan> </tspan><tspan class="fg-bright-blue bold">│</tspan><tspan>     """</tspan>
</tspan>
    <tspan x="10px" y="136px"><tspan class="fg-bright-blue bold">5</tspan><tspan> </tspan><tspan class="fg-bright-blue bold">│</tspan><tspan>     """</tspan>
</tspan>
    <tspan x="10px" y="154px"><tspan>  </tspan><tspan class="fg-bright-blue bold">│</tspan>
</tspan>
    <tspan x="10px" y="172px"><tspan>  </tspan><tspan class="fg-bright-blue bold">╰ </tspan><tspan class="bold">help</tspan><tspan>: Replace with `None`; initialize within function</tspan>
</tspan>
    <tspan x="10px" y="190px">
</tspan>
  </text>

</svg>

```rust
fn with_level(level: Level<'a>) -> Self
```



## annotate_snippets::snippet::Group::with_title

*Function*

Create group with a [`Title`], deriving [`AnnotationKind::Primary`] from its [`Level`]

```rust
fn with_title(title: Title<'a>) -> Self
```




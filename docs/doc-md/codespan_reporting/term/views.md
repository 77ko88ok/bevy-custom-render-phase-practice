**codespan_reporting > term > views**

# Module: term::views

## Contents

**Structs**

- [`RichDiagnostic`](#richdiagnostic) - Output a richly formatted diagnostic, with source code previews.
- [`ShortDiagnostic`](#shortdiagnostic) - Output a short diagnostic, with a line number, severity, and message.

---

## codespan_reporting::term::views::RichDiagnostic

*Struct*

Output a richly formatted diagnostic, with source code previews.

**Generic Parameters:**
- 'diagnostic
- 'config
- FileId

**Methods:**

- `fn new(diagnostic: &'diagnostic Diagnostic<FileId>, config: &'config Config) -> RichDiagnostic<'diagnostic, 'config, FileId>`
- `fn render<'files, impl Files<'files, FileId = FileId> + ?Sized>(self: &Self, files: &'files impl Trait, renderer: & mut Renderer) -> Result<(), Error>`



## codespan_reporting::term::views::ShortDiagnostic

*Struct*

Output a short diagnostic, with a line number, severity, and message.

**Generic Parameters:**
- 'diagnostic
- FileId

**Methods:**

- `fn new(diagnostic: &'diagnostic Diagnostic<FileId>, show_notes: bool) -> ShortDiagnostic<'diagnostic, FileId>`
- `fn render<'files, impl Files<'files, FileId = FileId> + ?Sized>(self: &Self, files: &'files impl Trait, renderer: & mut Renderer) -> Result<(), Error>`




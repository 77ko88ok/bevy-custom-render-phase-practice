# naga

Naga can be used to translate source code written in one shading language to another.

# Example

The following example translates WGSL to GLSL.
It requires the features `"wgsl-in"` and `"glsl-out"` to be enabled.
```ignore
let wgsl_source = "
@fragment
fn main_fs() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 1.0, 1.0);
}
";

// Parse the source into a Module.
let module: naga::Module = naga::front::wgsl::parse_str(wgsl_source)?;

// Validate the module.
// Validation can be made less restrictive by changing the ValidationFlags.
let module_info: naga::valid::ModuleInfo =
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .subgroup_stages(naga::valid::ShaderStages::all())
    .subgroup_operations(naga::valid::SubgroupOperationSet::all())
    .validate(&module)?;

// Translate the module.
use naga::back::glsl;
let mut glsl_source = String::new();
glsl::Writer::new(
    &mut glsl_source,
    &module,
    &module_info,
    &glsl::Options::default(),
    &glsl::PipelineOptions {
        entry_point: "main_fs".into(),
        shader_stage: naga::ShaderStage::Fragment,
        multiview: None,
    },
    naga::proc::BoundsCheckPolicies::default(),
)?.write()?;

assert_eq!(glsl_source, "\
#version 310 es

precision highp float;
precision highp int;

layout(location = 0) out vec4 _fs2p_location0;

void main() {
    _fs2p_location0 = vec4(1.0, 1.0, 1.0, 1.0);
    return;
}

");

# Ok::<(), Box<dyn core::error::Error>>(())
```

## Modules

### [`naga`](naga.md)

*10 modules, 2 constants*

### [`arena`](arena.md)

*1 struct*

### [`arena::handle`](arena/handle.md)

*2 structs*

### [`arena::handle_set`](arena/handle_set.md)

*1 struct, 1 trait*

### [`arena::range`](arena/range.md)

*2 structs*

### [`arena::unique_arena`](arena/unique_arena.md)

*1 struct*

### [`arena::unique_arena::UniqueArena`](arena/unique_arena/UniqueArena.md)

*1 function*

### [`back`](back.md)

*1 function, 2 constants, 2 enums, 2 type aliases, 3 modules, 3 structs*

### [`back::hlsl`](back/hlsl.md)

*10 structs, 2 functions, 3 enums, 4 type aliases*

### [`back::hlsl::Writer`](back/hlsl/Writer.md)

*1 function*

### [`back::pipeline_constants`](back/pipeline_constants.md)

*1 enum, 1 function*

### [`back::spv`](back/spv.md)

*2 enums, 2 functions, 7 structs*

### [`back::spv::helpers`](back/spv/helpers.md)

*1 enum*

### [`back::spv::mesh_shader`](back/spv/mesh_shader.md)

*2 structs*

### [`common`](common.md)

*2 modules*

### [`common::diagnostic_debug`](common/diagnostic_debug.md)

*1 struct, 2 traits*

### [`common::diagnostic_display`](common/diagnostic_display.md)

*1 struct*

### [`common::wgsl::diagnostics`](common/wgsl/diagnostics.md)

*1 struct*

### [`common::wgsl::to_wgsl`](common/wgsl/to_wgsl.md)

*1 function, 2 traits*

### [`common::wgsl::types`](common/wgsl/types.md)

*1 trait*

### [`compact`](compact.md)

*1 enum, 1 function*

### [`diagnostic_filter`](diagnostic_filter.md)

*2 structs, 3 enums*

### [`error`](error.md)

*1 struct*

### [`front`](front.md)

*1 module, 2 structs*

### [`front::SymbolTable`](front/SymbolTable.md)

*4 functions*

### [`front::Typifier`](front/Typifier.md)

*2 functions*

### [`front::wgsl`](front/wgsl.md)

*1 function, 1 struct*

### [`front::wgsl::error`](front/wgsl/error.md)

*1 struct*

### [`front::wgsl::parse`](front/wgsl/parse.md)

*1 struct*

### [`front::wgsl::parse::directive::enable_extension`](front/wgsl/parse/directive/enable_extension.md)

*3 enums*

### [`front::wgsl::parse::directive::language_extension`](front/wgsl/parse/directive/language_extension.md)

*3 enums*

### [`ir`](ir.md)

*1 type alias, 21 structs, 39 enums*

### [`ir::Expression`](ir/Expression.md)

*1 function*

### [`ir::MathFunction`](ir/MathFunction.md)

*1 function*

### [`ir::Module`](ir/Module.md)

*5 functions*

### [`ir::TypeInner`](ir/TypeInner.md)

*5 functions*

### [`ir::block`](ir/block.md)

*1 struct*

### [`keywords`](keywords.md)

*1 module*

### [`keywords::wgsl`](keywords/wgsl.md)

*2 constants, 2 statics*

### [`proc`](proc.md)

*1 function, 1 module, 2 structs, 3 enums*

### [`proc::constant_evaluator`](proc/constant_evaluator.md)

*2 enums, 2 structs*

### [`proc::constant_evaluator::ConstantEvaluator`](proc/constant_evaluator/ConstantEvaluator.md)

*2 functions*

### [`proc::emitter`](proc/emitter.md)

*1 struct*

### [`proc::index`](proc/index.md)

*1 struct, 3 functions, 4 enums*

### [`proc::keyword_set`](proc/keyword_set.md)

*2 structs*

### [`proc::layouter`](proc/layouter.md)

*1 enum, 4 structs*

### [`proc::namer`](proc/namer.md)

*1 struct, 1 type alias, 2 enums*

### [`proc::namer::Namer`](proc/namer/Namer.md)

*1 function*

### [`proc::overloads`](proc/overloads.md)

*1 trait*

### [`proc::overloads::constructor_set`](proc/overloads/constructor_set.md)

*1 enum*

### [`proc::overloads::rule`](proc/overloads/rule.md)

*1 enum, 2 structs*

### [`proc::terminator`](proc/terminator.md)

*1 function*

### [`proc::type_methods`](proc/type_methods.md)

*4 functions*

### [`proc::typifier`](proc/typifier.md)

*1 function, 1 struct, 2 enums*

### [`proc::typifier::ResolveContext`](proc/typifier/ResolveContext.md)

*1 function*

### [`proc::typifier::TypeResolution`](proc/typifier/TypeResolution.md)

*1 function*

### [`racy_lock`](racy_lock.md)

*1 struct*

### [`span`](span.md)

*1 type alias, 3 structs*

### [`span::WithSpan`](span/WithSpan.md)

*1 function*

### [`valid`](valid.md)

*1 constant, 3 enums, 6 structs*

### [`valid::Validator`](valid/Validator.md)

*1 function*

### [`valid::analyzer`](valid/analyzer.md)

*1 enum, 6 structs*

### [`valid::compose`](valid/compose.md)

*1 enum*

### [`valid::expression`](valid/expression.md)

*1 function, 3 enums*

### [`valid::function`](valid/function.md)

*5 enums*

### [`valid::handles`](valid/handles.md)

*1 enum, 1 struct*

### [`valid::immediates`](valid/immediates.md)

*1 struct*

### [`valid::interface`](valid/interface.md)

*3 enums*

### [`valid::type`](valid/type.md)

*1 struct, 4 enums*


## `custom_render_phase.rs`
### 概要
メインパスの不透明（Opaque）パス実行後に、特定のマーカーコンポーネント（`DrawStencil`）が付与された 3D メッシュのみを抽出して独自に描画するカスタムレンダーフェーズ（`Stencil3d`）を構築するサンプルコード。

### Bevy 0.20 の変更点・API
* `Mesh3d` / `MeshMaterial3d`: 0.20 で更新された 3D メッシュおよびマテリアルコンポーネントを使用してエンティティを生成しています。
* `#[extract_app(RenderApp)]`: `ExtractComponent` マクロでメインワールドからレンダーワールドへコンポーネントを転送する際、対象のサブアプリ（`RenderApp`）を属性明示する仕様に対応しています。
* `RenderApp` への登録と順序制御: `SortedRenderPhasePlugin::<Stencil3d, MeshPipeline>` を用いてレンダーフェーズを初期化し、`Core3dSystems::MainPass` 内で `main_opaque_pass_3d` の直後にカスタムパス（`custom_draw_system`）が実行されるようシステムセットを配置しています。
* `SpecializedMeshPipeline`: 頂点位置属性（`ATTRIBUTE_POSITION`）や頂点位置圧縮（`COMPRESS_POSITION`）の有無に応じて、GPU 用グラフィックスパイプラインを動的に特殊化（Specialize）する仕組みを解説しています。
* `ViewSortedRenderPhases` / `RetainedViewEntity`: ビュー（カメラ）ごとのレンダリングフェーズ管理とエンティティ保持構造体にインライン解説を追加しています。

--- 

## `custom_stencil.wesl`
### 概要
頂点シェーダーでメッシュのローカル座標をワールド空間およびクリップ空間に変換し、フラグメントシェーダーで単色（赤色）のステンシル領域を出力する WGSL/WESL シェーダーコードです。

# Bevy 0.20 の変更点・API
* WESL (WebGPU Extended Shader Language) 規格: Bevy 0.20 では Naga 拡張に代わり WESL が正式採用され、ファイル拡張子が `.wesl` となっています。
* `import` 構文: 従来の `#import` 指示子から `import bevy_pbr::render::{...};` の標準 WESL インポート構文への変更を反映・解説しています。
* `@if` 条件コンパイル: 頂点位置圧縮フラグ `VERTEX_POSITIONS_COMPRESSED` に応じた条件コンパイルを `@if` 構文で記述し、デコンプレス処理（`decompress_vertex_position`）のコードラインにも注釈を追加しています。


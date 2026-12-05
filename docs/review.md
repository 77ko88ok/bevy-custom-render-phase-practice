# Bevyカスタムレンダーフェーズ実装（custom-render-phase）とBevyレンダリング構造の対比・対応詳細解説
made by Gemini

BevyエンジンはBevy 0.6以降、メインワールド（Main World）のゲームロジックとレンダーワールド（Render World）の描画処理を分離したパイプライン化レンダラー（Pipelined Renderer）を採用しています。本ドキュメントは、Bevy公式サンプル`custom-render-phase`をベースとした学習用リポジトリ`77ko88ok/bevy-custom-render-phase-practice`の実装コード（`src/main.rs` / `custom_render_phase.rs` および `assets/shaders/custom_stencil.wesl`）に含まれるすべての構造体、トレイト、関数、型エイリアス、ジェネリクス、システムが、Bevyの内部クレートAPI（`bevy_render`、`bevy_pbr`、`bevy_core_pipeline`）、公式ドキュメント、リリースノートの概念とどのように対応しているかを詳細に解き明かした技術リファレンスです。

---

## 1. 全体アーキテクチャとパイプライン化ライフサイクルの位置づけ

Bevyのレンダリングシステムは、CPU側でのデータ抽出・準備・キューイングからGPU側での描画コマンド実行までを段階的なシステムセット（`RenderSystems`）として管理しています。独自のレンダーフェーズ（Custom Render Phase）を構築することは、Bevyの不透明相（`Opaque3d`）や透明相（`Transparent3d`）などの標準パスとは独立した描画順序やパイプライン設定（ステンシルマスク作成、特殊ポストエフェクト用パスなど）をレンダーアプリ内に安全に割り込ませることを意味します。

以下の表は、実装コード内で登録されている各システム関数が、Bevyのどのスケジュールおよびシステムセット（`RenderSystems` / `Core3dSystems`）で実行され、どのようなアーキテクチャ上の役割を果たしているかをまとめたものです。

| スケジュール / システムセット | 実装関数 / システム | 対応するBevy内部型・API | アーキテクチャ上の役割と動作詳細 |
| :--- | :--- | :--- | :--- |
| **ExtractSchedule** | `extract_camera_phases` | `Extract<Query<...>>`, `ViewSortedRenderPhases<Stencil3d>` | メインワールドのアクティブな`Camera3d`を抽出し、レンダーワールドの`ViewSortedRenderPhases`の各ビュー用フェーズバッファをフレーム初期化・クリーンアップする。 |
| **RenderStartup** | `init_stencil_pipeline` | `Commands`, `Res<MeshPipeline>`, `Res<AssetServer>` | GPUパイプラインリソース（`StencilPipeline`）の初期化。ベースとなる`MeshPipeline`とWESLシェーダーアセットをロードし、ワールドへ挿入する。 |
| **RenderSystems::QueueMeshes** | `queue_custom_meshes` | `DirtySpecializations`, `SpecializedMeshPipelines`, `ViewKeyCache` | ビューごとに可視メッシュと`DrawStencil`マーカーを検証し、パイプラインを特殊化。`Stencil3d`アイテムをフェーズへ追加する。 |
| **RenderSystems::PhaseSort** | `sort_phase_system::<Stencil3d>` | `bevy_render::render_phase::sort_phase_system` | 視点からの距離（`FloatOrd`）に基づき、フェーズアイテム`Stencil3d`を整列（ソート）する。 |
| **RenderSystems::PrepareResources** | `batch_and_prepare_sorted_render_phase::<Stencil3d, StencilPipeline>` | `GetBatchData`, `GetFullBatchData`, `BatchedInstanceBuffers` | CPU/GPUのユニフォームバッファ構築およびMDI（Multi Draw Indirect）用間接描画パラメータバッファの準備を行う。 |
| **Core3dSystems::MainPass** | `custom_draw_system` | `RenderContext`, `TrackedRenderPass`, `ViewQuery` | `main_opaque_pass_3d`の直後に実行。`RenderContext`から`TrackedRenderPass`を開始し、`stencil_phase.render()`を呼び出してGPUコマンドを発行する。 |

---

## 2. 実装コード要素とBevy API・クレート・ドキュメント対応マトリクス

実装コード内に登場する主要な型、トレイト、関数、ジェネリクス表記と、それらに対応するBevyのクレートAPIおよび公式ドキュメント上の概念との対比マトリクスです。

| 実装要素（コード表現） | 種別 | 対応するBevyクレート / API型 | Bevyドキュメント / アーキテクチャ上の詳細役割 |
| :--- | :--- | :--- | :--- |
| `DrawStencil` | 構造体 (Component) | `bevy_render::extract_component::ExtractComponent` | メインワールドのエンティティをカスタム描画対象として識別するマーカー。`#[extract_app(RenderApp)]`により`ExtractSchedule`時に自動抽出される。 |
| `MeshStencilPhasePlugin` | 構造体 (Plugin) | `bevy_app::Plugin`, `bevy_render::RenderApp` | メインAppおよび`RenderApp`サブアプリに必要なリソース、システム、レンダーコマンド、`SortedRenderPhasePlugin`を一括登録するプラグイン。 |
| `StencilPipeline` | 構造体 (Resource) | `bevy_pbr::MeshPipeline`, `bevy_asset::Handle<Shader>` | Bevy標準の`MeshPipeline`とカスタムシェーダー（`custom_stencil.wesl`）を保持するパイプラインリソース。 |
| `init_stencil_pipeline` | システム関数 | `bevy_ecs::system::Commands` | `RenderStartup`スケジュールで実行され、`MeshPipelineSystems`完了後に`StencilPipeline`リソースを初期化する。 |
| `SpecializedMeshPipeline` | トレイト実装 | `bevy_render::render_resource::SpecializedMeshPipeline` | 頂点レイアウトやシェーダー定義（`shader_defs`）を、メッシュのトポロジーやキーに応じて動的に構築・最適化するインターフェース。 |
| `DrawMesh3dStencil` | 型エイリアス (Tuple) | `bevy_render::render_phase::RenderCommand` | 描画パス実行時にパイプライン設定や各種バインドグループ設定、描画呼び出しを順次行うレンダリングコマンドの組み合わせ。 |
| `SetItemPipeline` | 構造体 (RenderCommand) | `bevy_render::render_phase::SetItemPipeline` | キャッシュされたパイプラインIDから実際のレンダーパイプラインを`TrackedRenderPass`にバインドする標準描画コマンド。 |
| `SetMeshViewBindGroup<0>` | 構造体 (RenderCommand) | `bevy_pbr::SetMeshViewBindGroup` | ビューの行列や投影行列等のカメラ情報をシェーダーのバインドグループ0（`@group(0)`）にバインドするコマンド。 |
| `SetMeshViewEmptyBindGroup<1>` | 構造体 (RenderCommand) | `bevy_pbr::SetMeshViewEmptyBindGroup` | マテリアルバインドグループが存在しないパスにおいて、バインドグループ1に空のレイアウトを割り当てるコマンド。 |
| `SetMeshBindGroup<2>` | 構造体 (RenderCommand) | `bevy_pbr::SetMeshBindGroup` | メッシュのワールド変換行列（Transform）等をシェーダーのバインドグループ2（`@group(2)`）にバインドするコマンド。 |
| `DrawMesh` | 構造体 (RenderCommand) | `bevy_pbr::DrawMesh` | 頂点バッファ・インデックスバッファを設定し、`pass.draw_indexed`または`pass.draw`を発行する最終描画コマンド。 |
| `Stencil3d` | 構造体 | `bevy_render::render_phase::PhaseItem` | レンダーワールド内でソートされ、描画コマンド群を実行するための基本フェーズアイテム要素。 |
| `PhaseItem` | トレイト実装 | `bevy_render::render_phase::PhaseItem` | 描画対象エンティティペア（`(Entity, MainEntity)`）、描画関数ID（`DrawFunctionId`）、バッチレンジ等を提供する必須インターフェース。 |
| `SortedPhaseItem` | トレイト実装 | `bevy_render::render_phase::SortedPhaseItem` | ソートキー（`type SortKey = FloatOrd`）を定義し、カメラからの距離による前後関係の整列ロジックを提供するトレイト。 |
| `CachedRenderPipelinePhaseItem` | トレイト実装 | `bevy_render::render_phase::CachedRenderPipelinePhaseItem` | アイテムが使用するパイプラインID（`CachedRenderPipelineId`）を返し、パイプラインキャッシュからの高速検索を可能にする。 |
| `GetBatchData` | トレイト実装 | `bevy_render::batching::gpu_preprocessing::GetBatchData` | CPUビルド時にメッシュのトランスフォームデータ（`MeshUniform`）を抽出し、ユニフォームバッファに配置するインターフェース。 |
| `GetFullBatchData` | トレイト実装 | `bevy_render::batching::gpu_preprocessing::GetFullBatchData` | GPUビルド / MDI（Multi Draw Indirect）時にインデックス比較や間接描画パラメータ（`IndirectParametersMetadata`）を構築する拡張トレイト。 |
| `extract_camera_phases` | システム関数 | `bevy_render::render_phase::ViewSortedRenderPhases` | アクティブなカメラを抽出し、`RetainedViewEntity`を用いて`ViewSortedRenderPhases<Stencil3d>`のフレーム用バッファ領域を準備する。 |
| `PendingCustomMeshQueues` | 構造体 (Resource) | `bevy_render::camera::PendingQueues` | アセット（メッシュ）のロードが未完了なエンティティを一時保持し、次フレームで再キューイングを行うためのリソース。 |
| `queue_custom_meshes` | システム関数 | `bevy_render::camera::DirtySpecializations` | 可視エンティティと`DrawStencil`の有無を判定し、パイプラインを特殊化した上で`Stencil3d`アイテムをフェーズへ追加するキューシステム。 |
| `custom_draw_system` | システム関数 | `bevy_render::renderer::RenderContext`, `TrackedRenderPass` | レンダリングパス（`begin_tracked_render_pass`）を開始し、`stencil_phase.render()`を呼び出して実際のGPUコマンドを送信する。 |

---

## 3. コンポーネント・構造体・トレイトの深掘り技術解析

### 3.1 マーカーコンポーネントとデータ抽出（Extract）
* **`DrawStencil`**: `#[derive(Component, ExtractComponent)]`および`#[extract_app(RenderApp)]`属性が指定されています。これは`bevy_render::extract_component::ExtractComponentPlugin::<DrawStencil>`と連携し、メインアプリのワールドで`DrawStencil`が付与されたエンティティを、毎フレーム`ExtractSchedule`の同期タイミングでレンダーアプリ（`RenderApp`）のワールドへ自動複製します。

### 3.2 パイプライン管理と動的特殊化（Pipeline Specialization）
* **`StencilPipeline`**: Bevy標準の`bevy_pbr::MeshPipeline`を内部リソースとして保持します。Bevy 0.6以降で導入された設計方針に従い、標準の`MeshPipeline`が持つビューレイアウト（`view_layout.main_layout`, `empty_layout`）およびメッシュレイアウト（`model_only`）を直接再利用することで、独自のパイプラインでありながらBevyの標準ビューユニフォームおよびメッシュユニフォームと完全な互換性を維持しています。
* **`SpecializedMeshPipeline`**: `bevy_render::render_resource::SpecializedMeshPipeline`トレイトを実装しています。
  * **`type Key = MeshPipelineKey`**: `bevy_pbr::MeshPipelineKey`をキー型として使用します。これにはMSAAサンプル数、ターゲットカラーフォーマット、トポロジー（`TriangleList`など）のビットフラグが格納されます。
  * **`fn specialize(...)`**: メッシュの頂点レイアウト情報（`MeshVertexBufferLayoutRef`）を調査し、位置属性（`Mesh::ATTRIBUTE_POSITION`）が含まれているか、また位置属性の圧縮（`COMPRESS_POSITION`）が有効化されているかに応じてシェーダー定義（`shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into())`）を切り替え、動的に`RenderPipelineDescriptor`を生成します。

### 3.3 フェーズアイテム（Phase Item）の内部機構
* **`Stencil3d`**: `ViewSortedRenderPhases<Stencil3d>`で管理される個別の描画要素です。以下の主要トレイトを実装しています。
  1. **`PhaseItem`**: レンダーワールドのエンティティとメインワールドのエンティティのペア `(Entity, MainEntity)`、描画関数ID `DrawFunctionId`、バッチレンジ `batch_range: Range<u32>`、およびエクストラインデックス `extra_index` へのアクセスを提供します。
  2. **`SortedPhaseItem`**: `type SortKey = FloatOrd` を指定し、`recalculate_sort_keys` 内で `view.rangefinder3d()` を用いて視点からの距離（`sort_distance`）を計算・設定します。ソートシステム `sort_phase_system::<Stencil3d>` はこのキーに基づき、メッシュの描画順序を自動的に整列します。
  3. **`CachedRenderPipelinePhaseItem`**: 特殊化およびコンパイル済みのパイプラインID（`CachedRenderPipelineId`）を返し、描画実行時にパイプラインキャッシュ（`PipelineCache`）から即座にGPU状態を復元できるようにします。

### 3.4 バッチ処理とGPUプレプロセッシング（`GetBatchData` / `GetFullBatchData`）
`StencilPipeline`は`GetBatchData`および`GetFullBatchData`トレイトを実装しています。これにより、Bevyの統合バッチ処理・GPUプレプロセッシング機構（`bevy_render::batching::gpu_preprocessing`）と連携します。
* **`GetBatchData`**: CPU側でユニフォームバッファを構築するモード（`RenderMeshInstances::CpuBuilding`）において呼び出され、メッシュのトランスフォーム行列やタグ情報から`MeshUniform`構造体を生成します。
* **`GetFullBatchData`**: GPU側でバッファ構築を行うモード（`RenderMeshInstances::GpuBuilding`）やマルチドロー・インダイレクト（Multi Draw Indirect: MDI）使用時に呼び出されます。`write_batch_indirect_parameters_metadata` 関数を通じて、GPU側で計算されるインスタンス数やメッシュインデックスを含む間接描画パラメータメタデータ（`IndirectParametersMetadata`）を`UntypedPhaseIndirectParametersBuffers`に書き込みます。

### 3.5 ジェネリクスと定数ジェネリクス（Const Generics）の役割
* **`SortedRenderPhasePlugin::<Stencil3d, MeshPipeline>::new(...)`**:
  * 第一型引数 `Stencil3d`: ソート管理されるカスタムフェーズアイテム型。
  * 第二型引数 `MeshPipeline`: キャッシュ管理の基準となるパイプラインリソース型。
* **`SetMeshViewBindGroup<0>` / `SetMeshViewEmptyBindGroup<1>` / `SetMeshBindGroup<2>`**:
  型引数として定数ジェネリクス `const N: usize` （`0`, `1`, `2`）を受け取ります。これにより、シェーダーコード内の `@group(0)`、`@group(1)`、`@group(2)` に対応するバインドグループ番号をコンパイル時に型安全に指定しています。

---

## 4. 実行ライフサイクルとレンダリングフローのシーケンス

レンダーアプリ内における各システム関数の実行順序と、メインワールド・レンダーワールド間の相互作用を示す実行フローです。

```
[メインワールド (Main World)]                     [レンダーワールド (Render World)]
   │                                                    │
   ├── (ExtractSchedule) ───────────────────────────────┤
   │   (DrawStencil, Camera3d等の抽出)                  ├── extract_camera_phases
   │                                                    │   (RetainedViewEntityごとにフェーズバッファ初期化)
[RenderApp Startup]                                     │
   └── init_stencil_pipeline                            │
       (StencilPipelineリソースの挿入)                  │
                                                        ├── RenderSystems::QueueMeshes
[Render Schedule]                                       │   └── queue_custom_meshes
   │                                                    │       (DirtySpecializations検証、パイプライン特殊化、
   │                                                    │        Stencil3dをフェーズに追加)
   ├── RenderSystems::PrepareResources ─────────────────┤
   │   └── batch_and_prepare_sorted_render_phase       │
   │       (GetBatchData/GetFullBatchData経由のバッファ準備)├── RenderSystems::PhaseSort
   │                                                    │   └── sort_phase_system<Stencil3d>
   │                                                    │       (FloatOrd距離ソート)
   └── Core3d (MainPass) ───────────────────────────────┘
       └── custom_draw_system
           ├── ctx.begin_tracked_render_pass("stencil pass")
           └── stencil_phase.render(&mut render_pass, world, view_entity)
               └── DrawMesh3dStencil
                   ├── SetItemPipeline (パイプライン設定)
                   ├── SetMeshViewBindGroup<0> (Viewバインド)
                   ├── SetMeshViewEmptyBindGroup<1> (Emptyバインド)
                   ├── SetMeshBindGroup<2> (Meshバインド)
                   └── DrawMesh (pass.draw_indexed / pass.draw)
```

1. **`extract_camera_phases` (`ExtractSchedule`)**: メインワールドの`Camera3d`を走査し、`RetainedViewEntity`を用いて`ViewSortedRenderPhases<Stencil3d>`の各ビュー用フェーズを準備します。生存していない古いビューエンティティはここで自動除去されます。
2. **`queue_custom_meshes` (`RenderSystems::QueueMeshes`)**: `DirtySpecializations`を利用して変更のあった描画対象を効率的にリストアップします。`DrawStencil`マーカーを持つ可視メッシュに対して`pipelines.specialize()`を実行し、パイプラインIDを取得して`Stencil3d`アイテムをフェーズに登録します。アセット未ロードの場合は`PendingCustomMeshQueues`に登録して次フレームへ持ち越します。
3. **`sort_phase_system::<Stencil3d>` (`RenderSystems::PhaseSort`)**: 各`Stencil3d`の`distance`（`FloatOrd`）に基づき、フェーズ内の描画順序を昇順にソートします。
4. **`batch_and_prepare_sorted_render_phase` (`RenderSystems::PrepareResources`)**: `GetBatchData` / `GetFullBatchData`を通じて、各メッシュの変換行列や間接描画用パラメータをGPUのVRAMバッファへ転送します。
5. **`custom_draw_system` (`Core3dSystems::MainPass`)**: `main_opaque_pass_3d`の直後に配置されます。`RenderContext`から`begin_tracked_render_pass`を呼び出してレンダーパスを開始し、`stencil_phase.render()`を実行することで、タプル描画コマンド`DrawMesh3dStencil`群をwgpuコマンドバッファへ変換・発行します。

---

## 6. WESL / WGSL シェーダーのインポート・事前処理構造

`assets/shaders/custom_stencil.wesl`は、BevyのシェーダープリプロセッサおよびWESLインポート機構をフル活用しています。

```wesl
import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip
};
```

* **WESLインポート機能**: `bevy_pbr`プラグインが登録しているシェーダーモジュールパスから、ワールド座標計算用関数（`mesh_functions`）やビュー・クリップ空間変換用関数（`position_world_to_clip`）を直接インポートします。
* **条件付きコンパイル（`@if` プリプロセッサ）**:
  ```wesl
  @if(VERTEX_POSITIONS_COMPRESSED) {
      let mesh_metadata = bevy_pbr::render::mesh_functions::get_metadata(vertex.instance_index);
      let vertex_position = bevy_render::utils::decompress_vertex_position(
          vertex.compressed_position, 
          mesh_metadata.aabb_center, 
          mesh_metadata.aabb_half_extents
      );
  }
  ```
  `SpecializedMeshPipeline::specialize` で追加された `VERTEX_POSITIONS_COMPRESSED` 定義に基づき、メッシュの位置属性が圧縮されている場合は自動的にAABB中心座標とハーフサイズを用いて展開処理（`decompress_vertex_position`）を差し込みます。
* **インスタンスインデックス (`vertex.instance_index`)**:
  `@builtin(instance_index)`を通じて渡されるインスタンスIDは、GPUバッチ処理およびマルチドローインダイレクトにおいて正確なモデル変換行列（`get_world_from_local`）を取得するために必須となるパラメータです。

---

## 7. アーキテクチャ設計パターンの比較（Sorted Phase vs Binned Phase vs Material API）

独自の描画処理を組み込む際、Bevyでは目的とパフォーマンス要件に応じて主に以下の3つのアプローチから選択します。

1. **`Material` / `ExtendedMaterial` トレイト（ハイレベルAPI）**:
   * **概要**: 既存のPBRパスや2Dパスに独自のシェーダーやマテリアルパラメータを追加する最も簡単な方法。
   * **用途**: マテリアル表現の拡張、カスタムシェーディング。パスの実行タイミング自体を変更する必要がない場合。
2. **`ViewSortedRenderPhases` + `SortedPhaseItem`（ミドルレベルAPI — 本サンプルのアプローチ）**:
   * **概要**: 独自の描画パスを新設し、ビューごとにアイテムを距離等でソートして描画する。
   * **用途**: 半透明描画、ステンシルマスク描画、アウトライン描画など、描画順序の厳密な制御が必要な特殊パス。
3. **`ViewBinnedRenderPhases` + `BinnedPhaseItem` / Render Graph Node（ローレベル・超高倍率バッチングAPI）**:
   * **概要**: 同種メッシュとマテリアルをビン（Bin）単位で集約し、GPUバッチングやMulti Draw Indirect（MDI）を最大限に活用する。
   * **用途**: 大量の不透明オブジェクトを描画する場合や、最速のGPUスループットを追及する場合。

本サンプル`custom-render-phase`は**アプローチ2（`ViewSortedRenderPhases`）**を採用しており、独自の描画パスの追加、パイプラインの特殊化、フェーズアイテムのソート、レンダーコマンドのタプル合成という、Bevyのレンダーフェーズ構築の基本パターンを網羅した極めて実用的な実装モデルとなっています。

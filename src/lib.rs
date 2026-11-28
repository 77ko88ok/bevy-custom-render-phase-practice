pub use std::ops::Range;
pub use std::f32::consts::FRAC_PI_2;

// Bevy のビューポート (Viewport) 定義。カメラの描画領域（スクリーン上の矩形領域）を制御します。
pub use bevy::camera::Viewport;

// 3D 空間における透明オブジェクトのソート情報 (距離順などの並び替えに必要なデータ)
pub use bevy::core_pipeline::core_3d::TransparentSortingInfo3d;

// メッシュ属性の圧縮フラグおよび圧縮引数
pub use bevy::mesh::{MeshAttributeCompressionFlags, MeshCompressionArgs};

// PBR (Physical Based Rendering) 関連のモジュール・システム
pub use bevy::pbr::{self, MeshPipelineSystems, SetMeshViewEmptyBindGroup, ViewKeyCache};

pub use bevy::{
    // カメラのメインパス解像度オーバーライド設定
    camera::MainPassResolutionOverride,
    // 3D メイン不透明パス (Main Opaque Pass) およびスケジュール・システムセット
    core_pipeline::{core_3d::main_opaque_pass_3d, schedule::Core3d, Core3dSystems},
    ecs::{
        // Entity のハッシュ化構造体
        entity::EntityHash,
        // ECS システムパラメータのライフタイム非依存参照およびシステムパラメータ項目
        system::{lifetimeless::SRes, SystemParamItem},
    },
    // 浮動小数点数を全順序 (Total Order) で比較・ソートするためのラッパー
    math::FloatOrd,
    // メッシュの頂点バッファレイアウトへの参照型
    mesh::MeshVertexBufferLayoutRef,
    pbr::{
        // メッシュ描画用のレンダリングコマンド、一様バッファ (Uniform)、パイプラインキー
        DrawMesh, MeshInputUniform, MeshPipeline, MeshPipelineKey, MeshPipelineViewLayoutKey,
        MeshUniform, RenderMeshInstances, SetMeshBindGroup, SetMeshViewBindGroup,
    },
    // Bevy のプラットフォーム共通 HashSet
    platform::collections::HashSet,
    // Bevy の主要機能・型を一括インポートするプレリュード
    prelude::*,
    render::{
        // バッチ処理および GPU 前処理関連
        batching::{
            gpu_preprocessing::{
                batch_and_prepare_sorted_render_phase, BatchedInstanceBuffers,
                IndirectParametersMetadata, UntypedPhaseIndirectParametersBuffers,
            },
            GetBatchData, GetFullBatchData,
        },
        // カメラおよび特殊化 (Specialization) の状態管理
        camera::{DirtySpecializations, ExtractedCamera, PendingQueues},
        // メインワールドからレンダーワールドへコンポーネントを抽出 (Extract) するプラグイン
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        // メッシュアロケータおよびレンダーメッシュ
        mesh::{allocator::MeshAllocator, RenderMesh},
        // レンダリング用アセットの保持リソース
        render_asset::RenderAssets,
        // レンダーフェーズ (Render Phase) 構築用の各種トレイトおよび構造体
        render_phase::{
            sort_phase_system, AddRenderCommand, CachedRenderPipelinePhaseItem, DrawFunctionId,
            DrawFunctions, PhaseItem, PhaseItemExtraIndex, SetItemPipeline, SortedPhaseItem,
            SortedRenderPhasePlugin, ViewSortedRenderPhases,
        },
        // WGPU/WebGPU レンダリングリソース (パイプライン、シェーダー、パス設定など)
        render_resource::{
            CachedRenderPipelineId, ColorTargetState, ColorWrites, Face, FragmentState,
            PipelineCache, PrimitiveState, RenderPassDescriptor, RenderPipelineDescriptor,
            SpecializedMeshPipeline, SpecializedMeshPipelineError, SpecializedMeshPipelines,
            VertexState,
        },
        // レンダリングコンテキストおよびビュークエリ
        renderer::{RenderContext, ViewQuery},
        // メインエンティティとレンダーワールド間でのエンティティ同期
        sync_world::{MainEntity, MainEntityHashSet},
        // 抽出されたビュー情報およびレンダリング対象の可視エンティティ
        view::{ExtractedView, RenderVisibleEntities, RetainedViewEntity, ViewTarget},
        // レンダリングサブアプリ (RenderApp) およびスケジュール
        Extract, Render, RenderApp, RenderDebugFlags, RenderStartup, RenderSystems,
    },
};

pub use indexmap::IndexMap;
pub use nonmax::NonMaxU32;

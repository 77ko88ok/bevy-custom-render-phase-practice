//! 頂点位置データを使用してメッシュのステンシルを正しい位置に出力するシェーダー (WESL 規格)
//! [翻訳/解説]: 頂点位置データを使用して正しい位置にステンシルを出力する方法を示すシェーダー
//! Bevy 0.20 では Naga 油処理言語拡張に代わり WESL (WebGPU Extended Shader Language) が正式採用されています。

// bevy_pbr モジュールから必要な関数・変換関数をインポート
// [翻訳/解説]: まず bevy_pbr から必要なものをすべてインポートします。
//               2D シェーダーの場合も非常に似ていますが、bevy_sprite_render からインポートします。
import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip
};

/// 頂点シェーダーの入力構造体
struct Vertex {
    // インスタンスバッチ処理および GPU 前処理で使用される組み込みインデックス
    // 組み込み変数 (@builtin) のため頂点レイアウトでの定義は不要です
    // [翻訳/解説]: バッチ処理や GPU 前処理を使用する場合に必要となります。組み込み変数のため頂点レイアウトでの定義は不要です。
    @builtin(instance_index) instance_index: u32,

    // 頂点属性レイアウトで location(0) に設定した頂点位置データ
    // [翻訳/解説]: 頂点レイアウトで定義した通り、位置データは location(0) に配置されます。
    @if(VERTEX_POSITIONS_COMPRESSED)
    @location(0) compressed_position: vec4<f32>,
    @else
    @location(0) position: vec3<f32>,
};

/// 頂点シェーダーの出力であり、フラグメントシェーダーの入力となる構造体
// [翻訳/解説]: これは頂点シェーダーの出力であり、フラグメントシェーダーの入力としても使用します。
struct VertexOutput {
    // クリップ空間上の位置 (@builtin(position))
    @builtin(position) clip_position: vec4<f32>,
    // ワールド空間上の位置
    @location(0) world_position: vec4<f32>,
};

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;

    // vertex.instance_index を元にローカルからワールド空間への変換行列を取得します
    // [翻訳/解説]: これは Bevy がワールド位置を計算する方法です。
    //               vertex.instance_index は非常に重要です。特にバッチ処理や GPU 前処理を使用する場合に必須です。
    var world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);

@if(VERTEX_POSITIONS_COMPRESSED) {
    // 頂点位置が圧縮されている場合、メッシュのメタデータを用いて解凍 (Decompress) 処理を行います
    let mesh_metadata = bevy_pbr::render::mesh_functions::get_metadata(vertex.instance_index);
    let vertex_position = bevy_render::utils::decompress_vertex_position(
        vertex.compressed_position,
        mesh_metadata.aabb_center,
        mesh_metadata.aabb_half_extents
    );
}
@else {
    // 圧縮されていない場合、そのままの頂点位置を使用
    let vertex_position = vertex.position;
}

    // ローカル座標からワールド座標へ変換
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex_position, 1.0));
    // ワールド座標からクリップ空間座標へ変換
    out.clip_position = position_world_to_clip(out.world_position.xyz);
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // メッシュのステンシル領域を表す赤色 (RGBA: 1.0, 0.0, 0.0, 1.0) を出力
    // [翻訳/解説]: メッシュのステンシルを表す赤色を出力します
    return vec4(1.0, 0.0, 0.0, 1.0);
}

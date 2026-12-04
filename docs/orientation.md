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


---

### 詳細な解説

#### 1. `@builtin(...)` の仕組み
WGSL/WESL では、GPU パイプラインの固定機能（ラスタライザなど）とシェーダーの間で特別な役割を持つデータをやり取りする際に、`@builtin(組み込み名)` という属性を付与します。

* **`@builtin(position)` の役割**:
  頂点シェーダーの出力構造体（`VertexOutput`）のフィールドに付けることで、**「この変数の値がクリップ空間上の頂点位置座標である」**ことを GPU に伝えます。GPU はこの出力値をもとにポリゴンの描画領域を計算（ラスタライズ）します。

* **変数の命名の自由度**:
  * **`position`（括弧の中身）**: 規格で決められたキーワードのため変更できません。
  * **`clip_position`（変数名）**: 開発者が自由に命名できる変数名です（例えば `pos` や `output_clip_pos` などに変更しても動作します）。

#### 2. `struct Vertex` の `position` との違い
コード内に出てくる 2 つの `position` は役割が全く異なります。

| 場所 | コード | 種類 / 役割 |
| :--- | :--- | :--- |
| `struct Vertex` | `@location(0) position: vec3<f32>` | **頂点バッファ入力データ**<br>メッシュモデル自体が持つローカル空間上の頂点位置（`@location(0)`）。 |
| `struct VertexOutput` | `@builtin(position) clip_position: vec4<f32>` | **GPU 組み込み出力**<br>頂点シェーダーで座標変換を掛けた後のクリップ空間上の座標（`@builtin(position)`）。 |

#### 3. 他の `@builtin` の例
同じコード内にある `struct Vertex` の以下も同様の組み込み属性です。

```wgsl
@builtin(instance_index) instance_index: u32,
```

ここでの `instance_index` も変数名ではなく、**「現在描画しているインスタンスのインデックス番号」**を GPU から受け取るための組み込みキーワードです。

---

<!--
HLDocS:LLM-MANAGED
doc_id: doc-20261130-103000Z-7K2M
lang: ja-JP
canonical_title: Reference Viewer 要件定義
document_type: spec
canonical_document: true
transport: [true_out]
-->

SansaCloth > docs > ja-JP > draft > specification > Reference Viewer 要件定義

# Reference Viewer 要件定義

## 1. Purpose（存在理由）

Reference Viewer はゲームエンジン外で Reference Solver の形状、段階別結果、数値および異常を観察・比較し、再現可能な検証を支援する独立ツールとする。

## 2. Non-goals（対象外）

物理時間積分、製品 Runtime の品質制御、Solver ロジックの代替、具体的な実装構造およびテスト手順は本書の対象外とする。

## 3. 定義・制約

- 現行 Reference の入力は順序付き単一 Strip とする。任意 mesh topology は現行対応範囲外とする。
- 座標は X 右、Y 上、Z 前、長さは m とする。
- Reference 呼出し自体は stateless であり、Viewer の状態管理と区別する。
- 観測段階は Initial、Support、Bridge、GravityResponse、ConformityResponse、CollisionResponse、Final とする。
- Runtime Simulation LOD を Reference Solver に適用しない。

## 4. 機能要件

### RV-01-01

- LiveはRust Solver直接実行、Snapshotは保存結果閲覧。共通表示・段階切替・将来のエンジン比較。物理時間発展ではない。

### RV-01-02

- 入力変更後debounce自動再計算、Run即時実行、中間要求抑制、古い結果による上書き禁止。Reset初期状態から再計算。Snapshot再計算なし。

### RV-01-03

- Independent既定、毎回初期状態。Continuousは前回状態を引き継ぐ準静的反復。状態引継ぎ条件は設計時に現行仕様確認。

### RV-01-04

- Run/Pause/Step/Run N Steps/Reset/Interval。描画FPSと計算分離、同一入力・ステップでFPS非依存。Intervalは観察速度で物理時間刻みではない。

### RV-01-05

- 既定は有界履歴、全履歴は逐次ファイル保存可能、無制限メモリ禁止。Step、入力、前状態、中間段階、最終結果、異常を記録。履歴閲覧はSolver状態を変更しない。比較・Snapshot出力。

### RV-01-06

- 過去状態から明示的に分岐再開、元履歴保持、分岐元・入力変更記録、分岐比較。必要状態がある場合のみ再開。Viewer責務。容量制限は後続設計。

### RV-01-07

- 手動変更と再現可能なシナリオを共通入力変更機構で扱う。Step基準、FPS非依存、保存再利用、手動変更記録。Body位置姿勢形状、Cloth初期位置形状CP、Anchor位置状態、重力、対応Solverパラメータ。未対応はReference拡張に合わせる。エンジンアニメーションではない。

### RV-01-08

- 異常種別ごと継続/自動停止設定、NaN/Infは必ず停止。Solver結果を変更しない。数値異常、Body貫通、異常伸縮、面反転、自己交差、Anchor異常、過大Step変位、接続異常を対象候補とし現行Stripで可能なものから対応。強調表示、Step/段階/CP記録、閾値設定、致命的異常以外個別無効化可。未対応をPASS扱いしない。検出アルゴリズム・閾値未確定。

### RV-01-09

- 検出対象段階を項目別設定。段階ごと意味を区別（衝突処理前の貫通と最終貫通）。当初はSolver完了後に中間debug結果検査、必要時次Step停止、異常段階表示。内部割込みは当初不要。

### RV-01-10

- 3Dと2D断面の切替・同時表示、同一データ・選択連動。カメラ・縮尺はSolver非依存、断面位置方向調整。実データと補間形状区別、破綻を隠す平滑化禁止。Body Surface/Cloth Strip先行、全衣服はSolver拡張後。ワイヤー、CP、Anchor/Contact、法線、重力、初期重ね、段階比較、異常、距離位置表示。

### RV-01-11

- 比較対象の交互切替を主、重ね表示を副、通常単一表示。比較対象による画面分割なし。3D/2D同期切替、カメラ・ズーム・断面・対応CP選択・表示設定保持。姿勢差があればBodyも切替。キーとUI、対象ラベル、再計算なし、数値差分、重ね区別。初期/最終、段階、Step、分岐、Live/Snapshot、将来エンジン比較。対応しないCPの数値比較強制なし。

### RV-01-12

- 既存Fixtureと外部ファイル、既存Fixture再利用、UI変更・別保存、元データ上書きなし。不正/未対応明示、自動テストと共有。解析BodyとStrip先行、任意3D入力後続。形式は設計時確認。

### RV-01-13

- Snapshot、報告、再現テストデータ、スクリーンショット、履歴、数値出力を個別選択。初期入力、変更履歴、異常前状態、異常結果、検出設定、Solver版を記録。Viewerなしで再現可能、異常結果を正解扱いしない。既存交換形式再利用。JSON/Markdown/PNG/CSVは候補のみ。

### RV-01-14

- 定義済みケースとパラメータ範囲・刻み組合せ一括実行。事前件数、既定描画省略、進捗・異常数、Pause/Cancel、異常一覧閲覧・再現出力。Independent/Continuous対応、UI非依存、将来CLI/CI。単体テスト代替ではない。並列・資源制限は設計時。

### RV-01-15

- CP数値、集計、履歴グラフ。座標、初期/前回変位、符号付き距離、隣接距離、伸縮比、法線、異常数、処理時間。横軸Step（物理時間でない）、選択連動、比較差分。非表示時表示専用集計・描画停止、必要な異常検出・履歴継続。丸めは表示のみ、処理時間は再現性判定外。

### RV-01-16

- Workspace保存復元（条件、モード、Interval、シナリオ、異常設定、現在Step/状態、履歴/分岐、比較、カメラ/縮尺/断面/表示/選択）。Fixture/Scenario/Snapshot/History/Workspace参照/Application Settingsを分離。複数Workspace、自動再開なし、Solverなし閲覧可、大容量履歴重複回避、参照欠落・版不一致明示、再開不可でも閲覧可。名称形式未確定。

### RV-01-17

- クロスプラットフォーム設計、Windows初期保証、Linux/macOS将来候補、Android/iOS/Web当初対象外。Rust直接利用、ゲームエンジン不要、UI/描画/検証分離、OS非依存ファイル、OS依存最小、GPU描画によるSolver変更なし、将来headless。ライブラリ未選定。

### RV-01-18

- Solver接続、検証データ、実行、履歴、異常、表示変換、描画、数値、UI、Workspaceの論理責務分離。別crate強制なし、必要時拡張、先行プラグイン・動的ロードなし。Solverロジック重複なし、段階/検出器/Body/Cloth拡張、未対応明示、将来エンジン比較。具体構造は後続設計。

### RV-01-19

- Phase 1 既存Fixture・Solver接続・3D/2D断面・段階切替。Phase 2 入力変更・Independent/Continuous・実行制御。Phase 3 履歴・異常・数値・比較。Phase 4 分岐・シナリオ・Snapshot・再現出力。Phase 5 一括実行・Workspace・外部検証データ。各Phaseで設計、テスト仕様、テスト実装、機能実装、検証。各段階で利用可能、先行実装最小、Solver問題調査修正優先、要件削除なし。Phase 1で形状妥当性確認可能にする。

## 5. 関連仕様

- [Reference Surface Solver](./reference-surface-solver.md)
- [Validation Fixtures](./validation-fixtures.md)
- [Runtime Simulation LOD](./runtime-simulation-lod.md)

---

SansaCloth > docs > ja-JP > draft > specification > Reference Viewer 要件定義

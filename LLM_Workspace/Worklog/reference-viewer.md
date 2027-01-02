# SansaCloth Worklog

現在工程: RV-04-04-E（カメラ・座標変換UT-053～058先行作成済み、断面座標UTへ）
基準コミット: 8cba4a33f9cb632528bfb5fe075fc5b73f77e782 (develop)
本記録は作業状態の正本であり、正式な要件仕様書ではない。

## 完了・中断
- GSR-007L: 36ケース324点 PASS。
- GSR-008: Godot独立Solver検証完了。回帰6/6、36ケース324点、最大位置誤差7.50856e-9 m、不一致0。コミット8cba4a3。
- GSR-009A共通設計はControl Point配置方針確定後に中断。Reference Viewerを優先する利用者決定。
- 共通設計確定事項: Body Query Surfaceは描画メッシュ、専用メッシュ、SDF、解析面等を許容し共通問い合わせ意味論を維持。描画・論理・Solver topologyを分離。Cloth mappingはauthoring/runtime生成・保存再利用、必要時のみ再生成。論理接続は自動判定を基本、明示定義・修正優先、曖昧な接続は確定分のみ使用。近接のみで結合しない。Topology変更通知主体、自動検知任意、毎フレーム全比較なし。移行可能な状態を保持し不可能部分のみ初期化、部分移行が安全でない場合全初期化。CP配置は描画頂点、独立均等、形状・拘束適応を許容、全方式の実装強制なし。既存GSR-008アダプタは維持。Godot固定Topologyから任意Topologyへ段階化、MeshInstance3DとGLB/glTF対応、ArrayMesh再構築先行・バッファ更新後続。Referenceは本番依存必須ではない。
- GSR-009A再開時はSurface Mapping以降の共通設計を継続。

## Reference Viewer確定要件
- RV-01-01 C: LiveはRust Solver直接実行、Snapshotは保存結果閲覧。共通表示・段階切替・将来のエンジン比較。物理時間発展ではない。
- RV-01-02 C: 入力変更後debounce自動再計算、Run即時実行、中間要求抑制、古い結果による上書き禁止。Reset初期状態から再計算。Snapshot再計算なし。
- RV-01-03 C: Independent既定、毎回初期状態。Continuousは前回状態を引き継ぐ準静的反復。状態引継ぎ条件は設計時に現行仕様確認。
- RV-01-04 C: Run/Pause/Step/Run N Steps/Reset/Interval。描画FPSと計算分離、同一入力・ステップでFPS非依存。Intervalは観察速度で物理時間刻みではない。
- RV-01-05 D: 既定は有界履歴、全履歴は逐次ファイル保存可能、無制限メモリ禁止。Step、入力、前状態、中間段階、最終結果、異常を記録。履歴閲覧はSolver状態を変更しない。比較・Snapshot出力。
- RV-01-06 C: 過去状態から明示的に分岐再開、元履歴保持、分岐元・入力変更記録、分岐比較。必要状態がある場合のみ再開。Viewer責務。容量制限は後続設計。
- RV-01-07 C: 手動変更と再現可能なシナリオを共通入力変更機構で扱う。Step基準、FPS非依存、保存再利用、手動変更記録。Body位置姿勢形状、Cloth初期位置形状CP、Anchor位置状態、重力、対応Solverパラメータ。未対応はReference拡張に合わせる。エンジンアニメーションではない。
- RV-01-08 C: 異常種別ごと継続/自動停止設定、NaN/Infは必ず停止。Solver結果を変更しない。数値異常、Body貫通、異常伸縮、面反転、自己交差、Anchor異常、過大Step変位、接続異常を対象候補とし現行Stripで可能なものから対応。強調表示、Step/段階/CP記録、閾値設定、致命的異常以外個別無効化可。未対応をPASS扱いしない。検出アルゴリズム・閾値未確定。
- RV-01-09 C: 検出対象段階を項目別設定。段階ごと意味を区別（衝突処理前の貫通と最終貫通）。当初はSolver完了後に中間debug結果検査、必要時次Step停止、異常段階表示。内部割込みは当初不要。
- RV-01-10 C: 3Dと2D断面の切替・同時表示、同一データ・選択連動。カメラ・縮尺はSolver非依存、断面位置方向調整。実データと補間形状区別、破綻を隠す平滑化禁止。Body Surface/Cloth Strip先行、全衣服はSolver拡張後。ワイヤー、CP、Anchor/Contact、法線、重力、初期重ね、段階比較、異常、距離位置表示。
- RV-01-11 修正案承認: 比較対象の交互切替を主、重ね表示を副、通常単一表示。比較対象による画面分割なし。3D/2D同期切替、カメラ・ズーム・断面・対応CP選択・表示設定保持。姿勢差があればBodyも切替。キーとUI、対象ラベル、再計算なし、数値差分、重ね区別。初期/最終、段階、Step、分岐、Live/Snapshot、将来エンジン比較。対応しないCPの数値比較強制なし。
- RV-01-12 C: 既存Fixtureと外部ファイル、既存Fixture再利用、UI変更・別保存、元データ上書きなし。不正/未対応明示、自動テストと共有。解析BodyとStrip先行、任意3D入力後続。形式は設計時確認。
- RV-01-13 C: Snapshot、報告、再現テストデータ、スクリーンショット、履歴、数値出力を個別選択。初期入力、変更履歴、異常前状態、異常結果、検出設定、Solver版を記録。Viewerなしで再現可能、異常結果を正解扱いしない。既存交換形式再利用。JSON/Markdown/PNG/CSVは候補のみ。
- RV-01-14 C: 定義済みケースとパラメータ範囲・刻み組合せ一括実行。事前件数、既定描画省略、進捗・異常数、Pause/Cancel、異常一覧閲覧・再現出力。Independent/Continuous対応、UI非依存、将来CLI/CI。単体テスト代替ではない。並列・資源制限は設計時。
- RV-01-15 C: CP数値、集計、履歴グラフ。座標、初期/前回変位、符号付き距離、隣接距離、伸縮比、法線、異常数、処理時間。横軸Step（物理時間でない）、選択連動、比較差分。非表示時表示専用集計・描画停止、必要な異常検出・履歴継続。丸めは表示のみ、処理時間は再現性判定外。
- RV-01-16 C: Workspace保存復元（条件、モード、Interval、シナリオ、異常設定、現在Step/状態、履歴/分岐、比較、カメラ/縮尺/断面/表示/選択）。Fixture/Scenario/Snapshot/History/Workspace参照/Application Settingsを分離。複数Workspace、自動再開なし、Solverなし閲覧可、大容量履歴重複回避、参照欠落・版不一致明示、再開不可でも閲覧可。名称形式未確定。
- RV-01-17 C: クロスプラットフォーム設計、Windows初期保証、Linux/macOS将来候補、Android/iOS/Web当初対象外。Rust直接利用、ゲームエンジン不要、UI/描画/検証分離、OS非依存ファイル、OS依存最小、GPU描画によるSolver変更なし、将来headless。ライブラリ未選定。
- RV-01-18 C: Solver接続、検証データ、実行、履歴、異常、表示変換、描画、数値、UI、Workspaceの論理責務分離。別crate強制なし、必要時拡張、先行プラグイン・動的ロードなし。Solverロジック重複なし、段階/検出器/Body/Cloth拡張、未対応明示、将来エンジン比較。具体構造は後続設計。
- RV-01-19 B: Phase 1 既存Fixture・Solver接続・3D/2D断面・段階切替。Phase 2 入力変更・Independent/Continuous・実行制御。Phase 3 履歴・異常・数値・比較。Phase 4 分岐・シナリオ・Snapshot・再現出力。Phase 5 一括実行・Workspace・外部検証データ。各Phaseで設計、テスト仕様、テスト実装、機能実装、検証。各段階で利用可能、先行実装最小、Solver問題調査修正優先、要件削除なし。Phase 1で形状妥当性確認可能にする。

## 現行Reference制約
reference/crates/sansacloth-reference/src/lib.rs の solve_with_debug は初期、support、bridge、gravity、conformity、collision、最終結果を提供。現行入力は順序付き単一Strip。任意2D mesh topologyや物理時間積分はない。表示用補間を実際のSolver結果と混同しない。Reference呼出し自体はstateless。座標X右/Y上/Z前、m。既存仕様 reference-surface-solver.md、validation-fixtures.md、runtime-simulation-lod.md を最新取得して設計する。

## 次工程
RV-01-20: 完了。19要件再確認不要。RV-02はPhase 1設計、RV-03テスト仕様、RV-04テスト実装、RV-05以降機能実装・検証。Rust+egui+three-d等は候補で未決定。crate名も未確定。

## HLDocS停滞（過去の記録）
mayusaki3/HLDocS main 9a2d40c9e000ad3551da2800324bcd571216ddee、VERSION 0.6.1-preview。v0.6.1参照は404。共通14ファイルの取得とcanonical_title確認済みだが、本文一括出力が切り詰められ、正式成立判定未完了。spec仕様・テンプレート・生成プロンプト取得済み。共通ドキュメント生成プロンプト_new.md はmeta/prompt専用でapply/specには不適用。適用可能なプロンプトを実際のツリーから探す。存在を推測しない。必要規約を個別・範囲指定で取得し、取得確認だけで終了しない。既存同階層文書の階層リンクを参照。正式要件定義書は未作成。Worklogは今回の利用者承認による作業記録保存であり、HLDocS正式spec適合を宣言しない。

## RV-01-20 完了記録（2026-11-30）
- 利用者承認B案により今回のみ生成プロンプト成立条件を例外扱いとした。HLDocS 0.6.1-preview の spec生成プロンプトは必須範囲マーカー・Phase定義等が不足。HLDocS自体は変更していない。完全適合は未認定。
- 関連仕様3件をdevelopから取得済み。既存同階層の階層表記を踏襲したが、目次リンクの整備および厳密なHLDocS構造検証は未完了。
- [Reference Viewer 要件定義](../../docs/ja-JP/draft/specification/reference-viewer-requirements.md) を登録。コミット d39e15509ad81b2bd87ba03a8c1aad39dce720bb。
- 登録後再取得し、確定19項目のIDと本文の一致を確認した。要件の再決定なし。
- RV-02 Phase 1設計へ移行。ライブラリ・crate名・具体的な設計は未決定。GSR-009Aは中断維持。

## RV-02-01 確定（2026-12-04）
- 利用者承認B案: reference/crates/sansacloth-reference-viewer を既存Cargo Workspace内の独立crateとして配置する。
- 既存SolverにGUI・描画依存を追加せず、Solverロジックを複製しない。Viewer内で責務をモジュール分離し、UI・描画なしの検証実行を可能にする。必要時のみcrate分割し、先行プラグイン機構は設けない。
- 現段階は設計のみ。次はRV-02-02 GUI・描画ライブラリ選定。

## RV-02-02 確定（2026-12-04）
- 利用者承認A案: eframe/egui、three-dによる3D描画、egui Painterによる2D断面描画。既存glamを幾何演算に使用し、将来の永続化はserde/serde_jsonを利用する方針。
- Solver結果はf64で保持し、GPU用単精度変換は表示層のみ。断面幾何計算と描画を分離し、非表示時の表示専用処理を停止する。描画固有型を共通検証境界に持ち込まない。
- バージョン、GLコンテキスト統合、Windowsビルド・描画動作は未検証。次はRV-02-03 描画統合方式の設計・互換性確認。

## RV-02-03 確定（2026-12-05）
- 利用者承認C案: three-dによるGPUテクスチャ描画と必要時更新。eguiで保持テクスチャを表示し、通常表示でCPUへの画像転送を行わない。
- Solver結果、Stage、カメラ、表示設定、選択、描画領域サイズ等の変更時に再描画。非表示時は表示専用処理を停止し、再表示時に最新状態を反映。Solver実行と描画更新を分離する。
- OpenGLコンテキスト共有、glow互換性、テクスチャ登録、Windows動作は未検証。次はRV-02-04 共通表示データとStage対応の設計。

## RV-02-04 確定（2026-12-06）
- 利用者承認C案: Solver入力・Body・全Stage結果を変更不可のf64原本として保持し、共通表示状態から3D/2D派生データを必要時生成する。非表示側の表示専用処理は停止する。
- Stage・CP選択は共通、カメラは3D固有、断面位置方向は断面設定。GPU境界のみf32変換。表示操作でSolver再実行しない。補間と実測データ、未取得値を区別する。
- SupportはInitial位置と支持判定を参照する。中間Stageに存在しない法線・離隔等をゼロやFinalで補完しない。
- 次はRV-02-05 2D断面の幾何表現。具体型・キャッシュ・描画互換性は未確定。

## RV-02-05 確定（2026-12-06）
- 利用者承認C案: Section（幾何学的断面）、Projection（正射影）、Combined（両者を区別して同時表示）を設ける。
- 断面平面の位置・方向を変更可能とし3D表示と共有する。幾何計算f64、単位m、縦横縮尺原則同一。既存FixtureとStrip接続を使用し、補間・投影・交点・実CPを区別する。投影を接触・貫通判定に使用しない。表示変更でSolverを再実行しない。
- 交差アルゴリズム、許容誤差、既定モードは未確定。次はRV-02-06 断面生成方式。

## RV-02-06 確定（2026-12-08）
- 利用者承認C案: Body解析形状と三角形メッシュの両方の断面生成をPhase 1で対応し、生成元を区別する。必要時のみ両方式を生成・比較する。Cloth Stripは線分と平面の交差。f64、平滑化なし。任意外部メッシュ入力・SDFは後続拡張。
- 解析面の数値近似と厳密解を区別する。交差計算詳細、許容誤差、サンプリング解像度は未確定。
- 次はRV-02-07 Fixture入力と既存検証ケースの再利用方式。

## RV-02-07 確定（2026-12-10）
- 利用者承認C案: 既存Fixture生成機構を直接再利用し、Viewer専用ケース定義を重複させない。不足する共通生成APIは既存crate側で整備する。既存JSON交換形式は変更しない。
- 複数Stripは既存ID・順序に従って個別にSolverへ渡す。Strip間接続・面形状を勝手に生成しない。Solver固有設定の重複定義を避ける。
- 既存回帰テストの入力生成・Solver設定を確認して共通化範囲を決定する。次はRV-02-08 共通入力生成の責務分界。

## RV-02-08 確定（2026-12-11）
- 利用者承認B案: Reference固有入力変換とSolver固有設定はsansacloth-referenceに配置し、自動テストとViewerで共用する。FixtureはSolver固有アルゴリズムに依存させない。新規共通crateは追加しない。既存交換形式を維持する。
- 現行Cargo.tomlでreferenceはcoreとfixtureに依存、fixtureはcoreに依存することを確認。具体API・回帰テストとの共通化範囲は未確定。次はRV-02-09 共通入力API詳細設計。

## RV-02-09 確定（2026-12-16）
- 利用者承認B案: 既存Scenario/Gravity/ConformityからFixture、Body解析形状・姿勢・メッシュ、SurfaceQuery、Solver設定、Strip入力群、Case ID・CP識別情報を生成する。Solver実行・結果集約は呼出側。solve_with_debugは変更しない。
- 基本Fixtureは7 Strip×21 CP。Stable ID対応を保持し、Strip間補正・接続生成なし。入力不正・未対応条件は実行前に検出し既存validateを再利用する。
- 具体設定値・関数シグネチャは未確定。次はRV-02-10 既存回帰入力の確認。

## RV-02-10 調査結果（2026-12-16）
- developのツリーとreference/examples/export_surface_response_result_matrix.rs、tests/gsr_007l_full_stage_snapshot.rs、tests/gsr_007l_integrated_snapshot.rsを確認（いずれもsansacloth-reference配下）。
- Basic Exchange: 30ケース、7 Strip×21 CP、平面初期Cloth、ResolvedExchangeSurfaceQuery（UV重心補間、最初に該当する三角形の幾何法線）、代表長0.10m、重力scale 0.1、reach 0.02m、衝突許容0m、supported_strip全true。SR-003片端、他両端。
- GSR-007L: 36ケース、1 Strip×9 CP、解析Query、表面法線方向0.015m初期offsetと中央点-0.025m追加変位、代表長0.10m、scale 0.1、reach 0.02m、衝突許容0.005m、supported_strip全true、片端/両端。Contact初期値全false。2つのsnapshot generatorでcase IDのConformity表記が異なる。
- BasicとGSRのQuery・入力・設定を混同しない。Phase 1で両系統を対象にするかは未決定。実行・回帰再検証は未実施。現工程維持。

## RV-02-10 確定（2026-12-17）
- 利用者承認C案: Phase 1でBasic Exchange 30ケースとGSR-007L 36ケースの両系統に対応する。GSRの2種snapshotは別の36ケースとして加算しない。
- 系統別の入力生成・Query方式・Solver設定を保持し、Solver入力構造とViewer表示を共通化する。既存期待値を変更しない。
- 次はRV-02-11 Body Query共通境界設計。GSRのCase ID表記差の扱いは未確定。回帰再実行未実施。

## RV-02-11 確定（2026-12-18）
- 利用者承認C案: SurfaceQuery trait objectによる実行時切替。既存解析QueryとメッシュQueryを共用し、メッシュQueryはexampleからreference crateへ移設する。計算方法・探索順・許容誤差を維持する。
- Solver用Queryと表示用Bodyを分離し、表示操作でQuery方式を変更しない。
- 現行Solverのジェネリック型境界は暗黙Sized。trait object接続方法と所有方式は次工程で決定する。Solverアルゴリズムは変更しない。回帰未実施。
- 次はRV-02-12 Query所有方式とSolver接続設計。

## RV-02-11 方針変更（2026-12-18）
- 最新の利用者指示A案により直前のC案を撤回。既存SurfaceQuery traitとジェネリクスを維持し、Query方式の分岐は呼出境界で行う。trait object導入およびSized境界変更は不要。
- メッシュQuery共通化、既存計算条件維持、表示形状との分離は変更なし。次はRV-02-12 共通入力データ所有設計。実装・回帰検証未実施。

## RV-02-12 確定（2026-12-18）
- 利用者承認C案: 検証ケース入力全体をArcで共有所有し変更不可とする。Body解析形状・姿勢・メッシュ、Strip入力群・CP識別情報、Case ID・Solver設定を保持する。個々のCP/StripにはArcを使用しない。
- QueryはSolver実行時に生成し必要データを借用する。既存ジェネリクス境界を維持。Solver結果は独立所有し対応入力への共有参照を保持する。表示派生データとGPU資源はViewer側所有。
- 入力変更時は新入力を生成し旧結果との対応を維持。Phase 1では履歴・部分的コピーオンライトを実装しない。既存Solver内部のコピー削減は対象外。
- 次はRV-02-13 共通入力API構造設計。実装・コンパイル・回帰検証未実施。

## RV-02-13 確定（2026-12-19）
- 利用者承認C案: Basic ExchangeとGSR-007Lの系統別生成APIおよび統一生成APIを設ける。統一APIは振り分けのみ、生成処理は系統別APIに集約し共通出力構造を返す。Viewerは統一API、自動テストは両APIを目的別に利用する。
- 共通入力はケース識別、Body解析形状・姿勢・メッシュ、Strip入力・CP識別、既存Solver設定、Query方式識別を保持する。Query方式識別は実装を保持するenumではない。具体型名・関数シグネチャ・エラー型は未確定。
- 次はRV-02-14 検証ケース識別設計。GSRのCase ID表記差を確認する。実装・回帰検証未実施。

## RV-02-14 確定（2026-12-19）
- 利用者承認C案: 検証系統と構造化条件を内部識別に使用し、既存Case ID文字列は表示・出力用とする。BasicはScenario/Gravity/Conformity、GSR-007LはBody形状/Support Layout/Gravity/Conformityで識別する。離散条件は列挙型、Solver入力生成時に数値変換する。
- GSRのFull StageとIntegratedのCase ID表記差は出力先別に扱い、既存交換形式・回帰期待値を変更しない。実行・履歴・分岐の識別は別とする。Viewer標準表示表記は未確定。
- 次はRV-02-15 共通入力APIエラー処理設計。実装・回帰検証未実施。

## RV-02-15 確定（2026-12-19）
- 利用者承認A案: Resultによる最初のエラーでの生成中止。既存Fixture validateを再利用し不足検証を追加する。分類・対象識別情報を保持し、自動補正・全エラー収集は行わない。生成失敗時Solver未実行。
- 既存Solver assertを維持。入力生成エラー、実行エラー、結果異常を区別する。panic対処は実行制御設計で検討する。具体エラー型名は未確定。
- 次はRV-02-16 Solver実行・結果集約設計。実装・回帰検証未実施。

## RV-02-16 確定（2026-12-19）
- 利用者承認A案: Strip ID順の逐次実行。ケース実行時にBody Queryを生成し各Stripで共用する。既存solve_with_debugを利用し、Strip単位のDebug結果と入力へのArc参照、Strip ID・CP識別対応を保持する。最終結果の重複保持なし。
- Strip間接続生成・補正・CP再配置・平滑化・異常値自動補正なし。Solver API・アルゴリズム変更なし。並列化は必要性確認後に検討する。
- 次はRV-02-17 Solver実行スレッド設計。中断・panic・部分結果の扱いは未確定。実装・性能測定・回帰検証未実施。

## RV-02-17 確定（2026-12-21）
- 利用者承認B案: 起動時に単一専用Workerを生成し、共通入力生成・検証、Query生成、Strip逐次Solver実行、結果集約を担当させる。GUI側は操作・要求管理・結果受信・表示派生データ生成・GPU描画を担当する。
- std::thread、std::sync::mpsc、Arc、JoinHandleを使用する方針。外部非同期ライブラリ・スレッドプールは導入しない。結果通知時にegui再描画を要求し、結果待ち専用の常時描画は不要とする。
- 次はRV-02-18 実行要求管理設計。待機要求置換、中断、panic、部分結果、終了処理は未確定。実装・コンパイル・性能測定・回帰検証未実施。

## RV-02-18 確定（2026-12-21）
- 利用者承認修正案: FIFOを基本とし、後続要求による完全置換が可能な待機要求のみ破棄する。待機最大1件を一般制約としない。完全入力、先行結果への非依存、個別実行・結果保持不要、実行目的の完全置換を条件とし、他要求の依存がある場合は保持する。残存要求のFIFO順を維持する。
- Phase 1は独立再計算の置換に限定し汎用依存管理は先行実装しない。GUI側で待機管理しWorkerへ逐次送信する。実行中断は別設計。Request IDによる結果対応を保持し、最新IDのみ採用する判定は置換可能な表示要求に限定する。
- 次はRV-02-19 実行中断・結果採用設計。panic・終了処理も未確定。実装・回帰検証未実施。

## RV-02-19 確定（2026-12-21）
- 利用者承認B案: RV-02-18の完全置換条件を実行中要求にも適用し、AtomicBoolによる協調的中断をStrip境界で行う。実行中Stripは正常終了させ、後続Stripを実行せず部分結果を破棄する。個別実行・結果保持が必要な要求は中断しない。
- Worker中断判定とGUI結果採用判定を独立させ、置換済み結果による表示上書きを禁止する。既存Solver内部変更・Worker強制停止なし。GSR単一Stripは実行中断不可。
- 次はRV-02-20 Worker異常・終了処理設計。実装・性能測定・回帰検証未実施。

## RV-02-20 確定（2026-12-22）
- 利用者承認B案: Reference Viewerでは要求単位のcatch_unwindによるpanic捕捉、要求失敗通知、健全性を維持できる場合のWorker継続、Worker自体の異常終了時の手動再生成を採用する。失敗要求の自動再試行なし。panic=abort等は捕捉対象外。
- 終了時は新規受付停止、待機破棄、終了通知、実行中Strip完了待ち、Worker終了、joinの順とする。置換中断と終了中断を区別。強制停止・別プロセス化なし。長時間停止時は終了遅延の可能性あり。
- 利用者指摘: 本番SolverではC案（Worker自動復旧）が適切な可能性がある。Reference Viewerの方針を本番共通仕様とせず、本番復旧方式は未確定とする。自動復旧と再試行は別に検討する。
- 次はRV-02-21 Viewer画面構成設計。実装・コンパイル・異常系テスト未実施。

## RV-02-21 確定（2026-12-22）
- 利用者承認B案: egui標準パネルによる可変パネルレイアウト。3D/2D単独・同時表示、領域サイズ調整、Inspector・表示設定の表示/非表示、非表示時の表示専用処理停止。自由ドッキングはPhase 1対象外。
- 利用者指摘: 将来workflow-ide-framework利用によるC案（自由ドッキング）も候補とする。既存責務分離を維持し、専用統合機構は先行実装しない。統合可否・具体方式は未検証・未確定。
- 次はRV-02-22 表示・操作状態設計。実装・描画検証未実施。

## RV-02-22 確定（2026-12-22）
- 利用者承認B案: Viewer Applicationによる共通状態一元管理と各パネル固有状態の分離。Stage・CP選択を3D/2D/Inspectorで共有し、変更に応じ必要な処理のみ実行する。表示派生データ再生成と再描画を区別する。
- レイアウト変更で検証状態を初期化しない。汎用イベントバス・外部状態管理基盤は先行導入しない。将来workflow-ide-framework利用を妨げない責務分離を維持する。
- 次はRV-02-23 描画更新管理設計。具体型定義・実装・描画検証未実施。

## RV-02-23 確定（2026-12-22）
- 利用者承認B案: Dirty Flag方式。表示用データ生成・描画リソース更新・描画を分離し、変更に応じ依存する処理を更新対象とする。成功した更新のみフラグ解除。非表示時は更新保留、再表示時は最新状態から更新する。
- Solver実行Request IDとは独立。表示生成の非同期化時はRevision併用を検討する。具体フラグ名・粒度は未確定。
- 次はRV-02-24 CP選択・表示対応設計。実装・描画性能測定未実施。

## RV-02-24 確定（2026-12-22）
- 利用者承認B案: Case識別とStable IDによる単一CP選択。Strip ID・Strip Orderは所属・順序情報。3D/2D/Inspectorで共有し、実CPと実CP投影点のみCP選択対象とする。断面交点・補間点・Body断面点にCP識別情報を生成しない。
- Stage・カメラ・断面・パネル表示変更および同一ケース再計算で対応CPが存在する場合は選択維持。異なるケースへの変更・CP消失時は解除。断面外のCPは選択維持し、存在しない点を描画しない。
- 次はRV-02-25 CP選択判定設計。GSR-007LのStable ID付与詳細、クリック判定、実装・動作検証未実施。

## RV-02-25 確定（2026-12-23）
- 利用者承認B案: スクリーン座標によるCP選択。3D/2D座標変換を分離し距離判定を共通化。論理ピクセル単位の判定半径、選択可能対象の最短距離、同距離時は3Dの手前、さらに同順位ならStable ID順。表示設定と遮蔽時の選択可否を連動させる。
- GPU Picking・空間インデックスは先行導入しない。判定半径初期値・遮蔽判定詳細は未確定。
- 次はRV-02-26 3D表示・カメラ操作設計。実装・性能検証未実施。

## RV-02-26 確定（2026-12-23）
- 利用者承認A案: Orbit Cameraと透視/平行投影切替。回転・Pan・ズーム・六方向視点・Fit・選択CP注視に対応。初回のみ自動Fit、ケース・Stage・再計算・パネル変更時はカメラ状態維持。Solver再実行なし。
- 基本操作案: 左クリックCP選択、右ドラッグ回転、中ボタンドラッグPan、ホイールズーム、FキーFit、Viewメニュー視点・投影切替。Free Cameraは将来候補。具体API連携・操作性未検証。
- 次はRV-02-27 2D表示・断面操作設計。実装・描画検証未実施。

## RV-02-27 確定（2026-12-23）
- 利用者承認C案: 任意断面とXY/YZ/XZプリセット。原点・単位法線・平面内U/V軸を保持し、位置・方向の数値指定、Section/Projection/Combined切替、3D断面平面表示に対応。f64・m単位、Solver再実行なし、Dirty Flagで表示更新。
- 基本操作案: 左クリックCP選択、中ボタンドラッグPan、ホイールズーム、FキーFit、位置スライダー・数値入力、方向プリセット・数値入力。3D直接操作ギズモは将来候補。
- 次はRV-02-28 断面計算・数値精度設計。許容誤差・具体計算方式・実装・描画検証未確定または未実施。

## RV-02-28 確定（2026-12-23）
- 利用者承認C案: 断面交差許容誤差 epsilon=max(epsilon_abs,L*epsilon_rel)。f64・m単位。Solver衝突、断面交差、解析断面近似、CP選択の許容誤差を独立管理。元CP座標・Solver結果の補正禁止。
- 初期値はテストケース設計時に境界条件と併せて決定する。代表寸法、近似計算、重複交点処理は未確定。
- 次はRV-02-29 断面代表寸法・交差要素設計。実装・数値精度検証未実施。

## RV-02-29 確定（2026-12-24）
- 利用者承認B案: Bodyと初期Clothを包含するAABB対角線長を代表寸法とし、入力生成時に算出、同一入力の全Stageで共通使用する。交差なし・点・線分・共面三角形を区別する。共面内部辺を外周と誤表示しない。
- 利用者指摘: 数値精度そのものより最終的な見え方が重要であり、現段階では妥当性を判断できない。代表寸法方式は暫定採用とし、描画結果を確認して評価・必要に応じ調整する。元Solver結果の変更は禁止。詳細な精度最適化は先行しない。
- 次はRV-02-30 設計残項目・描画検証方針整理。近似・重複排除の詳細、実装・描画検証未実施。

## RV-02-30 確定（2026-12-25）
- 利用者承認: 構造設計（モジュール、データ構造、API、実行制御、描画基盤、テスト構成）を優先する。表示色・透過率・線幅・CPサイズ・法線・断面近似・操作感・パネルサイズ・数値表示は暫定値で実装し描画検証後に調整する。
- RV-02設計、RV-03テストケース設計、RV-04テスト実装、RV-05機能実装、描画操作検証の順を維持する。Solver結果変更禁止。
- 次はRV-02-31 モジュール・ファイル構成設計。実装未実施。

## RV-02-31 確定（2026-12-25）
- 利用者承認B案: 責務別構成。reference/crates/sansacloth-reference-viewer に main.rs, lib.rs, app.rs, state.rs, execution.rs, display.rs, section.rs, picking.rs, camera.rs, render/{mod,view3d,view2d}.rs, ui/{mod,controls,inspector}.rs, tests/ を基本配置する。規模に応じ分割調整可。将来機能の空モジュールは作らない。
- sansacloth-reference/src/validation/{mod,basic,gsr_007l}.rs に共通入力生成APIを配置。既存SolverへのGUI依存・逆依存は禁止。単体テストは対象モジュール内、結合テストはtests/。
- 次はRV-02-32 共通入力・結果データ構造設計。ファイル作成・Cargo変更・実装未実施。

## RV-02-32 確定（2026-12-25）
- 利用者承認B案: 既存ReferenceSurfaceSolverInput、ReferenceSolverSettings、ReferenceSurfaceSolverDebugを直接保持する。CaseDescriptor、BodyInput、ControlPointIdentity、StripInput、ValidationCaseInput、StripResult、ValidationCaseResultを基本構造案とする。結果は入力ArcとStrip別Debug結果を保持し、Stage座標の重複保持なし。SupportはInitial座標とsupportを参照する。
- CP識別と配列対応を維持し、f64保持、描画境界でf32変換。Request ID・GUI・GPU情報は検証データ本体から分離。既存Solver公開API・アルゴリズム変更なし。
- 次はRV-02-33 共通入力・実行API設計。具体型定義・実装・テスト未実施。

## RV-02-33 確定（2026-12-25）
- 利用者承認C案＋任意コールバック: 共通ケース実行APIが入力生成・検証、Body Query準備、Strip逐次実行、結果集約を担当する。細粒度実行APIは内部に保持。Viewer・回帰テスト・将来CLIで実行経路を共通化する。RV-02-09/13/16の呼び出し側実行・集約方針は本決定で更新する。
- 任意コールバックは入力生成前後、Query準備後、Strip実行前後、ケース完了で通知し、進捗・デバッグ・協調中断に利用する。Continue/Cancel、読み取り専用参照、入力・順序・結果変更禁止。通常実行は省略可。異常・中断は戻り値で識別。実行中Strip強制停止なし。既存Solver API・アルゴリズム変更なし。
- 次はRV-02-34 実行制御・コールバック契約設計。具体型・終端通知の扱い・実装・回帰検証未確定または未実施。

## RV-02-34 確定（2026-12-25）
- 利用者承認A案: 任意の単一同期コールバック。ExecutionEvent（仮称）でCaseStarted、InputGenerated、QueryPrepared、StripStarted、StripCompleted、CaseCompletedを通知。読み取り専用情報、Continue/Cancel、CaseCompleted後のCancel無効。Completed/Cancelled/Failedを戻り値で識別し、中断部分結果を正常結果として返さない。
- Workerは要求単位AtomicBoolをコールバックで確認し、GUI側結果採用判定を維持。共通APIはGUI・スレッド管理・AtomicBoolに依存しない。長時間コールバックは実行を遅延させる。
- 次はRV-02-35 Worker・GUI間通信設計。具体Rust型・実装・テスト未実施。

## RV-02-35 確定（2026-12-26）
- 利用者承認A案: 進捗・結果ともstd::sync::mpscによるメッセージ通信。同一通知チャネルを使用。GUI→WorkerはExecute/Shutdown、Worker→GUIはStarted/Progress/Completed/Cancelled/Failed/Stopped（仮称）。正常通信経路では実行要求ごとに終端通知を一度送信。Worker異常終了は通信切断・スレッド終了状態で検出。
- 要求単位Arc<AtomicBool>で中断、GUI非ブロッキング受信、Request IDによる採用判定、FIFO管理、終端受信後の次要求送信、通知時egui再描画要求を維持。進捗にDebug結果全体を送信しない。進捗専用共有状態は導入しない。
- 次はRV-02-36 描画基盤・依存ライブラリ整合性確認。具体型・実装・通信検証未実施。

## RV-02-36 調査結果（2026-12-26）
- developのreference/Cargo.toml（blob 5bc873bf5438e6c26ebd1da2779290de65df5c6e）、reference/Cargo.lock（blob 9b9fefd026cedf98129b0f0cb7bd80299e9dbeed）、sansacloth-reference/Cargo.tomlを確認。Workspaceはedition 2024、resolver 2、core/fixture/referenceの3 crate。既存依存glam 0.30（lock 0.30.10）、serde 1（1.0.229）、serde_json 1（1.0.151）を維持する。Viewer未追加。既存Solverへ描画依存を追加しない。
- 依存候補（未確定）: eframe 0.38.1（egui/egui_glow 0.38.1、glow ^0.17.0）とthree-d 0.19.0（glow ^0.17、cgmath ^0.18）。glow 0.17系で型共有可能な依存条件。eframeはRust 1.95以上を要求。ローカルRustの版および全依存解決は未確認。eframeはdefault-features=falseでglow/default_fontsを有効にし必要な追加featureを選択する候補（wgpu不要、Windows以外のfeatureは対象OS検証時に確認）。three-dはdefault-features=false、window/egui-guiは使用しない候補（独自ウィンドウ・egui 0.34系の重複回避）。egui/glowはeframeの再export利用を優先する。cgmath型は描画境界に限定する。
- API上の成立性: eframe CreationContext::gl / Frame::glのArcをthree-d Context::from_gl_contextへ渡す。three-d RenderTarget::from_framebuffer / into_framebufferを用いてネイティブFBOへ描画し、Frame::register_native_glow_textureでegui表示可能。登録はテクスチャ所有権をeframe側へ移す。登録済みtextureをViewer/three-dで重複解放してはならない。
- 推奨候補: Viewerがglowでネイティブ色texture（可変サイズのストレージ）とFBO・深度attachmentを準備し、色textureを一度だけeframeへ登録。同一texture名のストレージをリサイズして再利用し、FBOはthree-dへの引渡し・返却を明確化する。Frame APIでの旧登録解放が未確認のためサイズ変更ごとの無制限登録を避ける。具体所有・再確保・終了順序とGL状態復元は後続テストで確認。CPU readbackなし、GUIスレッドでのみGL操作。
- egui Painterの線分・円等および別スレッドからのContext::request_repaintによるeframe起床は公式APIで確認。3D Dirty Flag、非表示更新保留、2D幾何f64と表示境界変換、Worker分離方針を維持する。
- three-dはデスクトップOpenGL 3.3をサポート。Windows実機で実際のコンテキスト版、ドライバ、GLエラー、FBO完全性、色・上下方向・深度・DPI、サイズ変更時の資源再利用、非表示/再表示、終了解放、イベント駆動更新、Cargo依存ツリーおよび既存回帰を検証する必要がある。
- 参照: https://docs.rs/crate/eframe/0.38.1/source/Cargo.toml ; https://docs.rs/crate/three-d/0.19.0/source/Cargo.toml ; https://docs.rs/eframe/0.38.1/eframe/struct.Frame.html ; https://docs.rs/eframe/0.38.1/eframe/struct.CreationContext.html ; https://docs.rs/three-d/0.19.0/three_d/core/struct.Context.html ; https://docs.rs/three-d/0.19.0/three_d/core/render_target/struct.RenderTarget.html ; https://docs.rs/egui/latest/egui/struct.Context.html ; https://docs.rs/egui/latest/egui/struct.Painter.html
- 判定: 静的調査上、既定描画構成を変更する必要は見つからなかった。バージョン・feature・資源管理候補の承認待ち。Cargo変更、ビルド、実機描画、回帰検証は未実施。RV-02-36を維持する。

## RV-02-36 確定
- 利用者承認A案: eframe/egui 0.38.1、three-d 0.19.0、glow 0.17系をPhase 1の採用基準とし、glam/serde/serde_jsonの既存Workspace依存を維持する。eframeはdefault-features=falseでglow/default_fontsを基本とし、three-dはdefault-features=falseでwindow/egui-guiを使用しない。Rust 1.95以上および実際の依存解決は後続検証で確認する。
- 共有GLコンテキスト、GPUオフスクリーン描画、色textureの単一登録とストレージ再確保による再利用を基本設計とする。所有権・FBO・GL状態復元・DPI等の実動作は後続検証。既存SolverへGUI依存を追加しない。バージョン・featureは実検証で問題が判明した場合に再検討する。
- 次はRV-02-37 Phase 1設計の統合・完了条件確認。RV-01-19の段階計画およびRV-02確定事項を照合し、設計文書に集約する範囲を整理する。Cargo変更・ビルド・実装・実機描画・回帰検証は未実施。

## RV-02-37 統合レビュー（2026-12-26）
- 利用者承認A案: 確定済み設計を統合し、不足事項のみ個別確認する。具体Rust型・関数シグネチャの先行固定は行わない。
- [Phase 1設計統合レビュー](./reference-viewer-phase1-design-review.md) を作成し、developへ登録（コミット a33280322b0d54a8f502b1ef6eae6dea31a1edb2、blob cb3f143f20825a3b50a7a9252a97720af6115873）。再取得して全文一致確認。RV-02-01～36と最新要件・関連仕様・実装のStageフィールドを照合した。RV-02-11は最終A案、RV-02-33/34は共通ケース実行＋任意コールバックを適用。
- 設計確認残項目: Phase 1の最低限表示項目（RV-01-10/15のPhase境界）、NaN/Inf必須停止要件のPhase 1への適用、GSR-007L Stable ID付与と標準Case ID表記。遮蔽の具体判定はテスト仕様と併せて検討。色・線幅・CPサイズ・断面近似・操作感等は実描画評価で調整。追加決定なし。
- HLDocS mainは0.6.1-previewのまま。RV-01-20の例外は要件定義書のみであり、正式spec生成条件の問題が解消していないためレビュー資料はLLM_Workspace内の非正式文書とした。正式設計書への登録は別途判断が必要。
- RV-02-37を維持する。次はPhase 1の最低限表示・異常時取扱いの機能境界確認。その後識別規則を確認し正式設計書の扱いを決定する。テスト仕様・実装には未着手。

## RV-02-37 表示機能範囲確定・HLDocS再確認
- 利用者承認A案: Phase 1はBody Surface、Cloth Strip、実CP、Stage切替、3D/2D断面、ワイヤーフレーム、Anchor・支持判定、取得済み法線、入力重力方向、選択CP座標・取得済み離隔距離。初期重ね・詳細比較/差分・一般異常検出/強調は後続。NaN/Infの必須停止の取扱いは別途検討。
- [設計統合レビュー](./reference-viewer-phase1-design-review.md) の第7/10/11/13章を更新（コミット 2b5400fbba62346a1dd6c040e7ffea63ddd340b2）。
- 利用者指示によりHLDocS main 9a2d40c9e000ad3551da2800324bcd571216ddee / VERSION 0.6.1-previewを再確認。spec本文テンプレートには07規約4.2/Phase 1必須のBODY_TEMPLATE_BEGIN/ENDが両方欠落。共通テンプレートにはCOMMON_TEMPLATE_BEGIN/ENDが存在。前回の「spec生成プロンプトのマーカー不足」という表現を訂正し、マーカーはテンプレート側の要件とする。
- 共通ドキュメント生成プロンプト.mdはsupported_modesとPhase 0～7の名称を含むが、04規約8.3のapply/spec required inputs値（本文テンプレートと個別プロンプト必須）を再掲していない。11規約2.4で再掲欠落は生成停止。_new.mdは表を持つが明示的にmeta/promptに限定、_.mdはmeta/recreateに限定。共通テンプレートディレクトリの他ファイルはテンプレートであり、適合するapply/spec経路は確認できなかった。spec個別生成プロンプトにも07規約1が求めるPhase 0～7の実行規則がない。
- 追加問題: 01前提条件4.5がdocument_type別仕様に要求する7項目のうち、spec仕様では本文テンプレート範囲解釈および固有成立条件/不成立時扱いの明示が欠けており、正式仕様成立に関わる。今回の調査は主要ブロッカーの静的確認であり、HLDocS全面適合監査ではない。HLDocSリポジトリ未変更。正式設計書登録・RV-03移行は保留。
- RV-02-37維持。次はHLDocS対応方針確認、またはNaN/InfとGSR識別規則検討に復帰。

## RV-02-37 開発継続方針確定
- 利用者承認A案: HLDocS 0.6.1-previewの問題はHLDocS側で確認中。SansaCloth側は是正完了を待たずRV-02～RV-06を継続する。設計書・テスト仕様書は暫定Markdownとしてdevelopで管理し、HLDocS正式文書化を保留。修正版利用可能後に確定済み内容を維持して文書構造を適合させる。要件→設計→テスト仕様→テスト実装→機能実装→検証の順序は変更しない。
- [設計統合レビュー](./reference-viewer-phase1-design-review.md) 第12/13章へ反映（コミット 24df7a1eb17d75e2a0a0dd828fd8f698a017d6ad）。正式文書化は開発工程の完了条件から分離する。HLDocSリポジトリ未変更。
- RV-02-37の設計確認を再開。RV-01-08のNaN/Inf必須停止とRV-01-09のSolver完了後の中間debug検査を再確認。現行reference/src/lib.rsのsolve_with_debugは単一Stripの全Stageを一括返却し途中にassertが存在するため、Strip完了後の全取得Stage検査とpanic時の既存Failed通知を分ける案を検討する。停止境界・異常結果の保持・回復は利用者承認前で未確定。次はGSR識別規則。実装未実施。

## RV-02-37 NaN/Inf取扱い確定（2026-12-27）
- 利用者承認B案: 各Stripのsolve_with_debug完了直後に全取得Stageの有限値検査を実施。NaN/Inf検出時は後続Stripを実行しない。異常のStage・Strip ID・CP ID・対象項目を通知し、取得済み異常結果は原本のまま診断用に保持。正常結果扱い・不正座標GPU転送・補正/隠蔽禁止。既存Solver内部・公開APIは変更しない。panicは既定Worker異常処理。未返却Stageを推測しない。一般異常検出はPhase 3。
- [設計統合レビュー](./reference-viewer-phase1-design-review.md) 更新（コミット a02296c75de6fa570bc6e86afe4ecaff793fea3d）。
- GSR識別調査: developのreference/crates/sansacloth-reference/tests/gsr_007l_full_stage_snapshot.rs（blob 6986f0bd23beaff3ff426fa42939621bfa816053）とgsr_007l_integrated_snapshot.rs（blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）では双方とも9 CPのstable_idは配列index 0～8。Case IDの末尾はFull StageがC0/C05/C1、IntegratedがC0/C5/C10。同一の構造化条件で区別し出力互換維持する既定方針を再確認。Viewer標準表記およびStrip識別付与は次の確認事項、未確定。
- RV-02-37維持。テスト仕様・実装は未着手。

## RV-02-37 GSR-007L識別規則確定（2026-12-27）
- 利用者承認A案: Viewer標準Case IDはFull Stage形式（C0/C05/C1）。Integrated出力は既存のC0/C5/C10を維持する。共通入力上の単一Strip IDは0、9 CPのStable IDは既存値0～8、Strip Orderは入力配列順0～8とする。内部構造化ケース識別、CP選択キー、既存Solver・検証コード・出力形式・期待値を変更しない。
- [設計統合レビュー](./reference-viewer-phase1-design-review.md) 第3/11/13章を更新（コミット 11aff54c6c947ddbd8b59e86edebf45b46386796）。
- Phase 1の機能境界に関する未確定項目（表示範囲、NaN/Inf、GSR識別）は解消。遮蔽の具体判定はテスト仕様と併せて検討し、描画調整・依存解決・実機確認は後続工程へ残す。RV-02-37の完了判定およびRV-03移行の承認待ち。HLDocS正式文書化は既定方針により保留。テスト仕様・実装は未着手。

## RV-02-37 完了・RV-03-01開始（2026-12-28）
- 利用者承認A案: RV-02完了、RV-03テスト仕様作成へ移行。[Phase 1暫定設計書](./reference-viewer-phase1-design-review.md) 第11/12章に完了承認・後続引継ぎを反映（コミット dac4954ccdc78b3168a4411c00397ac55802152c、blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）。HLDocS正式文書化は保留。設計済み機能範囲は変更しない。
- RV-03-01: 最新の要件定義（blob 3c333c4026ee473d69779cb7e2aa94b9533e6cea）、暫定設計書、Test Definition Model（blob 4bc98081d24489f9597b10d6daf51ae0932791ba）を基準にテスト仕様作成方針を確認する。単体・結合/既存回帰・Windows実機/目視を分離し、番号付きテストケース、要件/設計との対応、前提・操作・期待値・判定/証跡を定義する。単体カバレッジ100%要求を維持。数値評価と目視評価を区別し、根拠のない閾値を置かない。
- 確認案（未承認）: 自動検証はBasic Exchange 30ケース＋GSR-007L 36ケースの全66ケースを対象とし、既存期待値・出力互換を維持。実機目視は代表ケースで機能・形状・操作性・描画品質を確認し、必要に応じて対象を追加する。全66ケース目視を必須とするかは利用者確認。テスト仕様詳細・テストコード・機能実装・実測は未着手。

## RV-03-01 確定・RV-03-02開始（2026-12-28）
- 利用者承認A案: 自動検証は全66ケース、実機目視は代表ケースとし問題発見時に追加する。既存期待値の維持、番号付きテスト、単体カバレッジ100%、目視と自動判定の分離を継続。
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) を作成（コミット 16f777991320cb5b9555f072a7a36d1c1efa469a、blob e266a0837bc78828f15bfb85e52b386618b8db81）。第1章に承認済み方針、第2章にテスト番号案、第3章に入力生成・識別テスト案10項目（RV-P1-UT-001～010）。最新FixtureExchange・Basic exporter・GSR両snapshot生成コードを参照。再取得全文一致確認。
- RV-03-02の入力生成・識別テスト案確認待ち。次は共通実行API・Query・異常停止テスト仕様。テスト実装・機能実装・検証未実施。カバレッジ計測方法と実機境界は後続で具体化。HLDocS正式文書化は保留。

## RV-03-02 確定・RV-03-03開始（2026-12-29）
- 利用者承認OK: 入力生成・識別テストRV-P1-UT-001～010を確定。既定の全66ケース自動検証と代表目視方針を維持。
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) 第3章を承認済みに更新し、第4章にRV-03-03確認案を追加（コミット 515408299098138817c461143b22f4593db32d61、blob 6d8475d163a03b7916d432a37bdbfef4dcb8d0c8）。現行Reference lib.rs（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）とBasic exporter（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）、承認済み設計を参照。UT-011～019、IT-001～012の21項目。Query探索・許容値の維持、逐次実行と任意コールバック、取得済みDebugのNaN/Inf検査・診断保持・後続Strip停止、入力/実行/結果異常の区別を対象とする。
- 異常注入はテスト用結果境界で行い、既存Solver内部assertを無効化しない。実際のWorkerのpanic通知・復旧、FIFO・結果採用、GPU転送禁止は後続の対応テストで具体化する。新規仕様確定ではなくRV-03-03確認待ち。実装・テスト実行は未実施。HLDocS正式文書化は保留。次はRV-03-04 Worker・要求管理テスト仕様。

## RV-03-03 確定・RV-03-04開始（2026-12-29）
- 利用者承認OK: 共通実行API・Query・異常停止テストUT-011～019、IT-001～012を確定。
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) 第4章を承認済みに更新、第5章にWorker・要求管理テスト確認案を追加（コミット 57dac645d34bb70ec80c9b89d80b3d16369ba09c、blob a9650bc640482a0522147281cdf194fb64f1a0f2）。承認済み暫定設計第5/6/9章（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、RV-02-17～20/35を参照。UT-020～031（12項目）、IT-013～027（15項目）を追加。累計UT31/IT27、58項目。
- FIFO内完全置換、条件不成立時保持、残存順序、実行中断と結果採用の独立性、単一Worker、通信・終端通知、panic・通信断、手動再生成、終了とjoinを検証対象とする。同期点・観測手段はテスト用の方針案で実装未確定。Phase 1に汎用依存管理を追加しない。実際のGL・Windows操作は後続実機テストに引継ぐ。
- RV-03-04確認待ち。次はRV-03-05 Stage表示・表示状態・CP選択テスト仕様。テストコード、機能実装、検証・カバレッジ計測未実施。HLDocS正式文書化は保留。

## RV-03-04 確定・RV-03-05開始（2026-12-29）
- 利用者承認OK: Worker・要求管理テストUT-020～031、IT-013～027を確定。
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) 第5章を承認済みに更新、第6章にRV-03-05確認案を追加（コミット c75fab070dec4fde4c405da733280c0222eab785、blob 130d4a7d4c0c5e613dfbb7c19a84a80a9cf4697d）。暫定設計第4/7～9章（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、現行Reference lib.rs（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）を参照。UT-032～052（21項目）、IT-028～034（7項目）を追加。累計UT52/IT34、86項目。
- Stage参照フィールド・未取得値・f64原本・表示派生データ、Case＋Stable ID選択、距離/深度/ID優先、断面外選択保持、3D/2D/Inspector連動、Dirty Flag、非表示更新保留、異常結果の正常描画禁止を検証対象とする。遮蔽テストの確認案は表示上のCP表示可否と選択可否の一致。半径境界の包含規則・初期値、遮蔽判定方式・深度許容差、具体資源更新方式は未確定で後続具体化。カメラ/断面幾何・GL実機・表示品質は別テストへ引継ぐ。
- RV-03-05確認待ち。次はRV-03-06 3Dカメラ・2D断面・幾何演算テスト仕様。テストコード、機能実装、検証、カバレッジ計測未実施。HLDocS正式文書化は保留。

## RV-03-05 確定・計算系テスト仕様の承認方針（2026-12-30）
- 利用者承認OK: Stage表示・状態・CP選択のUT-032～052、IT-028～034を確定。利用者指示「基本的に評価は表現がどうなるかで決まるので、計算系は承認扱いで進めて」により、既定設計に沿う計算系テスト仕様は個別確認を省略し承認扱いとする。数値検証、回帰、異常停止、単体カバレッジ100%要求は維持。実際の表現/操作感/近似品質は実機描画の確認で評価し、未実行をPASS扱いしない。

## RV-03-06・RV-03-07 計算系テスト仕様登録（2026-12-30）
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) に第7章3Dカメラ・2D断面・幾何（UT-053～072、IT-035～039）と第8章回帰（RT-001～006）を追加し、利用者指定により承認扱い（コミット a7686d5e84c97c20b39309027778ef251b0364a9）。断面許容誤差の初期値・境界規則・近似/幾何退化処理はテスト実装前に具体化し、表示評価で調整可能。既存Solver原本を変更しない。
- GitHub developのreference/validation/surface-response-result/basic-v1 にBasic 30ケースJSONとGSR Integrated JSON（blob 662dc97e3d17670e26e2311bf301a4460e48005f）を確認。Full Stage JSONは同ディレクトリで未確認、既存生成コードは存在（blob 6986f0bd23beaff3ff426fa42939621bfa816053）。変更前基準の隔離生成結果で比較し正本を上書きしない。Basic基準は既存OSR006の比較値1e-12（位置/離隔m、法線無次元）を暫定利用、GSRは既存テスト仕様の1e-6を維持。表示品質の閾値ではない。数値比較方法・証跡は実装/実行時に確認。

## RV-03-08 開始（2026-12-30）
- 同暫定テスト仕様第9章にWindows実機WT-001～007、目視VT-001～006の確認案を追加（コミット 565ad17ae28708e7f4eaf4e714e0f0506d875352、blob 2c5b7a1c56e3600ea55261f4f7a48791043ba549）。目視代表候補8ケース（Basic5/GSR3）は全形状と各離散条件を含む初回案、問題があれば追加。GL/FBO/資源・操作・選択/遮蔽・異常表示・断面・視認性を実機で確認する。表示品質は利用者の実画面評価で判断し、テスト仕様確認を実際の描画合格としない。
- 累計UT72/IT39/RT6/WT7/VT6（130項目）。RV-03-08の実機/目視仕様確認待ち。次にカバレッジ測定境界・テスト仕様統合とRV-03完了確認。テストコード・機能実装・実測は未実施。HLDocS正式文書化は保留。

## RV-03-08 確定・RV-03-09開始（2027-01-01）
- 利用者承認OK: 実機WT-001～007、目視VT-001～006のテスト仕様を確定。実際の表現・操作感の合否はRV-06で確認する。全66ケース自動、代表8ケース目視の初回候補を維持。
- [Phase 1暫定テスト仕様](./reference-viewer-phase1-test-spec.md) 第9章を承認済みに更新、第10章に全130項目の番号・件数、RV-01-01～19とのPhase別対応、カバレッジ測定方針案とRV-04以降の引継ぎを追加（コミット 0fc2d81ff082a1b25f3525f22f0d83107f09b003、blob 7237933142a0b74165926d1f4f4a0ead87379802）。要件正本・暫定設計は前回と同じblob。既存Workspace（blob 5bc873bf5438e6c26ebd1da2779290de65df5c6e）とCI（blob c8c78d6a89688ebcaf8c6f1c0ef263c3cbe920e4、fmt/clippy/cargo test）を確認。
- UT対象は新規/変更する自プロジェクトの計算・判定ロジック（共通化コードを含む）を原則とし、行・関数・分岐100%案。実機依存呼出しの対象外候補は個別のパス・理由・IT/WT対応と承認を必要とする。LLVMベース計測（cargo-llvm-cov候補）はRV-04で対応版と測定可能性を確認し、実行・測定不能をPASSにしない。UTのみの測定と既存回帰・実機・目視を区別。
- RV-03-09完了承認待ち。次はRV-04-01（テスト配置・実行/計測環境の確認と基準確保）。テストコード・機能実装・検証は未着手、正式HLDocS文書化保留。現在の件数は仕様上のテスト番号数で実績ではない。

## RV-03-09 確定・RV-04-01開始（2027-01-01）
- 利用者承認OK: RV-03完了、RV-04へ移行。全130項目（UT72/IT39/RT6/WT7/VT6）、要件照合、単体行・関数・分岐100%要求を確定。[暫定テスト仕様](./reference-viewer-phase1-test-spec.md) 更新（コミット 2a6274f8931b25043b5f716b14488d9da40a2e12、blob 001db4912416b4d98c8981b57fc5fd6e24c3d157）。計算系は既定設計に沿う限り承認扱い、実際の表現は実機で評価。HLDocS正式文書化は保留。
- RV-04変更前基準: develop `70d8fef188cc9e3d2edd8b313d844e4553ec5840`（GSRの上記歴史的基準コミットとは別）。Workspaceはcore/fixture/referenceの3 crate、edition 2024、resolver 2。Viewer crateは未作成。既存CIはUbuntu stable、fmt/clippy/test、カバレッジなし。
- 変更前[CI run 53140738786](https://github.com/mayusaki3/SansaCloth/actions/runs/53140738786): sanity成功、rust-referenceはFormat失敗（rustc 1.101.0、既存referenceの11ファイルの整形差分）。Clippy/Testはスキップで未確認。Viewer変更による回帰と区別し、既存失敗・整形修正は別途扱う。今回は既存ファイルの整形・CI・Solver変更をしない。
- テスト配置方針: UTは対応するlibrary moduleの `#[cfg(test)]` テスト（関数名に `rv_p1_ut_数字`）、IT/RTは各crateの `tests/` に分類し対応番号を含む。WT/VTは実機手順と証跡。新規共通化コードはreference crateのvalidation、Viewerロジックは設計済みviewer crate。UT測定は対象crateの `--lib` と番号接頭辞等で分離し、IT/RTを混在させない。対象パスは追加・変更コードを具体化した後に照合する。
- テスト専用観測境界: 読み取り専用任意コールバックと既定のWorker通信/協調中断境界を利用。異常注入はテスト用結果境界、タイミング依存試験は明示同期を使用し、既存assert、Solver、正常結果の意味を変えない。実機依存部分の測定除外は個別承認が必要。
- 測定候補: [cargo-llvm-cov公式README](https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md)（blob 9d98a2462032222bf921d759e674488ca4598c07）で `--lib`、`--json`、`--fail-under-lines`、`--fail-under-functions`、実験的 `--branch`（nightly必須）を確認。通常stableは維持し、分岐計測に別nightlyを用いる候補。実機で利用可能な版・llvm-tools-preview・分岐JSON測定可能性を確認してから確定する。分岐計測不能を100%合格としない。
- 次: Windows環境のHEAD/作業ツリー・Rust/Cargo/toolchain/LLVM計測ツール/空き容量の読み取り確認。変更前基準のCI相当検証をBackups配下の隔離環境で実施し、Full Stageの基準生成も同様に行う。実行コマンド/出力/終了コード/基準コミットを証跡化。既存正本snapshotは上書きしない。環境確認・隔離検証・テストコード・機能実装・カバレッジ・目視実測は未実施。

## RV-04-01-A Windows環境確認（2027-01-02）
- 利用者PowerShell実測ログ: develop、HEADおよびローカルorigin/developは `8cba4a33f9cb632528bfb5fe075fc5b73f77e782`。GitHub develop確認時点 `8e8b5ec9d86b88cf50b1d2df3e821504c9ba9be9`。追跡済み変更の表示なし、Godotバックアップ・O3DE __pycache__・ZIP・検証結果ディレクトリ等18未追跡項目あり。既存作業ツリーをcheckout/reset/cleanせず保護する。
- rustc 1.95.0 (59807616e 2026-04-14)、cargo 1.95.0、x86_64-pc-windows-msvc、LLVM 22.1.2。stableのみ、llvm-tools/rustfmt/clippy導入済み、cargo-llvm-cov 0.8.5。最低Rust 1.95を満たす。行・関数・分岐実測は未実施。Nightly未導入のため分岐計測環境は後続で構築・確認し、通常stableの更新は行わない。
- D空き15,599,407,104 bytes（約14.53 GiB）。容量を監視し、不要な新規toolchain/Viewer依存導入をまだ行わない。
- RV-04-01-B: `git fetch origin develop` でオブジェクト取得後、固定変更前基準 `70d8fef188cc9e3d2edd8b313d844e4553ec5840` をBackups/SansaCloth/RV-04-01-B/日時/sourceのdetached worktreeへ展開。既存作業ツリーを変更しない。Cargo.lock（blob 9b9fefd026cedf98129b0f0cb7bd80299e9dbeed）を維持し、隔離targetでfmt/clippy/testを独立実行、各終了コード、環境・commit・作業ツリー状態をtranscript保存する。既存CI Format失敗のためClippy/Testをスキップしない。CIとのRust版差は記録する。Full Stage基準生成はBの結果確認後、同じ隔離環境で別工程として実施する（生成先は既存テストコード blob 6986f0bd23beaff3ff426fa42939621bfa816053 で確認済み）。回帰実測・機能実装・正式HLDocS文書化は未実施。

## RV-04-01-B 変更前隔離回帰検証完了（2027-01-02）
- 利用者添付ログ「貼り付けたテキスト（1）(20270101-162246).txt」: 基準 `70d8fef188cc9e3d2edd8b313d844e4553ec5840`、証跡 `D:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\RV-04-01-B\20270102-011805911\verification.log`。detached worktree source、隔離targetを確認。fetchでローカルorigin/developは f3ed62b に更新。Rust 1.95.0、rustfmt 1.9.0-stable、Clippy 0.1.95。
- B-01 PASS、B-02 Format exit 1（既存CIと同じ11ファイル）、B-03 Clippy exit 0、B-04 Test exit 0、B-05 git status --short 出力なし。通常テスト98 PASS/0 FAIL/7 ignored（core 7、fixture 25、reference 58、結合8、doc 0）。ignoredは合格に含めない。Format問題は既存問題として保留し、現在のSolver・ソース・CIを修正しない。RT-001の変更前基準のみ確保、変更後比較は未実施。D空き14,962,806,784 bytes（約13.93 GiB）。
- RV-04-01-C: 同じ隔離source/target・基準commitを再利用し、`cargo test --locked -p sansacloth-reference --test gsr_007l_full_stage_snapshot generate_gsr_007l_snapshot -- --ignored --exact --nocapture` でFull Stage基準JSONのみ明示的に生成。生成コード blob 6986f0bd23beaff3ff426fa42939621bfa816053、出力先 `reference/validation/surface-response-result/basic-v1/GSR-007L-full-stage.json`。隔離環境がcleanかつ出力未存在を確認してから実行し、36ケース・324 CP・Case/Stable IDの重複なし、schema、SHA-256、既存JSON変更なし、追跡済み差分なしを確認する。正本作業ツリーには書き込まない。RT-004の基準生成のみで新規APIとの比較は未実施。次はRV-04-01-D計測環境検証。正式HLDocS文書化は保留。

## RV-04-01-C Full Stage変更前基準生成完了（2027-01-02）
- 利用者実測ログ: `D:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\RV-04-01-B\20270102-011805911\RV-04-01-C.log`。固定commit `70d8fef188cc9e3d2edd8b313d844e4553ec5840` の隔離worktree。C-01～C-05 PASS、既存生成テスト1/1 PASS、GSR-007L 36ケース324 CP、GRAVITY_MOVED=true、CONFORMITY_MOVED=true。schema GSR-007L-full-stage-v1、Case ID重複なし、各ケースのStable ID 0～8確認。
- 既存JSON35ファイルのSHA-256変化なし、追跡済み差分なし。未追跡は生成した `reference/validation/surface-response-result/basic-v1/GSR-007L-full-stage.json` のみ。SHA-256 `786F5854676A621A7862F6102FEB59AF55D5C0D260DBD1D2513AE23015CB10D2`。隔離worktreeのファイルを維持し、正本へのコピー・コミットは不要。RT-004の変更前参照確保のみ完了、新APIとの比較は未実施。
- RV-04-01-D1: インストール済みstable 1.95.0/llvm-tools/cargo-llvm-cov 0.8.5でcoreのlibrary UT（変更前7件）のみを対象に計測疎通。公式同版README（[v0.8.5](https://github.com/taiki-e/cargo-llvm-cov/blob/v0.8.5/README.md)、blob 100ed7eca2986b337f594a765edc6209bab670f4）で `--lib`、`--json`、`--offline`、`CARGO_LLVM_COV_TARGET_DIR`、分岐nightly要件を確認。Backups内の別target・JSON出力、locked/offline、行・関数の測定母数と結果の取得を確認、基準snapshotハッシュ/追跡済みファイル不変を確認する。既存coreの数値は疎通結果でありPhase 1の100%カバレッジ合否には使用しない。D2の分岐用nightlyはstableから分離し、D1結果確認後に進める。既存ソース/CI/正式HLDocS文書化変更なし。

## RV-04-01-D1 Stableカバレッジ計測確認完了（2027-01-02）
- 利用者実測ログ: `D:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\RV-04-01-B\20270102-011805911\RV-04-01-D1-20270102-015719099\verification.log`。D1-01～04 PASS。stable 1.95.0、LLVM 22.1.2、cargo-llvm-cov 0.8.5。core lib UT 7/7 PASS。行102/106（96.22641509433963%）、関数13/14（92.85714285714286%）。coverage.json SHA-256 `E83830F5956C6E12A6AB3DB4CBC81F24BC72AF332BC25B9C05D6D1C77523100B`。追跡済み差分なし・Full Stageハッシュ一致。既存coreの計測疎通であり100%要求の合格ではない。D空き11,497,340,928 bytes（約10.71 GiB）。
- RV-04-01-D2: stableを更新せず、別の日時固定nightly（候補 `nightly-2027-01-01-x86_64-pc-windows-msvc`、配布可否未確認）をminimal + llvm-tools-previewで追加。Rustup home所在とDの空き容量を事前確認し、一時的な保守的実行ガード5 GiBを設ける。配布不可/領域不足時は停止・報告。既存coreのUTのみを `cargo +<nightly> llvm-cov --locked --offline -p sansacloth-core --lib --branch --json --output-path <path>` で別targetに計測し、分岐母数>0/計測値、通常7件PASS、基準snapshot/追跡済み差分/Stable不変性を確認する。実測のtoolchain版を記録し、Phase 1の100%測定とは区別。Nightly追加以外に既存環境を変更しない。既存コード・CI・HLDocS正式文書化は変更なし。

## RV-04-01-D2 実測・D2-R1開始（2027-01-02）
- 利用者ログ `D:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\RV-04-01-B\20270102-011805911\RV-04-01-D2-20270102-020536820\verification.log`。nightly-2027-01-01-x86_64-pc-windows-msvc導入PASS、rustc 1.103.0-nightly (6537fe452574a8fddf4c197a7611922aac96d8f3)、LLVM 23.1.8、cargo 1.103.0-nightly。stableがactive/defaultであることをD2-02で確認。UT 7/7 PASSだが、cargo-llvm-cov 0.8.5がobject files収集に失敗。D2-03のレポート生成FAIL、D2-04/05未実施。分岐カバレッジ未取得。D空き11,554,557,952 bytes、C空き31,474,053,120 bytes、RustupHomeはCドライブ。
- 原因候補: 新しいCargo build-dir v2の出力場所（実測 `debug/build/sansacloth-core/b6899a7fa63635fa/out/`）と0.8.5の探索互換性。公式[PR #483](https://github.com/taiki-e/cargo-llvm-cov/pull/483)は0.8.6でv2対応、[PR #521](https://github.com/taiki-e/cargo-llvm-cov/pull/521)は0.9.1でWindowsパス照合修正。原因確定は再検証後。
- D2-R1: [公式v0.9.4 release](https://github.com/taiki-e/cargo-llvm-cov/releases/tag/v0.9.4)のx86_64 MSVC zip（1,686,269 bytes、GitHub release asset SHA-256 `dd6d75f0819ff6249a023d01d346fd82abe945ecee5157081ac6b326de6449e2`）をBackups配下に保存・展開、検証用にだけ明示パスから実行する。既存0.8.5、stable/nightly、ソース・CIを変更しない。固定nightlyで新規隔離targetを使用しUT7件・分岐JSON取得・基準ハッシュ/追跡済みソース/stable/既存0.8.5不変を確認する。旧失敗証跡を保存。HLDocS正式文書化保留。

## RV-04-01-D2-R1 PASS・RV-04-01完了（2027-01-02）
- 利用者実測: `D:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\RV-04-01-B\20270102-011805911\RV-04-01-D2-R1-20270102-021720123\verification.log`。R1-01～05 PASS。公式ZIP SHA-256一致、隔離cargo-llvm-cov 0.9.4とnightly-2027-01-01（1.103.0-nightly/LLVM 23.1.8）でcore UT 7/7 PASS、JSON生成成功。行100/104（96.15384615384616%）、関数13/14（92.85714285714286%）、分岐14/22（63.63636363636363%）。JSON SHA-256 `56F680A8569C9BC5FDEA5D2D5F015CA1B1BF246C4E5C3207F04D3B36AB5C04F0`。追跡済み差分なし、Full Stage不変、stableと既存0.8.5不変。D空き8,393,113,600 bytes（約7.82 GiB）。
- 0.8.5→0.9.4隔離差替えで同じnightly/ソースのレポート収集問題解消。今後の行/関数/分岐合否計測は日付固定nightly＋隔離0.9.4の組合せで統一し、stableの通常テストは維持。異なるLLVM版で行の母数が異なるためD1/D2の値を混ぜない。0.9.4実行ファイルはR1証跡内tools配下に保持し再利用、恒久PATH変更なし。分岐測定はunstableであることを記録。今回の既存core疎通値はPhase 1の100%達成ではない。既存Format問題は保留。RV-04-01環境/変更前基準確保完了。

## RV-04-02-A ケース識別テスト先行作成（2027-01-02）
- 承認済み暫定テスト仕様第3章、第4章、暫定設計第2～5章、既存FixtureExchange（blob ae0517031c9858a891281d0087af055411545bc5）、Full Stage（blob 6986f0bd23beaff3ff426fa42939621bfa816053）/Integrated（blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）生成コードを参照。計算系は利用者指示に従い個別承認なしで進行。
- `reference/crates/sansacloth-reference/src/validation/identity_tests.rs` にUT-001～003の実コードを登録（コミット eda4ba638bfaef6b6f620d2948b3a0a0547c6590、blob 5cfb93a6ee3a9afdf8bb175eb8adc9d28bf9c2ad）。独立条件表から全30/36件の構造化識別と既存ID、GSR両形式、重複なしを確認するテスト。テスト仕様第3.1節に配置と暫定API契約を追記（コミット f23134bbc1a957e2bf7c5bc8315d3d2bf91b2a06、blob 2cf368a9f1854ad4c820c76fa9f2b178a495c0e2）。暫定の型/関数名はテストを記述するための決定、承認済み意味論は変更なし。
- validation/mod.rsと製品APIの宣言未作成のため当該ファイルは未接続・未コンパイル・未実行、PASSではない。テスト仕様130件うち先行コード3/117自動テスト、実機/目視13件は別。次はUT-004～010入力生成/検証、その後UT-011～019、IT-001～012。既存Solver・CI・正式HLDocS文書化は未変更。

## RV-04-02-B 入力生成・検証テスト先行作成（2027-01-02）
- 利用者OKおよび計算系承認済み方針により、UT-004～010を `reference/crates/sansacloth-reference/src/validation/input_tests.rs` に登録（最新コミット 296b5c732337a82e221f33c84a05126f91733c01、blob 743f9b70b0f457f1ae677fe678f2946d2dcb598d）。既存FixtureExchange（blob ae0517031c9858a891281d0087af055411545bc5）、Basic exporter（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）、Reference lib（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、GSR Full Stage（blob 6986f0bd23beaff3ff426fa42939621bfa816053）、core SurfaceReference（blob f038b62d525dba874b1c6b71520f128d1aeb38eb）を参照。Basic30×147 CP、GSR36×9 CP、個別/統一入力同値、全66ケース再生成/ケース識別/原本不変、Basic/GSR入力コピーの不正55変種（座標範囲外・非有限・Domain不一致・重複ID・配列長不整合）を対象とする。既存Solverを呼ばず既存snapshotを書き換えない。
- 暫定テスト仕様第3.2節にRust境界、入力のArc共有、Body/Strip/CP構造、エラーの分類と対象、計測/未実行境界を記録（コミット 7c0e09627292613749170d293b4e3195d26df285、blob e3825cbdf76ca44c86d5d1f04c04a49ed5b728b6）。Body meshは既存の世界座標と照合し二重姿勢適用なし。GSR表示メッシュ分割は未確定。型/関数/エラー名はテスト記述用の暫定決定、承認済み意味論は維持。UT-010のSolver未実行確認はIT-006。
- RV-04-02先行テストコード10/31（UT-001～010）、全自動テスト10/117。validation/mod.rs/製品APIは未作成、未接続・未コンパイル・未実行、合格件数0。次はRV-04-02-C Query UT-011～016、その後有限値検査UT-017～019と共通実行IT-001～012。既存コード・CI・正式HLDocS文書化は未変更、Windowsの追加ビルドは未実施。

## RV-04-02-C Surface Queryテスト先行作成（2027-01-02）
- 利用者OKおよび計算系承認済み方針に従い、UT-011～016を `reference/crates/sansacloth-reference/src/validation/query_tests.rs` に登録（コミット c526b0276bfd0a9bd1030158537c9e28e358b9e0、blob f1bc04795c6596a754d3e55337b2223a8517e86f）。既存Basic exporter（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）、Reference lib（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、FixtureExchange（blob ae0517031c9858a891281d0087af055411545bc5）、先行input_tests（blob 743f9b70b0f457f1ae677fe678f2946d2dcb598d）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）を参照。
- 三角形補間・幾何法線・共有辺の探索順・分母/重みの境界値と後続候補検索・符号付き離隔・GSR解析面の表示メッシュ非依存（243入力×2）・直接Query不正入力panicを検査するコードを作成。暫定テスト仕様第4.1.1節に配置・API契約・境界を追記（コミット a778e57e430712208c78dea0d0c4cee2802e43d6、blob 19ae859a18e8bafe2b7c6cd756c394473c8d79e9）。内部API名はテスト作成用の暫定決定であり既存Solver意味論・許容値を変更しない。
- RV-04-02先行テストコード16/31（UT-001～016）、全自動テスト16/117。validation/mod.rsと製品API未作成のため未接続・未コンパイル・未実行、合格件数0。次はRV-04-02-D有限値検査UT-017～019、その後共通実行IT-001～012。既存Solver、snapshot、CI、HLDocS正式文書化は未変更。Windows追加ビルドなし。

## RV-04-02-D 有限値検査テスト先行作成（2027-01-02）
- 利用者OKおよび計算系承認済み方針に従い、UT-017～019を `reference/crates/sansacloth-reference/src/validation/finite_tests.rs` に登録（コミット 2d25d03e4429b31e3bbd950abb117ec9c117a05d、blob 3ac75bf5c4dee65365311d96abbe73199f8446d5）。暫定テスト仕様第4.3節（blob 19ae859a18e8bafe2b7c6cd756c394473c8d79e9）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、既存Reference lib（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、core SurfaceReference（blob f038b62d525dba874b1c6b71520f128d1aeb38eb）、先行input_tests（blob 743f9b70b0f457f1ae677fe678f2946d2dcb598d）を参照。
- UT-017は通常/極端な有限値2入力、UT-018は全取得27スカラー項目×3 CP×3非有限値の243変種でStage・Strip ID・Stable ID・項目を特定するテスト。UT-019は同243変種と複数異常1変種で全Debug配列のビット表現・識別値・Support・長さ・順序の保持を照合する。合計489入力検査（UT-018/019は同じ変種を別の判定で再利用）。Supportは独立数値配列でなく初期位置に対応。複数異常の診断順は固定しない。暫定内部APIと診断項目を第4.3.1節に記録（コミット 9172aeee485eb4c5946bca7d7811b6266d14e1c9、blob dc20daeee39cef5d3f9beed6ca88b66361ce5634）。
- RV-04-02先行テストコード19/31（UT-001～019）、全自動テスト19/117。validation/mod.rs/製品API未作成により未接続・未コンパイル・未実行、合格件数0、カバレッジ未計測。次はRV-04-02-E（共通ケース実行IT-001～008、異常停止IT-009～012の先行作成を段階化）。異常Debugの所有・後続Strip停止はITで、GPU転送禁止は後続表示テストで確認。既存Solver・snapshot・CI・正式HLDocS文書化は未変更。Windows追加ビルドなし。

## RV-04-02-E1 共通ケース実行テスト先行作成（2027-01-02）
- 利用者OKと計算系承認済み方針によりIT-001～008を `reference/crates/sansacloth-reference/src/validation/execution_tests.rs` に登録（コミット a8ed371630e7e58a1a2ac48e49906154b0211479、blob 899b68578e1f44ff396719b4e16d93298bc44789）。暫定テスト仕様（blob dc20daeee39cef5d3f9beed6ca88b66361ce5634）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、既存Reference lib（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、Basic exporter（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）、先行入力/識別/Query/有限値テストを参照。
- 独立条件表の66ケース・246 Stripについて正常完了・Continue通知・実行操作順・入力Arc/CP対応・直接Solver Debug比較を検査。全Cancel可能通知22変種、完了通知Cancel 2ケース、入力生成/検証エラー16変種、Query準備/Strip実行失敗10変種、異系統を挟む独立再実行を対象とする。実処理開始境界の観測/注入は同一内部実行経路のテスト専用機構。InputGeneratedは検証成功後、InspectStripは返却直後とする暫定境界。API/診断名と配置をテスト仕様第4.2.1節に追記（コミット 1b878f12c452b934a7255a3adda7de1a8f40b151、blob 3bf4b50f696cb7fe8a58f5e2cc4537422d727178）。既存Solver・公開Solver API・snapshot・CIは未変更。
- RV-04-02先行テストコード27/31（UT-001～019、IT-001～008）、全自動テスト27/117。validation/mod.rs・製品API・観測境界未作成のため未接続・未コンパイル・未実行、合格件数0、カバレッジ未計測。Windows追加ビルドなし。次はRV-04-02-E2（IT-009～012、非有限値検出、診断原本保持、後続停止、panic時の未取得データ扱い）。HLDocS正式文書化保留。

## RV-04-02-E2 異常停止・診断保持テスト先行作成／RV-04-02作成完了（2027-01-02）
- 利用者OKによりIT-009～012を `reference/crates/sansacloth-reference/src/validation/execution_tests.rs` に追加（最新コミット 2cee7f1a994652d0ae0c0c3e83eac8b14bdefbd7、blob 29491743bfc33937e3270df41c9ecd1c426aca68）。UT-019の全Debugビット照合ヘルパーをテスト限定で共有するため `finite_tests.rs` の可視性のみ変更（コミット 881af147dec66016341a3e350fa30d183a82807b、blob 9f6cdcb0eaba4ceef6279272deb60448b17c85d4）。暫定テスト仕様（blob 3bf4b50f696cb7fe8a58f5e2cc4537422d727178）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、既存Reference lib（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、E1実行テスト（blob 899b68578e1f44ff396719b4e16d93298bc44789）を参照。
- IT-009はBasic 3 Strip位置×3非有限値の9変種、IT-010はGSR 3変種、IT-011は正常3 Strip後の固有NaNペイロード・符号付きゼロの原本保持1変種、IT-012はBasic/GSRの既存Solver配列長assertを局所入力コピーで実際に発生させる4変種。合計17変種。異常Debug返却後の有限値検査で停止し、異常Stripの正常完了通知および後続実行・集約を行わないことを検査する。panic時には当該StripのDebug未返却を後処理/通知の不発生で確認する。
- テストのみのbefore_solve/after_solveフックおよび所有する異常Stripと診断情報の契約を暫定テスト仕様第4.3.2節に追記（コミット ff64e7619f094156c23a671348284d0629ed2d7b、blob b2e408ea0ead96d4885d06bc0a806f3a3d2689b8）。本番Solver内部・assert・公開Solver API・既存snapshot・CIは未変更。Workerのpanic捕捉・通知・復旧およびGPU転送禁止は後続工程で検証する。
- RV-04-02先行テストコード31/31（UT19件、IT12件）作成完了、Phase 1自動テスト31/117。validation/mod.rs・製品API・観測境界未作成のため未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。Windows追加ビルドなし。HLDocS正式文書化保留。次はRV-04-03（Worker・要求管理UT/ITの先行作成、暫定テスト仕様第5章）。

## RV-04-03-A FIFO・要求置換テスト先行作成（2027-01-02）
- 利用者OKによりUT-020～025を `reference/crates/sansacloth-reference-viewer/src/execution/request_tests.rs` に登録（コミット 6a64cdaba9736548cb089b6e2ad0463924231ccd、blob d694a9533cfe5c9e209bbb30a6e2303d70293ba2）。暫定テスト仕様第5.1節（blob b2e408ea0ead96d4885d06bc0a806f3a3d2689b8）、暫定設計第2/6章（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、既存Workspace（blob 5bc873bf5438e6c26ebd1da2779290de65df5c6e）、共通実行テスト（blob 29491743bfc33937e3270df41c9ecd1c426aca68）を参照。
- FIFO空/単数/複数、R1保持とR2/R3→R4待機内置換、保持必須要素1件/複数、7条件の独立否定＋正対照、4待機要素の非空15部分集合、実行中置換8条件×待機破棄有無16変種を検査。中断フラグ設定とactive解放は別。要求組ごとの事実入力と実際の置換判定を区別し、汎用依存グラフや公開置換APIを追加しない。暫定内部契約をテスト仕様第5.1.1節に記録（コミット 563c842a3774e0f1dddbf24395e1f1270544ddaa、blob 3cc500d58e1a76d8a8850710a841046c5ec085cd）。
- RV-04-03先行テスト6/27（UT12、IT15のうちUT-020～025）、Phase 1自動テスト37/117。Viewer crate/実行管理モジュールは未作成、Workspace未変更、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。次はRV-04-03-B（UT-026～031 結果採用・終端・中断フラグ・終了）。既存Solver・CI・正式HLDocS文書化は未変更。Windows追加作業なし。

## RV-04-03-B 結果採用・終端・終了テスト先行作成（2027-01-02）
- 利用者OKによりUT-026～031を `reference/crates/sansacloth-reference-viewer/src/execution/request_tests.rs` に追記（最新コミット 4fbae2ab7d4a319f67cc85a67db529a4860d6d82、blob 86d3a6bc3882e374b3685ec800f1e3d51694b6f4）。暫定テスト仕様（blob 3cc500d58e1a76d8a8850710a841046c5ec085cd）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行UT-020～025（blob d694a9533cfe5c9e209bbb30a6e2303d70293ba2）を参照。
- 置換済みCompleted不採用・中断成功/不成立・旧通知遅延、独立保持要求の採用、異常/未知/未送信/Case不一致/重複通知、状態遷移・要求専用フラグ、終了受付/待機破棄/停止を検査。通知の識別・分類を受信境界へ投入し、実Solver結果の仮造は行わない。失敗payload・実チャネル・再描画・実Worker終了/joinはITで検証。中断理由はGUI保持、置換後に終了受付した場合はShutdownに更新する暫定境界。テスト仕様第5.1.2節にAPI契約を記録（コミット 39856a5d22e758d8721b85b0af2a4bc676247297、blob 4065ca809c003fe79596afaa8b7ac1c131fca611）。
- RV-04-03先行テスト12/27（単体UT-020～031すべて）、Phase 1自動テスト43/117。Viewer crate・機能実装未作成、Workspace未変更、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。次はRV-04-03-C（IT-013～016、単一Worker/FIFO/通知/非ブロッキング受信、以降IT-017～027を段階化）。既存Solver・CI・正式HLDocS文書化は未変更。Windows追加作業なし。

## RV-04-03-C Worker通信・逐次実行テスト先行作成（2027-01-02）
- 利用者OKによりIT-013～016を `reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs` に登録（コミット f0a42f7a7705feecb08cc39e5bb3ae160a7a8b32、blob 6150c5ceddf4e6b243d3dd02bd711413eebf7114）。暫定テスト仕様（blob 4065ca809c003fe79596afaa8b7ac1c131fca611）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行要求UT（blob 86d3a6bc3882e374b3685ec800f1e3d51694b6f4）、共通ケース実行IT（blob 29491743bfc33937e3270df41c9ecd1c426aca68）を参照。
- IT-013は単一専用Workerの3要求逐次実行、終端送信済みGUI未受信時の送信禁止。IT-014はBasic/GSR同一チャネル・進捗/終端通知・Wake・実結果と直接呼出しの同値。IT-015はStrip確定実行境界の保留中の非ブロッキング受信・登録と通知Wake、空ポール時の追加Wakeなし。IT-016はR1保持と待機R2/R3→R4完全置換の実送信/実実行R1→R4のみを検査する。実行境界は既存任意コールバックを利用しSolver内部停止や偽のSolverは追加しない。mpsc同期待ち・30秒は停止防止ガードで性能要件ではない。
- 暫定ExecutionController/通知payload/実操作観測契約をテスト仕様第5.2.1節へ追記（コミット 65a9e9b24ec94b5b292be9852afaef5cbbf8828a、blob b2c2ab4bbceb413b6b68b4119855603e70bca86e）。既存Workspace、Solver、CI、正式HLDocS文書化は未変更。RV-04-03先行テスト16/27、Phase 1自動テスト47/117。Viewer crate・機能実装・観測境界未作成、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測、Windows追加作業なし。次はRV-04-03-D（IT-017～020 協調中断・不成立・旧終端競合）。

## RV-04-03-D 協調中断・旧終端競合テスト先行作成（2027-01-02）
- 利用者OKによりIT-017～020を `reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs` に追記（コミット 0842948d2ea987a003eb7f1aad7c11187ce36a11、blob be462d12bccc734964b860a438ac9ac67d119c48）。暫定テスト仕様（blob b2c2ab4bbceb413b6b68b4119855603e70bca86e）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行Worker通信IT（blob 6150c5ceddf4e6b243d3dd02bd711413eebf7114）を参照。
- IT-017 Basic 0/3 Strip境界2変種、IT-018 GSR単一1変種、IT-019 完全置換7条件個別否定×両系統14変種、IT-020 両系統×旧結果確定後送信前/送信済みGUI未受信/正規受信後の3競合順6変種、合計23変種。実行確定済みStripの完了、後続停止、Cancelled/Completed識別、終端受信後ののみ次送信、旧Completed不採用と独立保持要求採用を検証する。BeforeTerminal観測を追加しmpscで同期。実Solver内部は保留/変更せず、CaseCompleted以後のCancel無効と既存コールバック境界を維持する。
- テスト用暫定契約を第5.2.2節に記録（コミット 3d8f15adfee70110996219a5d9877251fe32929e、blob 98d4bb07d50baa56b85234eee06d764439d2d1cf）。RV-04-03先行テスト20/27、Phase 1自動テスト51/117。Viewer crate・製品API・観測境界未実装、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-03-E（IT-021～023 Worker異常・復旧）、その後RV-04-03-F（IT-024～027 Worker終了）。

## RV-04-03-E Worker異常・復旧テスト先行作成（2027-01-02）
- 利用者OKによりIT-021～023を `reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs` に追記（コミット 914710cf1c9dcfd6de11d5230172db495866d8c6、blob a698f90b4a5ce5608f9d5638bf105824c93d0142）。暫定テスト仕様（blob 98d4bb07d50baa56b85234eee06d764439d2d1cf）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行Worker IT（blob be462d12bccc734964b860a438ac9ac67d119c48）、共通ケースIT（blob 29491743bfc33937e3270df41c9ecd1c426aca68）を参照。
- IT-021は協調中断および5異常分類×Basic/GSRの12変種、IT-022は実要求コールバックpanic×両系統2変種、IT-023は実Workerスレッドpanic・チャネル切断・手動再生成×両系統2変種、計16変種。型付き失敗通知・診断原本のビット保持・同一Worker復旧とWorker自体の異常終了を区別し、再試行なし、新規要求のみ受付を検査する。異常分類注入は通信伝播試験用で、実Solver異常検出は先行共通ケースITで別途検証する。実正常結果の捏造なし。
- 暫定内部契約をテスト仕様第5.2.3節へ記録（コミット 37ea5e4a64fd817c551dd6d5182b9084c568b9fd、blob f096a54d4a6762d1477e9b08ea0c8a46ddeaad0e）。RV-04-03先行テスト23/27、Phase 1自動テスト54/117。Viewer crate・製品API・観測境界未実装、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化は未変更、Windows追加作業なし。次はRV-04-03-F（IT-024～027 Worker終了・競合）。

## RV-04-03-F Worker終了・終端競合テスト先行作成（2027-01-02）
- 利用者OKによりIT-024～027を `reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs` に追記（コミット 2891f93770a9838ad784627c9897306f89aedd98、blob 5f7760014274999fbefcca70eec17ff0c17bbb5c）。暫定テスト仕様（blob f096a54d4a6762d1477e9b08ea0c8a46ddeaad0e）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行Worker IT（blob a698f90b4a5ce5608f9d5638bf105824c93d0142）、要求管理UTを参照。
- IT-024待機中終了2変種、IT-025 Basic先頭/中間Strip終了2変種、IT-026 GSR単一Strip終了1変種、IT-027正常終端競合6変種＋異常切断競合4変種、計15変種。実Shutdown送信1回、待機破棄、実行確定済みStrip完了、後続停止、終了中Completed不採用、Stopped、実スレッド終了とjoinを検査する。実Worker異常終了直前の終端送信有無を区別し、未送達を成功扱いせず、既送信通知を破棄しない。
- 暫定受信・join契約をテスト仕様第5.2.4節に記録（コミット a4c03e8a3526e8718c98a224bca8b5accb0914e1、blob 8f903df628dbe03e6311156a733560b5105d6fe5）。RV-04-03先行テスト27/27（UT-020～031、IT-013～027）、Phase 1自動テスト58/117。RV-04-03先行作成完了。Viewer crate・製品API・観測境界未実装、未接続・未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04（Stage・CP・Dirty Flag・幾何・カメラ・断面のUT/IT）。

## RV-04-04-A Stage表示・原本と派生データテスト先行作成（2027-01-02）
- 利用者OKによりUT-032～038を `reference/crates/sansacloth-reference-viewer/src/display/stage_tests.rs` に登録（コミット 0d9ec55a98fa1f5a35b9f56ac34c3f8c85fe2658、blob a56c0c3ed30b5851727994467a10545abaa0af40）。暫定テスト仕様（blob 8f903df628dbe03e6311156a733560b5105d6fe5）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、既存Solver（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）、先行入力/実行/有限値テストおよびFixtureExchangeを参照。
- Basic/GSRの生成入力と相異なる合成Debugを用い、全7 Stage/全CPの位置参照と付帯情報の対応、未取得とゼロの区別、Body/Cloth線分の分離、取得済み選択CP・重力情報、f64原本保持と描画境界f32変換、正常採用結果のみの表示受付を検査する。異常座標/離隔NaN・±Inf、取消、不採用、panicは正常表示へ渡さず、異常診断原本は保持する。実Solverを呼ばず実描画の表現品質を先行固定しない。
- 暫定内部境界を第6.1.1節へ記録（コミット ea5f54bfd7b39c2e9650ab72df2475d36a676590、blob af5849deac1ecbaa6f404d3fe6fb8d6b0156e3a6）。RV-04-04先行テスト7/53、Phase 1自動テスト65/117。Viewer crate/製品API/接続モジュール未作成、未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04-B（CP選択・共有表示状態UT-039～048）。

## RV-04-04-B CP選択・共有表示状態テスト先行作成（2027-01-02）
- 利用者OKによりUT-039～048を `reference/crates/sansacloth-reference-viewer/src/display/selection_tests.rs` に登録（コミット ce21d7d6daff41ecc8ea96d3b63994bd81d8e9d9、blob 2107969a460697aa14bf411d269b71f90154665d）。暫定テスト仕様（blob af5849deac1ecbaa6f404d3fe6fb8d6b0156e3a6）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、前工程Stage合成fixtureを参照。stage_tests.rsはfixtureのテスト内共有用可視性のみ変更（コミット ce9e645e5ae8d933ec7607da0233a1df44524f8c、blob 6990510f720367cc2578e732da83e6b5c3591a31）。
- Case＋Stable IDの単一選択、全Stage/同一Case再計算/固有状態変更時の保持、別Case/CP消失時の解除、実CP・投影CP以外の除外、論理pixel距離半径内（境界含む）と3D深度/Stable IDによる順位、2D深度なし、表示可否・遮蔽設定連動、断面外選択保持、3D/2D/同時表示の領域・Inspector/設定切替時の原本/状態保持を検査。選択半径5はテスト用、実値・視認性・遮蔽手法・描画操作は後続評価。断面候補は合成入力、実断面演算なし。
- 暫定内部境界を第6.2.1節へ記録（コミット d788040df16c7a1ab7ab6039dd602c268bae763d、blob 447a2733661cc1e5e93f031b011c40b46be63496）。RV-04-04先行テスト17/53、Phase 1自動テスト75/117。Viewer crate/製品API/接続モジュール未作成、未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04-C（Dirty Flag・更新状態UT-049～052）。

## RV-04-04-C Dirty Flag・更新状態テスト先行作成（2027-01-02）
- 利用者OKによりUT-049～052を `reference/crates/sansacloth-reference-viewer/src/display/dirty_tests.rs` に登録（コミット d58e5d27bcccad901bac39b4e631ac2257aa251b、blob c7282147100e081bd1e9b227013acd8fea04b21e）。暫定テスト仕様（blob 447a2733661cc1e5e93f031b011c40b46be63496）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、Stage/CP先行テストを参照。selection_tests.rsのViewerState fixtureのテスト内共有可視性のみ変更（コミット d55ffb7dd95e562274240a49edbc6d27d1f50665、blob 11a2389cc531ccf28520de3e5dfd734e12009436）。
- 状態変更15種の独立依存集合と複合変更、初期全14タスクの成功/失敗/依存先待ち、非表示中の更新保留・最新共有状態と再表示時の重複なし更新、GUIフレーム要求と3D描画およびRequest IDの独立性を検査。Body/Cloth/Overlay・描画資源データ・対象ストレージ/描画を暫定分離する。変更分類は上流入力事実、更新結果は単体の成功/失敗入力であり実GL・実描画・実Solver再実行経路の観測は後続IT/WT。旧snapshotの再生キューや非同期Revisionは追加しない。
- 暫定内部境界を第6.3.1節に記録（コミット 107cb36afd0feeaf90d81b4fb991e8fa46c27363、blob 6a5b92cf9f1ee6c29372ce8242c93edb9e9b4345）。RV-04-04先行テスト21/53、Phase 1自動テスト79/117。Viewer crate/製品API/接続モジュール未作成、未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04-D（共有状態・表示連動IT-028～034）。

## RV-04-04-D 共有状態・表示連動テスト先行作成（2027-01-02）
- 利用者OKによりIT-028～034を `reference/crates/sansacloth-reference-viewer/src/display/integration_tests.rs` に登録（コミット 05cb2d73af2c9f5c077e47e8cf5e1c294c947046、blob 2c2663767599efedbff315065ed0d0bfdb3d9dab）。暫定テスト仕様（blob 6a5b92cf9f1ee6c29372ce8242c93edb9e9b4345）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行Stage/CP/Dirty Flag/Workerテストを参照。
- 実共通ケース結果と実Worker/GUI採用経路、Applicationの表示操作と実更新処理、3D/2D Projection/Inspectorの提出直前payloadを観測する結合テスト。全Stage連動、実マーカークリック、同一Case再計算・旧Completed不採用・別Case採用、非表示中更新保留、個別依存更新、異常診断保持と正常描画経路からの除外、表示項目の独立ON/OFF・未取得値を検査する。別CaseのFailedは直前正常採用結果と診断を分離する暫定契約。外部GL/Painter提出のみテストsinkに代替予定、CPU派生や結果採用は模擬しない。実Worker/実GLは現時点で未実行。
- 暫定Application/観測境界を第6.4.1節へ記録（コミット 17cd7fe0ac1256508316e9591bf5524e04d81082、blob c2ae60609a8056b60df18a23d5dfd23874ba37b8）。RV-04-04先行テスト28/53、Phase 1自動テスト86/117。Viewer crate/製品API/接続モジュール未作成、未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04-E（カメラ・座標変換UT-053～058）。

## RV-04-04-E カメラ・座標変換テスト先行作成（2027-01-02）
- 利用者OKによりUT-053～058を `reference/crates/sansacloth-reference-viewer/src/display/camera_tests.rs` に登録（コミット 7f548c43db86fc69fc28feed3b58ecbf5291bd0c、blob d48683f0da1aad6070f561e4c69683674b139ada）。暫定テスト仕様（blob c2ae60609a8056b60df18a23d5dfd23874ba37b8）、暫定設計（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）、先行CP選択/表示連動テストを参照。
- 透視/平行投影の独立座標解・同一描画行列/CPU Picking、Orbit/Pan/ズーム、六方向視点と極のup、Body/現在Stage Cloth Fit・選択CP注視、初回のみ自動Fit、領域/原点/DPI変換と無効入力拒否を検査。視点名、極のup、右手系yaw、2D pan中心、論理/物理pixel規約を暫定内部契約として具体化。実描画の感度・余白・DPI丸め・FBO上下・深度詳細は後続評価とし、合成fixtureを使いSolverを実行しない。
- 第7.1.1節へ暫定契約を記録（コミット 5357d1eefe7327ebf2a5964eea2c400c847d3c2f、blob ce1e6a7135ceae2eee5a007f3d8be508dd3fb9ec）。RV-04-04先行テスト34/53、Phase 1自動テスト92/117。Viewer crate/製品API/接続モジュール未作成、未コンパイル・未実行、新規合格件数0、カバレッジ未計測。既存Solver・Workspace・CI・正式HLDocS文書化未変更、Windows追加作業なし。次はRV-04-04-F（断面座標・投影・許容誤差UT-059～064）。

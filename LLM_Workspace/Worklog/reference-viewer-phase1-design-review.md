[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 設計統合レビュー

# Reference Viewer Phase 1 設計統合レビュー

2026-12-26 / RV-02-37（2026-12-28 完了承認）

本書はRV-02-01～36の利用者承認済み設計を統合したレビュー資料であり、HLDocS正式specではない。正式設計書の登録前に未確定事項を確認する。要件正本を変更せず、新規判断を確定事項として扱わない。

## 1. 対象と責務（RV-02-01～04、10、30）

Phase 1は既存FixtureからRust Reference Solverを直接実行し、BodyとCloth Stripの初期・中間・最終状態を3D/2D断面で観察する独立ツールである。Basic ExchangeとGSR-007Lを対象とする。物理時間発展、任意mesh topology、Runtime LOD、Solverの代替は対象外。表示操作でSolverを再実行しない。

既存Cargo Workspaceに独立crateを追加する。依存方向はViewer → reference → core/fixture（fixture → core）。既存Solverアルゴリズム、公開API、交換JSON形式、既存期待値を変更しない。検証実行はGUI・描画なしでも利用できる。新規共通crate、プラグイン、動的ロード、workflow-ide-framework専用統合は先行実装しない。

## 2. モジュール構成（RV-02-08、31）

```text
reference/crates/
  sansacloth-reference/
    src/validation/
      mod.rs
      basic.rs
      gsr_007l.rs
  sansacloth-reference-viewer/
    Cargo.toml
    src/
      main.rs
      lib.rs
      app.rs
      state.rs
      execution.rs
      display.rs
      section.rs
      picking.rs
      camera.rs
      render/
        mod.rs
        view3d.rs
        view2d.rs
      ui/
        mod.rs
        controls.rs
        inspector.rs
    tests/
```

validationはFixture変換・Solver固有設定・ケース実行・結果集約を受け持つ。main/appは起動と全体制御、stateは共通状態、executionはWorker・要求管理、displayは表示派生データ、sectionは断面幾何、pickingは選択判定、cameraはカメラ、renderはGPU/2D描画、uiは操作・Inspectorを担当する。役割の分離を保ち、規模に応じてファイル分割は調整可能。将来用空モジュールは作らない。

## 3. ケースとFixture（RV-02-07～14）

| 系統 | ケース数 | Strip/CP | Query | 既存条件 |
|---|---:|---|---|---|
| Basic Exchange | 30 | 7×21 | メッシュ、UV重心補間、最初に該当する三角形の幾何法線 | 平面初期Cloth、代表長0.10m、重力scale 0.1、reach 0.02m、衝突許容0m、supported_strip全true、SR-003片端・他両端 |
| GSR-007L | 36 | 1×9 | 解析Query | 法線方向0.015m初期offset、中央点-0.025m追加変位、代表長0.10m、scale 0.1、reach 0.02m、衝突許容0.005m、supported_strip全true、片端/両端、初期Contact全false |

計66ケース。GSRのFull Stage/Integrated snapshotは同じ36ケースの異なる出力である。既存生成処理を再利用し、メッシュQueryはexampleからreference crateへ共通化する。探索順、許容誤差、計算条件を保存する。FixtureはSolver固有アルゴリズムに依存しない。

内部識別は検証系統＋構造化条件。BasicはScenario/Gravity/Conformity、GSRはBody形状/Support Layout/Gravity/Conformity。既存Case ID文字列は表示・出力用に分離しGSRの既存2表記を出力先ごとに保存する。離散条件は列挙型とし入力生成時に数値へ変換。Request IDとケース識別は別。

### GSR-007L識別規則（RV-02-37 利用者承認A案）

- 各ケースの単一Stripに共通入力上のStrip ID 0を割り当てる。9 CPのStable IDは既存検証コードの0～8を維持し、Strip Orderも入力配列順の0～8とする。Strip ID 0は共通入力側の割当であり、既存Solverやsnapshotへの属性追加は行わない。
- Viewer標準Case IDはFull Stage形式（Conformity 0.0/0.5/1.0に対してC0/C05/C1）とする。例: `GSR-007L-convex-both-G1-C05`。Integrated出力では既存のC0/C5/C10を維持する。内部の構造化ケース識別とCase＋Stable IDによるCP選択規則は変更しない。
- 既存検証コード、snapshot出力形式および期待値は変更しない。

SurfaceQuery traitと既存ジェネリック境界を維持し、Query方式は呼出境界で分岐する。trait objectを導入しない（RV-02-11の先行C案は撤回済み）。表示形状とSolver Queryを分離する。

## 4. データ構造・所有権（RV-02-04、12～16、24、32）

以下の型名は基本構造案でありRust宣言・シグネチャは固定しない。

| 概念 | 保持情報 |
|---|---|
| CaseDescriptor | 検証系統・構造化条件 |
| BodyInput | 解析形状・姿勢・表示メッシュ・Query方式識別 |
| ControlPointIdentity | Stable ID、Strip ID、Strip Order、入力配列対応 |
| StripInput | Strip識別、既存ReferenceSurfaceSolverInput、CP対応 |
| ValidationCaseInput | CaseDescriptor、BodyInput、Strip群、既存ReferenceSolverSettings |
| StripResult | Strip識別、CP対応、ReferenceSurfaceSolverDebug |
| ValidationCaseResult | 対応する入力へのArc参照、Strip別結果 |

ケース入力全体を変更不可のArcで共有。個別CP/StripのArc化や部分コピーオンライトは行わない。Queryは実行時に生成し必要データを借用、同一ケースのStripで共用。結果は独立所有し入力との対応を維持する。入力変更は新規入力生成で扱う。最終結果やStage座標を重複保持しない。Request ID、UI、GPU資源は検証データ本体とは別。原本・断面幾何演算はf64、GPU/画面描画境界でf32に変換する。座標X右/Y上/Z前、長さm。

## 5. 共通入力・実行API（RV-02-13～16、33～34）

系統別入力生成と統一入力生成を設け、統一側は振り分けのみとする。既存Fixture validateを再利用し、不足する入力検証を追加。Resultで最初のエラーを返し、入力不正時はSolver未実行、分類と対象識別を保持する。自動補正・全エラー収集は行わない。

共通ケース実行APIが入力生成、検証、Query準備、Strip ID順の逐次solve_with_debug、結果集約を担当する。細粒度実行APIは内部に保持。Viewer・回帰テスト・将来CLIは共通経路を利用できる。RV-02-09/13/16の呼出側実行・集約方針はRV-02-33で更新済み。

任意の単一同期コールバック（名称仮）は次の順で通知する。

```text
CaseStarted → InputGenerated → QueryPrepared
  → StripStarted → StripCompleted （各Strip）
  → CaseCompleted
```

読み取り専用参照、Continue/Cancel。CaseCompleted後のCancelは無効。Completed/Cancelled/Failedは戻り値で区別し、中断した部分結果は正常なケース結果として返さない。入力・順序・結果はコールバックから変更不可。共通APIはGUI・スレッド・AtomicBoolに依存しない。通常実行では省略可能。Solver中の強制停止は行わない。既存assertを保持し、入力生成エラー・実行エラー・結果異常を区別する。

### NaN/Inf必須停止（RV-02-37 利用者承認B案）

- 各Stripのsolve_with_debug完了直後に取得済み全Stageの数値結果を有限値検査する。NaNまたはInf検出時は後続Stripの実行を停止する。Solver内部のStage割込み・アルゴリズム変更は行わない。
- 取得できた異常結果は診断用に原本のまま保持し、発生Stage・Strip ID・CP ID・対象項目を通知する。正常なケース結果として扱わず、不正座標をGPUへ渡さない。異常を補正・隠蔽しない。
- Solver内部でpanicが発生した場合は既存のWorker異常処理に従う。返却されなかったStage情報を推測・復元した扱いにしない。一般異常検出機構はPhase 3とする。

## 6. Worker・要求管理（RV-02-17～20、35）

GUIが操作・FIFO・要求送信・結果採用・派生データ・GL描画を担当し、起動時に生成する単一専用Workerが共通ケース実行APIを呼ぶ。std::thread、std::sync::mpsc、Arc、JoinHandleを利用する。

GUI→WorkerはExecute/Shutdown。Worker→GUIはStarted/Progress/Completed/Cancelled/Failed/Stopped（名称仮）。進捗と結果は同一通知チャネルを使い、Debug全体を進捗に含めない。正常通信経路では要求の終端通知は一度。GUIは非ブロッキング受信し終端受信後に次要求を送る。通知時にegui再描画を要求し、待機専用常時描画は不要。

FIFOが基本。後続により目的が完全置換され、後続が完全入力を持ち、先行結果に依存せず、先行要求の個別実行・結果保持が不要で、他要求からの依存がない場合のみ先行要求を破棄できる。残存FIFO順は維持。Phase 1は独立再計算の置換に限定して汎用依存管理を作らない。待機最大1件とは規定しない。

実行中要求も同条件に限り要求単位Arc<AtomicBool>で協調中断。コールバック境界で確認し実行中Stripは完了させる。GSR単一Stripの内部中断不可。GUIはRequest ID等により置換済み結果の上書きを防止し、中断成否と結果採用を独立判定する。単純な最新IDだけの採用判定は完全置換可能な表示要求に限定する。

要求単位catch_unwindで捕捉できるpanicをFailedとし、健全性を維持可能な場合にWorker継続。Worker異常終了はチャネル切断・スレッド終了状態で検出し、手動再生成を可能とする。自動再試行なし。panic=abort等は捕捉対象外。この方式は検証Viewer向けで、本番Solverの自動復旧方針を規定しない。

終了は新規受付停止→待機破棄→終了通知→実行中Strip完了待ち→Worker終了→join。置換中断と終了中断を区別し、強制停止なし。長時間停止時は終了遅延の可能性がある。

## 7. Stage表示とUI状態（RV-02-04、21～25、32）

既存ReferenceSurfaceSolverDebugの実フィールド対応（lib.rs確認済み）:

| Stage | 位置参照 | 付帯情報 |
|---|---|---|
| Initial | initial_positions_m | 入力側Anchor等 |
| Support | initial_positions_m | support |
| Bridge | bridge_positions_m | Stage固有の取得済み情報のみ |
| GravityResponse | gravity_positions_m | 同上 |
| ConformityResponse | conformity_positions_m | 同上 |
| CollisionResponse | collision_positions_m | 同上 |
| Final | final_result.positions_m | final_result内のsurface_references、surface_positions_m、surface_normals、separation_m、support |

中間Stageに存在しない法線・離隔・Contact等はゼロやFinalで補完しない。入力ContactとSolverが導出した値を混同しない。補間・近似・実CP・未取得を区別し、平滑化・Strip間の補正・接続生成・面生成をしない。

egui標準パネルで3D/2D単独・同時表示、領域調整、Inspector・表示設定の表示切替を行う。Viewer ApplicationがStageとCP選択を共通管理し、カメラ・断面等は固有状態として分離。レイアウト変更で検証状態を初期化しない。

CPはCase識別＋Stable IDで単一選択し、3D/2D/Inspectorで共有する。実CPと実CP投影点のみ選択可。補間点・断面交点・Body断面点をCP扱いしない。同一ケース再計算・Stage・カメラ・断面・パネル変更時は対応CPが存在する限り維持。別ケース・CP消失時は解除。断面外でも選択保持し存在しない点を描かない。

スクリーン座標の論理ピクセル距離で判定し、選択可能対象の最短距離→同距離なら3Dの手前→Stable ID順。3D/2Dの座標変換を分離し距離判定は共用。遮蔽時の選択可否と表示設定を連動させる。GPU Picking・空間インデックスは先行導入しない。

### Phase 1表示機能範囲（RV-02-37 利用者承認A案）

- Body Surface、Cloth Strip、実CP、Stage切替、3D・2D断面、ワイヤーフレーム、Anchor・支持判定、取得済み法線、入力重力方向、選択CP座標・取得済み離隔距離をPhase 1で提供する。
- 取得できない値は未取得として扱う。初期形状の重ね表示、詳細比較・数値差分、一般異常検出・強調表示は後続Phaseとする。致命的なNaN/Infについては第5章のStrip完了時検査を適用する。

## 8. 3D・2D表示（RV-02-05～06、26～29）

3DはOrbit Camera、透視/平行投影、回転/Pan/ズーム、六方向視点、Fit、選択CP注視。初回のみ自動Fitしケース・Stage・再計算・パネル変更でカメラ状態を維持。操作案は左クリックCP、右ドラッグ回転、中ドラッグPan、ホイールズーム、FキーFit、Viewメニュー視点/投影切替。

2DはSection（幾何学的断面）、Projection（正射影）、Combined（区別して同時表示）。任意断面とXY/YZ/XZプリセット、原点・単位法線・平面内U/V軸で表現。位置・方向の数値指定、3D断面平面表示、縦横原則同一縮尺。操作案は左クリック選択、中ドラッグPan、ホイールズーム、FキーFit、位置スライダー・数値入力、方向プリセット・数値入力。

Body解析形状と三角形メッシュの両断面方式、必要時のみ両方生成・比較し生成元と近似/厳密を区別する。ClothはStrip線分と平面の交差。断面なし・点・線分・共面三角形を区別し共面内部辺を外周と誤表示しない。投影を接触・貫通判定に用いない。

断面交差許容誤差は暫定的にepsilon=max(epsilon_abs,L*epsilon_rel)、LはBodyと初期Cloth包含AABB対角線長（同一入力全Stage共通）。Solver衝突、断面交差、解析断面近似、CP選択許容誤差は独立。元CP座標は補正しない。精度・近似・重複排除・解像度はテスト条件および実描画結果を確認して調整する。

## 9. 描画基盤（RV-02-01～03、22～23、36）

既存Workspace edition 2024/resolver 2。eframe/egui 0.38.1、three-d 0.19.0、glow 0.17系を採用基準とし既存glam 0.30（lock 0.30.10）、serde 1（1.0.229）、serde_json 1（1.0.151）を維持。eframe default-features=false、glow/default_fontsを基本としRenderer::Glowを選択。three-d default-features=false、window/egui-guiなし。型再exportを優先、cgmath型は描画境界に限定。Rust 1.95以上、Windows OpenGL 3.3を確認する必要がある。

GUIスレッド上でeframeのGLコンテキストをthree-dに共有し、FBOへ3D描画してeguiへ色textureを登録する。CPU画像転送は通常表示では行わない。色textureを一度登録し同じ名前のストレージをサイズ変更時に再確保。登録後所有権はeframe側、Viewer/three-dで重複解放しない。FBO引渡し・返却、深度attachment、GL状態復元、リサイズと終了時の資源寿命は実装・テストで確認。2Dはegui Painter。

Dirty Flagで派生データ生成、GPU資源更新、描画を区別。Solver結果、Stage、カメラ、断面、選択、設定、領域サイズ等の依存関係に応じて必要な処理のみ更新。成功時のみフラグ解除。非表示側の処理は停止・更新保留し再表示時に最新状態を反映する。GUIフレーム更新と3Dレンダリングは別。Request IDとは独立。

## 10. 要件照合・後続範囲（RV-01-01～19）

| 要件 | Phase 1設計への対応 |
|---|---|
| RV-01-01 | Live、Stage切替。Snapshot以降は後続 |
| RV-01-02～04 | 独立ケース実行と要求制御の基盤。入力編集/debounce/Continuous/Step等はPhase 2 |
| RV-01-05～06 | 履歴Phase 3、分岐Phase 4 |
| RV-01-07 | 入力手動変更Phase 2、シナリオPhase 4 |
| RV-01-08～09 | NaN/InfはPhase 1でStrip完了直後に全取得Stage検査・停止・診断保持・不正座標GPU転送禁止。一般異常検出機構はPhase 3 |
| RV-01-10 | 3D/2D・Stage・断面・選択、Body/Strip、ワイヤーフレーム、Anchor/支持判定、取得済み法線、重力方向。初期重ね・比較・一般異常検出は後続 |
| RV-01-11 | Stage切替基盤。比較機能Phase 3以降 |
| RV-01-12 | 既存Fixture再利用、外部入力Phase 5 |
| RV-01-13 | Snapshot・再現出力Phase 4 |
| RV-01-14 | 一括実行Phase 5 |
| RV-01-15 | CP選択・Inspector、座標・取得済み離隔距離。数値集計・履歴グラフPhase 3 |
| RV-01-16 | Workspace保存復元Phase 5 |
| RV-01-17 | 独立Rustアプリ、Windows先行、UI・描画分離 |
| RV-01-18 | 責務分離・共通実行API |
| RV-01-19 | 5 Phaseの段階計画を維持 |

要件削除なし。後続Phaseの空実装は作らない。

## 11. 後続工程への引継ぎ事項

機能境界に関する未確定事項は解消した。遮蔽と選択可否の判定原則は確定、具体実装はテストケースと併せて検討する。

実装・描画評価に委ねる調整事項:
- 表示色、透過、線幅、CPサイズ、法線表示、断面既定モード、数値表示、判定半径、操作感、パネルサイズ。
- 断面許容誤差初期値、サンプリング解像度、交差重複排除、共面外周抽出の具体方式。
- 型名、シグネチャ、エラー型、Dirty Flag粒度はテスト可能な構造を維持して具体化。
- Cargo依存解決、Rust版、GL動作、FBO完全性、色・上下方向・DPI、資源管理、再描画、回帰は未検証。数値精度のみでなく最終表示の観察性を評価する。

## 12. 工程完了条件と判定

RV-02は承認済み方針の統合と未確定の機能境界の確認、暫定設計書の登録をもって完了判定する。HLDocS正式文書化は別途保留し、開発工程の完了条件に含めない。RV-03で番号付き単体・結合・実機テスト仕様を定義し、RV-04でテスト実装、RV-05で機能実装、後続で描画・操作確認を行う。単体テストはカバレッジ100%要求を前提とする。実装前のビルド・描画成功は宣言しない。

2026-12-28 利用者承認A案: RV-02を完了とし、RV-03のテスト仕様作成へ移行する。本書をPhase 1の暫定設計書として使用する。第11章の後続確認項目は未検証のまま引き継ぐ。

## 13. 参照元

- [Reference Viewer 要件定義](../../docs/ja-JP/draft/specification/reference-viewer-requirements.md)（blob 3c333c4026ee473d69779cb7e2aa94b9533e6cea）
- [Worklog](./reference-viewer.md)（統合基準blob 07444e3c0c88efc1f21de0b40acc3c20956d96d1）
- [Reference Surface Solver](../../docs/ja-JP/draft/specification/reference-surface-solver.md)
- [Validation Fixtures](../../docs/ja-JP/draft/specification/validation-fixtures.md)
- [Runtime Simulation LOD](../../docs/ja-JP/draft/specification/runtime-simulation-lod.md)
- [Test Definition Model](../../docs/ja-JP/draft/specification/test-definition-model.md)
- [現行Reference実装](../../reference/crates/sansacloth-reference/src/lib.rs)（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）
- [GSR-007L Full Stage snapshot](../../reference/crates/sansacloth-reference/tests/gsr_007l_full_stage_snapshot.rs)（識別調査blob 6986f0bd23beaff3ff426fa42939621bfa816053）
- [GSR-007L Integrated snapshot](../../reference/crates/sansacloth-reference/tests/gsr_007l_integrated_snapshot.rs)（識別調査blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）
- RV-02-36調査記録の各公式API資料。

HLDocS main VERSION 0.6.1-previewは継続。前回のRV-01-20の例外は要件定義書のみ。正式生成経路にはspec本文テンプレートの必須範囲マーカー欠落、共通生成プロンプトのapply用required inputs再掲欠落等があり、正式仕様書への昇格は保留する。利用者承認A案により、HLDocS側の是正を待たず、SansaCloth側の設計・テスト仕様・テスト実装・機能実装・検証を継続する。設計書・テスト仕様書は暫定Markdownとしてdevelopで管理し、修正版利用可能後に確定済みの内容を維持して文書構造を適合させる。

---

[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 設計統合レビュー

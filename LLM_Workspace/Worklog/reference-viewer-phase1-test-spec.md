[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

# Reference Viewer Phase 1 テスト仕様（暫定）

2027-01-01 / RV-03-09 / 完了承認済み（RV-04移行）

## 1. 基本方針（RV-03-01 承認A案）

- Phase 1のみ対象。要件・承認済み設計を変更しない。HLDocS正式文書化は保留。
- 自動検証はBasic Exchange全30ケース、GSR-007L全36ケース（計66）。既存GSRの2種類のsnapshotは同一36ケースとして扱う。
- 単体、結合、既存回帰、Windows実機、目視を別の判定軸とする。目視は代表ケースで実施し、問題発見時に対象を追加する。全66ケースの目視は必須としない。
- 全テストに一意の番号、対象要件/設計、前提・操作、期待結果、判定根拠を付ける。パラメータ化テストは同一番号の下でCase IDまたは入力変種を識別し、個別結果を残す。
- 単体テストのカバレッジ100%を必須とする。対象・計測方法とGUI/GL実機検証境界は後続で具体化する。未計測・未実施をPASS扱いしない。
- 入力・既存期待値・交換データ形式を変更しない。テスト実行で正本snapshotを上書きしない。数値は既存の比較基準を再利用し、目視評価に根拠のない数値閾値を追加しない。
- 2026-12-30利用者指示: 承認済み設計に沿う計算系テスト仕様は個別承認を省略し承認扱いで進める。最終評価は実際の表現・観察性・操作性を重視する。計算検証・回帰・異常時停止・カバレッジ要求は維持し、未実施をPASSとしない。表示・近似の調整は実機描画で判断する。
- 判定はTest Definition ModelのPASS/FAIL/UNSUPPORTED/SKIPPED/ERRORを使用する。目視・測定結果は自動判定と区別し記録する。

## 2. テスト番号と作成範囲

番号は暫定仕様内の識別子とし、機能実装のRust型名・関数名を先に固定しない。

| 分類 | 番号接頭辞 | 対象 |
|---|---|---|
| 単体 | RV-P1-UT | 共通入力、実行制御、状態、幾何・表示変換 |
| 結合 | RV-P1-IT | 共通ケース実行、Solver、Worker、表示連動 |
| 回帰 | RV-P1-RT | 既存テストと全66ケースの結果互換 |
| Windows実機 | RV-P1-WT | 起動、GL、GPU資源、操作、終了 |
| 目視 | RV-P1-VT | 代表ケースの形状、観察性、操作感 |

入力生成・識別、共通実行・Query・異常停止の仕様を順次作成する。Worker・要求管理、Stage表示・表示状態・CP選択の仕様を追加する。幾何・回帰・実機・目視を追加する。テスト仕様統合とカバレッジ計測境界は第10章で確認する。

## 3. 入力生成・識別テスト（RV-03-02 承認済み）

対象: RV-01-01/03/12/17/18、暫定設計第3～5章。入力生成のみを行いSolverを実行しない。参照値は既存Fixture生成または現行snapshot生成コードの条件に由来し、試験対象API自身の生成結果をそのまま期待値にしない。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-001 | Basicの5 Scenario × Gravity 2 × Conformity 3を列挙 | 30ケース。重複・欠落なし。既存Case IDと構造化条件が1対1で対応。SR-001～005、C0/C05/C1、G0/G1を既存の順序 SR-xxx-Cxx-Gx で表記 |
| RV-P1-UT-002 | GSRの3形状 × Support Layout 2 × Gravity 2 × Conformity 3を列挙 | 36ケース。重複・欠落なし。形状convex/concave_shallow/concave_deep、both/one、G0/G1、C0/C05/C1の既存Full Stage Case IDと対応 |
| RV-P1-UT-003 | GSR全36ケースを両既存出力形式へ対応付ける | 同じ構造化条件にFull Stage C0/C05/C1、Integrated C0/C5/C10が対応。Viewer表示はFull Stage。両形式で36ケースずつであり別ケースとして加算しない |
| RV-P1-UT-004 | Basic全30ケースの入力を生成 | 各7 Strip、各21 CP、計147 CP。元FixtureExchangeのStable ID、Strip ID、Strip Order、位置、SurfaceReference、Anchor、Contactを保持。Strip ID順、Strip内はStrip Order順。CP対応が一意で欠落なし |
| RV-P1-UT-005 | Basic全30ケースのBody・Solver入力条件を照合 | Body頂点、三角形、UV、Domain、姿勢が既存Fixtureと対応。重力・Conformity・衝突許容値を維持。代表長0.10m、重力scale 0.1、reach 0.02m、全supported_strip=true。SR-003はOneEdge、その他はBothEdges |
| RV-P1-UT-006 | GSR全36ケースの入力を生成 | 1 Strip（ID 0）、9 CP。Stable IDとStrip Orderは0～8。uは0,0.20,0.25,0.375,0.5,0.625,0.75,0.80,1.0、v=0.5、Domain=1。初期位置は既存解析Query面位置＋法線×0.015m、中央CPのみ法線方向に追加-0.025m |
| RV-P1-UT-007 | GSR全36ケースのSolver入力条件を照合 | 先頭Anchor=true、両端条件のみ末尾Anchor=true、その他false。全Contact=false、全supported_strip=true。重力OFFはゼロ、ONは(0,-9.80665,0)、Conformity=0/0.5/1。代表長0.10m、scale 0.1、reach 0.02m、collision tolerance 0.005m |
| RV-P1-UT-008 | 各系統の個別APIと統一生成APIで同じ条件を生成 | 全66ケースで対応する入力の全項目が一致し、統一側の振り分けで条件や識別を変えない |
| RV-P1-UT-009 | 同一ケースを繰り返し生成し、別ケースも生成する | 同一ケースで入力値とCP対応が再現する。別ケースの同一Stable IDはCase識別で区別される。入力原本を変更しない |
| RV-P1-UT-010 | 入力検証境界に個別に不正変種を渡す（不正なSurfaceReference、非有限位置、重複Stable ID、配列対応不整合） | エラーを返す。分類および対象を識別でき、自動補正しない。Solverが実行されないことは結合テストでも確認する |

数値照合は同じ既存入力値の保持と生成処理の意味を対象とし、描画精度とは区別する。元の値との比較方法、異常変種の具体的な投入境界・型、不足分岐はテスト実装前に確認する。未対応の外部ファイル機能は先行実装しない。

### 3.1 テスト実装配置（RV-04-02-A）

- [identity_tests.rs](../../reference/crates/sansacloth-reference/src/validation/identity_tests.rs) にUT-001～003を先行作成。テスト関数名は各番号と対応。2027-01-02時点ではvalidation/mod.rs未作成のため、未接続・未コンパイル・未実行。合格扱いにしない。
- テストが要求する暫定Rust境界（製品実装はRV-05）: `basic_cases() -> Vec<CaseDescriptor>`、`gsr_007l_cases() -> Vec<CaseDescriptor>`。CaseDescriptorはBasic(BasicCaseDescriptor) / Gsr007l(Gsr007lCaseDescriptor)の構造化条件を持ち、PartialEqで照合可能とする。Basicは既存BasicExchangeScenario、GSRはGsrFixtureKindと既存GravitySupportLayout、共通のGravityCase/ConformityCase列挙型で構成。 `viewer_case_id(&self) -> String`、`gsr_integrated_case_id(&self) -> Option<String>`（BasicはNone）。名称はテスト契約上の仮決定、承認済み意味論を変更しない。
- 独立の条件表から全30/36ケースの期待識別を組み立て、構造化条件の欠落・重複・ID衝突を検査する。GSRは36件の各条件でFull Stage/Integrated両形式を照合し、合計66ケース。期待条件は既存FixtureExchangeおよび2種類のGSR生成コードに由来する。Solver未起動。
- 次にUT-004～010（入力生成・検証）、UT-011～019（Query/有限値検査）、IT-001～012（共通実行/診断停止）を作成する。テスト接続に必要な最小宣言は機能実装とは別管理する。

### 3.2 入力生成・検証テスト実装（RV-04-02-B）

- [input_tests.rs](../../reference/crates/sansacloth-reference/src/validation/input_tests.rs) にUT-004～010を先行作成。Basicは既存 `generate_basic_exchange` の全30条件、GSRは既存Full Stage生成コードとAnalyticFixtureSurfaceQueryの全36条件を独立参照とする。入力生成のテストではSolverを起動せず、snapshot生成処理は呼び出さない。
- 暫定テスト契約: `generate_basic_input(&BasicCaseDescriptor)`、`generate_gsr_007l_input(&Gsr007lCaseDescriptor)`、`generate_input(&CaseDescriptor)` はいずれも `Result<Arc<ValidationCaseInput>, InputError>`。 `validate_input(&ValidationCaseInput) -> Result<(), InputError>`。CaseDescriptorとその離散条件はCopy/Clone/PartialEq/Debug、ValidationCaseInput等はテスト比較・異常注入用にClone/PartialEq/Debugを想定する。入力の通常利用はArc全体の読み取り専用共有。
- `ValidationCaseInput` はcase、body、strips、settings（既存ReferenceSolverSettings）。Bodyはanalytic_fixture（既存AnalyticFixture）、transform（既存FixtureTransform）、query_kind（BodyQueryKind::Mesh/Analytic）、display_mesh（既存ExchangeBodySurface相当）。Basicのdisplay_meshは既存Exchangeの姿勢適用済み世界座標と照合し、transformは姿勢情報であり描画時に二重適用しない。GSRの表示メッシュ分割数は今回固定せず、Solver Queryには既存解析面を用いる。
- Stripはstrip_id、solver_input（既存ReferenceSurfaceSolverInput）、points（ControlPointIdentity配列）。CP対応はstable_id/strip_id/strip_order（u64）、input_index（usize）。UT-004/006は全CP対応を照合し、UT-005/007はBodyと既存Solver条件を照合。UT-008は個別/統一APIの全入力同値、UT-009は全66ケースの再生成・異なるケースを挟む生成・Case＋Stable ID識別および原本不変を確認。
- UT-010: Basic/GSRの正常入力からコピーを作り1変種ずつ入力不正を注入。u/vの範囲外・NaN/+Inf/-Inf、Domain不一致、位置3成分のNaN/+Inf/-Inf、Strip内およびBasicのStrip間Stable ID重複、位置/SurfaceReference/Anchor/Contact/supported_strip/CP対応配列長不整合の55変種。暫定InputErrorはkind、case、strip_id: Option<u64>、stable_id: Option<u64>。InputErrorKindはInvalidSurfaceReference、NonFinitePosition、DuplicateStableId、ArrayLengthMismatch。重複は入力順で後発の対象を識別、配列長不整合はStripを特定しCP IDはNone。対象値のビット表現・配列長・原本を確認し、自動修復をしない。Solver未実行の観測はIT-006へ引継ぐ。
- 型名・フィールド等はテスト記述に必要な暫定境界。承認済み意味論と既存Fixture/Solverを変更しない。入力テスト7関数は未接続・未コンパイル・未実行でPASSではない。

## 4. 共通実行API・Query・異常停止テスト（RV-03-03 承認済み）

対象: RV-01-01～04/08～09/12/17～18、暫定設計第3～6章。既存Solverの動作・公開APIを変えず、共通化される入力、Query、逐次実行、結果集約および有限値検査を検証する。実際のWorker通知・GPU転送は後続テストで検証する。

### 4.1 Query単体テスト

Basicの現行exporterのUV重心補間、探索順、幾何法線と許容値を基準とする。既存の分母絶対値1.0e-15以下の除外、重み各成分-1.0e-12以上の採用を維持する。GSRは既存AnalyticFixtureSurfaceQueryを使用する。以下の入力変種はテスト用であり、製品Fixtureの変更ではない。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-011 | 既知の非退化三角形で頂点・辺・内部UVをQuery | UV重心による3D面位置、頂点順の外積を正規化した幾何法線を返す。頂点法線の補間ではない |
| RV-P1-UT-012 | 折れ目を持つ隣接三角形の共有辺/頂点をQuery。三角形の格納順を入れ替える | 両方が許容範囲に該当する場合は最初の三角形を採用。格納順による法線選択が既存実装と一致 |
| RV-P1-UT-013 | UV重心分母が0、閾値以下、閾値超のケースと、重みが既存許容値の境界内/外の場合を検査 | 退化UV三角形の除外と採用/不採用が現行barycentricの条件と一致。除外後は後続三角形を探索 |
| RV-P1-UT-014 | 有効な同一SurfaceReferenceで現在位置を面法線の正側・面上・負側に変更 | 面位置・法線は同一、離隔は(current_position - surface_position)・normalの符号付き値に一致。現在位置変更に追従 |
| RV-P1-UT-015 | GSRの各解析形状で端点・中央・傾斜部のSurfaceReferenceをQuery | 既存AnalyticFixtureSurfaceQueryと面位置・法線・離隔が一致。表示用メッシュの近似値をSolver Queryに流用しない |
| RV-P1-UT-016 | Basic Queryへ誤ったDomainまたは該当三角形のないUVを直接渡す | 既存Query境界のassert/panic動作を維持し、架空の面位置等を返さない。通常の入力検証で排除できる不正はUT-010/IT-006で検証 |

#### 4.1.1 テスト実装配置（RV-04-02-C）

- [query_tests.rs](../../reference/crates/sansacloth-reference/src/validation/query_tests.rs) にUT-011, 012, 013, 014, 015, 016を先行配置する。既存Basic exporterおよびReference libを判定根拠とし、Solverを呼ばない。
- UT-011: 頂点・辺・内部の7点を両頂点順で照合。UT-012: 共有辺・両端点を両格納順で照合。UT-013: 分母4値×2頂点順、重み3成分×3境界値を検査し、無効候補に続く有効三角形の採用も確認。UT-014: 法線正側・面上・負側を接線方向変位付きで照合。
- UT-015: GSRの3解析形状についてu 9値、v 3値、符号付き離隔3値（243入力）を既存解析Queryと照合し、表示メッシュのコピーだけを移動させた場合についても同じ243入力を照合する。既存形状の恒等姿勢を使用。UT-016: Domain不一致とUV未被覆の2入力でpanicを確認する。
- テスト記述時の暫定内部APIは `ResolvedExchangeSurfaceQuery::new(&ExchangeBodySurface)`（既存世界座標のメッシュを借用）および `prepare_analytic_query(&BodyInput)`（具体型の既存 `AnalyticFixtureSurfaceQuery` を返す）とする。直接Query境界では退化UV候補を含めて試験できること。共通SurfaceQueryの意味論、既存汎用Solverの型境界および許容値は変更しない。
- テストの数値比較許容値1.0e-12は比較誤差用であり、UV採否閾値を変更するものではない。既存入力・snapshotは変更しない。validation/mod.rsへの接続と製品側APIは未作成、コンパイル・実行・カバレッジ計測は未実施。

### 4.2 共通ケース実行・結果集約

コールバックのイベント名は設計上の仮称。実装名を固定しない。実行順序・回数は観測可能なテスト用記録機構を介して確認し、観測のために本番Solverアルゴリズムを変更しない。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-IT-001 | 全66ケースをコールバックなしで実行する | 入力生成・検証→Query準備→Strip ID昇順の逐次solve_with_debug→集約。Basicは各7回、GSRは各1回。全246 Stripについて結果が対応し、Completedを返す |
| RV-P1-IT-002 | 全66ケースで常にContinueのコールバックを使用する | CaseStarted→InputGenerated→QueryPrepared→各StripStarted/StripCompleted→CaseCompleted。各ケースで順序・回数が一致し、通知なしの実行と数値結果が一致 |
| RV-P1-IT-003 | 完了結果の入力参照、全Strip、CP対応、Debugを照合する | 対応する入力Arcを参照し、Strip ID・CP IDと全取得Stageの配列が一致。入力原本を変えない。直接solve_with_debugを呼んだ結果と一致 |
| RV-P1-IT-004 | CaseStarted/InputGenerated/QueryPrepared/StripStarted/StripCompletedの各通知で個別にCancel（Basic複数Strip、GSR単一Strip） | Cancelを受けた境界以降の処理を開始しない。実行中Strip内では割込みせず、部分結果を正常結果扱いしない。Cancelledを返す。CaseCompletedは通知しない |
| RV-P1-IT-005 | 正常完了時CaseCompletedのみでCancelを返す | 既に完了した結果は取消さずCompleted。完了通知は1回 |
| RV-P1-IT-006 | 生成または入力検証の不正変種を共通実行境界から投入 | 入力生成/検証エラーとしてFailed、対象識別を保持。Solver未実行。正常結果・CaseCompletedなし |
| RV-P1-IT-007 | Query準備または実行の失敗をテスト境界で発生させる（捕捉可能panicは後続Workerテストへ） | 入力エラー、実行エラー、結果異常を区別。異常後のStripを実行せず、正常結果としない。panicを通常の成功結果へ変換しない |
| RV-P1-IT-008 | 異なるケースを実行してから同一ケースを再実行する | 独立実行で前回状態を引き継がず、入力・結果・CP対応が同一ケースで再現。GUIや描画なしで実行できる |

#### 4.2.1 共通ケース実行テストの実装配置（RV-04-02-E1）

- [execution_tests.rs](../../reference/crates/sansacloth-reference/src/validation/execution_tests.rs) にIT-001～008を先行配置。独立条件表から全66ケース（Basic30×7 Strip、GSR36×1 Strip、計246 Strip）を生成し、正常実行・Continue通知時の全取得Debug同値・対応入力Arc同一性・直接 `ReferenceSurfaceSolver::solve_with_debug` との比較を行う。BasicはUT-011～016で検証する共通メッシュQuery、GSRは既存解析Queryを直接用いる。入力原本と既存snapshotを変更しない。
- IT-004は代表Basic/GSRで全Cancel可能通知境界22変種（CaseStarted/InputGenerated/QueryPreparedおよび各StripのStarted/Completed）。通知と実際の処理境界の順序・停止を同時検査する。IT-005は同2ケースのCaseCompletedでCancel、IT-008は両系統を交互に独立再実行する。IT-006は両系統4異常（非有限UV・位置、Stable ID重複、配列長不整合）を生成エラー/生成済み不正入力の2経路で注入する16変種。IT-007はQuery準備と全Stripの実行境界の失敗10変種。結果異常そのものはIT-009～012で検証する。
- 暫定API（命名はテスト記述用）: `execute_case(&CaseDescriptor, Option<&mut dyn for<'a> FnMut(CaseEvent<'a>) -> ExecutionControl>) -> CaseExecutionOutcome`。結果はCompleted(ValidationCaseResult) / Cancelled（ケース識別のみ等の構造体variant、正常結果なし）/ Failed(ExecutionFailure)。ValidationCaseResultはinput: Arc<ValidationCaseInput>、strips: Vec<StripResult>。StripResultはstrip_id、points（ControlPointIdentity配列）、debug（既存ReferenceSurfaceSolverDebug）。CallbackはCaseStarted(&CaseDescriptor)、InputGenerated(&Arc<ValidationCaseInput>)、QueryPrepared、StripStarted(&StripInput)、StripCompleted(&StripResult)、CaseCompleted(&ValidationCaseResult)。同期の読み取り専用参照とContinue/Cancelを用い、Solverのジェネリック境界は変更しない。
- 処理の観測順はCaseStarted→GenerateInput→ValidateInput→InputGenerated→PrepareQuery→QueryPrepared→各StripのStripStarted→SolveStrip(id)→InspectStrip(id)→StripCompleted→AggregateCase→CaseCompleted。InputGeneratedは検証成功後の通知とし、失敗時は発行しない（暫定の境界具体化）。InspectStripは返却直後の有限値検査。Cancel後に後続作業を開始しない。CaseCompletedでのCancelは無効。観測は実際に開始した処理を記録し、通知のみで代用しない。
- テスト専用 `execute_case_with_test_hooks(case, callback, ExecutionTestHooks { ... })` は通常APIと同一の内部実行経路のみに接続し、別の模擬実行器を作らない。hooksはDefaultで無介入、observe: Option<&mut dyn FnMut(ExecutionOperation)>、input_override: Option<Result<Arc<ValidationCaseInput>, InputError>>、fail_operation: Option<ExecutionOperation>。テスト操作は直前の観測後に指定境界で失敗を返すものとし、通常APIやSolver公開面に追加しない。ExecutionOperationは上記の操作enum（Copy/Debug/PartialEq/Eq）。注入後の実処理を省略するのは指定されたテスト境界のみ。InputErrorは先行契約に加えClone、ControlPointIdentityはPartialEq/Debug、結果/エラーはDebugを想定する。
- ExecutionFailureはkind（InputGeneration/InputValidation/QueryPreparation/StripExecution、結果異常は後続で具体化）、case、strip_id: Option<u64>、input_error: Option<InputError>。生成/検証のエラーは既存の対象識別情報を伝播する。異常Debugの所有契約とpanicの検査はIT-009～012で追記する。
- validation/mod.rs・製品APIおよびテスト用観測境界は未作成。未接続・未コンパイル・未実行、カバレッジ未計測。承認済み要件・Solverアルゴリズム・既存CIは変更しない。

### 4.3 NaN/Inf検出・停止

既存Solverには内部assertがあるため、異常値が必ずSolverから返るとは仮定しない。取得済みDebugへの異常注入を用いて有限値検査自体を検証し、実行制御テストではテスト用のStrip完了結果を使用する。実Solverのassertを無効化しない。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-017 | 全項目が有限のDebugを検査 | 正常値を異常とせず、原本を変更しない |
| RV-P1-UT-018 | 各取得済み数値フィールドにNaN/+Inf/-Infを1箇所ずつ注入。各ベクトル成分、CP位置、初期・Bridge・Gravity・Conformity・Collision・Final、Finalのsurface_positions_m/surface_normals/separation_m/surface_referencesのu/vを変種とする | 非有限値を検出しStage・Strip ID・CP ID・対象項目を特定。Support表示は初期位置と共通であり独立した数値配列を仮定しない。未取得値を生成しない |
| RV-P1-UT-019 | 非有限値を含むDebugを検査前後で照合（NaNはビット表現等で比較） | 診断原本の値・識別・配列を保持。補正、ゼロ置換、切捨てを行わない |
| RV-P1-IT-009 | Basicの先頭・中間・最終Stripそれぞれの完了結果に非有限値を注入 | Strip完了直後に検出し後続Strip未実行。Failed（結果異常）。正常なケース結果とCaseCompletedを返さず、異常Debug・診断情報を保持 |
| RV-P1-IT-010 | GSR単一Stripの完了結果に非有限値を注入 | 単一Stripでも正常完了扱いにしない。Failedと診断原本を保持し、正常描画用結果を生成しない |
| RV-P1-IT-011 | 正常なStrip群の後に異常Stripを返す | 既に取得済みの異常結果は診断用として保持し、正常なケース結果・部分成功にすり替えない。後続の表示側テストで不正座標GPU転送禁止を確認 |
| RV-P1-IT-012 | Solver処理内に捕捉可能なpanicを発生させる | 後続Stripを開始しない。既存Workerの異常処理に引き継ぐ。Solverから未返却のStageを取得済みと報告しない。具体的なFailed通知と復旧可否はWorkerテストで確認 |

数値比較は既存Query/直接Solverとの同一条件照合を基準とする。既存保存結果との許容誤差・出力互換検証は回帰テストで具体化する。UT/ITのテスト用注入境界・観測方法は実装時に具体化し、公開APIや本番コードに不要な制御を追加しない。

#### 4.3.1 有限値検査テスト実装（RV-04-02-D）

- [finite_tests.rs](../../reference/crates/sansacloth-reference/src/validation/finite_tests.rs) にUT-017～019を先行配置。既存 `ReferenceSurfaceSolverDebug` と `SurfaceResponseResult` を直接構築し、Solverの実行・assert無効化・snapshot書換えは行わない。CP対応は先行テストと同じ `ControlPointIdentity`（stable_id、strip_id、strip_order、input_index）。テストでは配列添字と異なる非昇順のStable IDを用いる。
- UT-017: 通常有限値と極端な有限値（最大有限値、正負の値、最小正のsubnormal、符号付きゼロ等）の2入力を検査。有限値検査は物理的妥当性や一般異常検出とは区別し、有限値だけを理由に異常としない。
- UT-018: 8ベクトル配列の各3成分（初期、Bridge、Gravity、Conformity、Collision、Final位置、Final面位置、Final面法線）およびFinal離隔・SurfaceReferenceのu/v（計27スカラー項目）に対し、3 CP×NaN/+Inf/-Infを個別注入する243変種。各異常のStage・Strip ID・Stable ID・対象成分を照合する。Supportは列挙値、Domain IDは整数であり非有限値の注入対象外。Support用の独立位置配列を生成しない。
- UT-019: 同じ243変種を対象に全取得配列の長さ・順序・全数値のビット表現・Domain ID・Support列挙値を検査前後で比較する。複数異常（異なるNaNペイロード、負のInf）を同時に含む追加1変種でも原本保持と実在する異常の識別を確認する。複数異常の報告順序は固定しない。
- 暫定内部API: `check_strip_finite(strip_id: u64, points: &[ControlPointIdentity], debug: &ReferenceSurfaceSolverDebug) -> Result<(), NonFiniteDiagnostic>`。入力とDebugは構造対応済み・読み取り専用。診断はstage（Copy/Debug/PartialEqの `NonFiniteStage`: Initial/Bridge/Gravity/Conformity/Collision/Final）、strip_id、stable_id（u64）、field（既存Debugのフィールド名とベクトル成分またはUV成分を示す文字列。例: `gravity_positions_m.y`、`surface_references.u`）を持つ。診断はDebug原本を置換しない。所有する異常Debugの保持・後続Strip停止・Failed結果の確認はIT-009～012、GPU転送禁止は後続表示テストで検証する。命名・ラベルはテスト記述用の暫定決定であり既存Solverや公開APIの仕様変更ではない。
- validation/mod.rsおよび製品API未作成につき、未接続・未コンパイル・未実行。カバレッジ未計測。

#### 4.3.2 異常停止・診断保持テスト実装（RV-04-02-E2）

- [execution_tests.rs](../../reference/crates/sansacloth-reference/src/validation/execution_tests.rs) にIT-009～012を追加。IT-009はBasicの先頭/中間/最終Strip（0/3/6）×NaN/+Inf/-Infの9変種、IT-010はGSR単一Stripの3変種。IT-011はBasicの正常3 Strip後にUVの固有NaNペイロードと有限の符号付きゼロを注入する1変種。IT-012はBasic 0/3/6、GSR 0の4変種。計17変種。
- 正常基準と同じ実Solverの返却Debugにだけ非有限値を注入し、直後のInspectStripまでの操作・通知列を確認する。異常Stripでは成功通知StripCompletedを発行せず、後続Strip・AggregateCase・CaseCompletedを実行しない。既に発行した正常Strip通知は正常基準と同一であることを照合するが、部分成功としてCompletedを返すことは認めない。失敗通知・GPU転送禁止は後続Worker/表示テストで検証する。
- 暫定テスト契約: ExecutionFailureKind::NonFiniteResult、ExecutionFailure.nonfinite: Option<NonFiniteDiagnostic>、abnormal_strip: Option<StripResult>（独立所有、必要に応じBox化可）。failure.case、strip_idおよび診断のstage/strip_id/stable_id/fieldを照合し、所有する異常StripのCP対応と全取得Debugを正常基準への独立注入結果および実注入時のビット列と照合する。UT-019と共通の `finite_tests::bits` をテスト限定で再利用し、NaN、符号付きゼロ、配列長、Support、Domainを含む原本保存を検証。以前取得済みの正常Strip結果を失敗側で保持するかは本検証で固定しない。
- E1のExecutionTestHooksに `after_solve: Option<&mut dyn FnMut(u64, &mut ReferenceSurfaceSolverDebug)>`（実Solverから正常返却後、InspectStrip開始前に実行）と `before_solve: Option<&mut dyn FnMut(u64, &mut ReferenceSurfaceSolverInput)>`（SolveStrip操作観測後、実Solver呼出し前に、テスト時だけ入力の局所コピーに適用）を追加するテスト契約。通常経路は無介入・不要なコピーなし。両フックはcfg(test)の内部観測/異常注入境界に限定し、製品コールバックの読み取り専用性を変更しない。
- IT-012ではbefore_solveで局所コピーのsurface_references要素を1件削減し、既存 `solve_with_debug` の冒頭の配列長assertを実際に発生させる。テストによる外側catch_unwindはWorkerの捕捉境界を代替するもので、共通実行API内部で成功/通常の結果異常へ変換しない。panicしたStripのafter_solve/InspectStrip/StripCompletedは発生せず、後続Strip・集約・正常完了なし。既存Solver本体とassert、入力原本、snapshotは変更しない。Worker通知・復旧はRV-04-03で検査する。
- これでRV-04-02のUT-001～019、IT-001～012（31件）の先行テストコードを配置済み。validation/mod.rs・製品API・観測境界未作成のため未接続・未コンパイル・未実行、合格/100%カバレッジ達成を意味しない。次工程はRV-04-03（Worker・要求管理テスト）。

## 5. Worker・要求管理テスト（RV-03-04 承認済み）

対象: RV-01-02～04/08～09/15/17～18、暫定設計第5・6・9章、RV-02-17～20/35。GUIの要求・状態管理と単一Workerの共通ケース実行を分離して検証する。要求の目的・依存関係はテスト上の前提として明示し、Phase 1に汎用依存管理機構を追加する要求ではない。

### 5.1 FIFO・置換判定・結果採用（単体）

R1～Rnはテスト内の要求識別子。置換可能とは、後続要求が先行要求の実行目的・結果内容を完全に置換し、完全入力を持ち、先行結果に依存せず、先行の個別実行/結果保持が不要で、他要求からの依存もないことをいう。判定と実行中断、結果採用は別々に検証する。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-020 | 空FIFO、1件、複数の相互非置換要求を順に登録・取り出し | 登録順に取り出す。空で実行要求を生成しない。待機数を一律1件に制限しない |
| RV-P1-UT-021 | R1が実行中、R2/R3が待機。R4がR2/R3の目的・結果を完全置換可能な条件で到着 | GUI側FIFO内でR2/R3のみ破棄しR4を登録する。R2/R3はWorkerへ送らない。R1の中断は別途判断 |
| RV-P1-UT-022 | R2は置換可能、R3は保持必須、R4到着 | R2のみ破棄し、残存R3→R4の順を維持。同様に複数の保持対象がある場合も順序不変 |
| RV-P1-UT-023 | 完全置換条件を一項目ずつ不成立にする（目的/結果の一部のみ置換、入力不足、先行結果への依存、個別実行必要、結果保持必要、他要求からの依存） | 各変種で該当先行要求を破棄しない。後続要求の存在やIDの大小のみで破棄しない |
| RV-P1-UT-024 | 新要求が既に待機する複数要求のうち任意の位置の要求だけを完全置換 | 待機FIFOの該当要素だけを除去する。非該当要求の前後順を維持し、新要求を末尾に登録 |
| RV-P1-UT-025 | 実行中要求に対し完全置換成立/不成立の後続要求を登録 | 成立時のみ当該実行要求への中断を要求する。不成立時は実行継続。待機要求の破棄と実行中要求の中断を混同しない |
| RV-P1-UT-026 | 置換済みR1のCompletedと後続R2のCompletedを結果採用境界へ渡す（到着順・中断成否の変種） | R1は置換済み表示対象を上書きしない。R2を正しいCase/Request IDに対応付ける。中断成否だけで採用を決めない |
| RV-P1-UT-027 | R1とR2が独立した保持必須要求。後続IDが存在する状態でR1結果を受信 | R1を単純な最新ID比較で破棄しない。対応要求の結果として扱う |
| RV-P1-UT-028 | Cancelled/Failed通知、未知または処理済みRequest IDの通知を結果受信境界へ渡す | 正常結果に変換せず、他要求への結果誤対応・重複完了・表示上書きを起こさない。失敗情報を正常結果で隠さない |
| RV-P1-UT-029 | 実行開始、進捗、終端、停止の状態遷移を個別に観測 | 実行中は次要求を送信しない。正規の終端受信後のみ次要求を送信可能とする。進捗だけで完了扱いしない |
| RV-P1-UT-030 | 要求ごとの中断フラグを切り替え、次要求の開始と比較 | 当該要求だけが対象。前要求の中断状態を次要求へ引き継がない。置換中断と終了中断を区別 |
| RV-P1-UT-031 | 終了受付後に新規要求、待機要求、実行中要求が存在 | 新規受付を停止し待機要求を破棄。実行中要求は終了用中断処理へ渡し、新規実行は開始しない |

#### 5.1.1 FIFO・置換テスト実装配置（RV-04-03-A）

- [request_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/request_tests.rs) にUT-020～025を先行配置する。暫定設計第2章のViewer側execution責務に従い、将来の execution.rs から cfg(test) で接続する。現時点の既存WorkspaceにViewer crateを追加せず、Solver/GUI/スレッドを起動しない。
- UT-020は空・1件・複数の非置換要求、UT-021は実行中R1保持・FIFO内R2/R3をR4で完全置換、UT-022は1件/複数の保持必須要求を残す2変種。UT-023は7つの必要条件を各1項目だけ不成立とした7変種と全成立の対照1件。UT-024は4待機要素の非空部分集合15変種を除去して残存FIFO順/新規末尾を検査する。UT-025は実行中の全成立/各条件不成立8変種×待機破棄有無2変種（16）で、実行中断フラグと待機破棄を独立確認する。テスト用IDは一意だが非昇順も使用し、登録順をID順と混同しない。
- 暫定内部契約: Request { id: u64, case: CaseDescriptor }、RequestManager::default()、enqueue(request, pairwise_facts) -> Result<EnqueueEffect, ...>、pending_count() -> usize、dispatch_next() -> Option<DispatchedRequest>。EnqueueEffectは discarded_ids: Vec<u64>（旧FIFO順に破棄したID）、cancel_running: Option<u64>。DispatchedRequestはrequest、当該要求専用cancel: Arc<AtomicBool>。実行中断要求を設定してもactive slotは解放しない。finish_active(id) -> bool は照合済み終端を受けた後の内部active bookkeeping境界として使用し、テストでは実際の通知処理の代用に限定する。UT-026～031およびITで通知照合・終端・停止を検証する。正常結果を仮造しない。
- ReplacementFacts（Copy/Cloneを想定）には purpose_fully_replaced、result_fully_replaced、complete_input、depends_on_prior_result、requires_individual_execution、requires_result_retention、has_other_dependents の7真偽値を保持。前3項目がtrue、後4項目がfalseの場合のみ置換可能。pairwise_factsは既存候補と到着要求の組に対して読み取り専用の条件事実を返す内部境界（例: FnMut(&Request, &Request) -> ReplacementFacts）。テストでは明示した条件を渡すが、判定・FIFO除去・中断処理は製品側で行う。実運用は承認済みのPhase 1独立再計算の範囲で事実を構成し、汎用依存グラフや任意の公開置換制御APIを追加しない。R2/R3相互には置換成立せずR4だけが両者を完全置換する条件を表現できる。
- 上記名称・境界はテスト記述用暫定決定。未接続・未コンパイル・未実行、カバレッジ未計測。次はUT-026～031（結果採用・終端・中断フラグ・終了）とIT-013～027。

#### 5.1.2 結果採用・終端・終了テスト実装（RV-04-03-B）

- [request_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/request_tests.rs) にUT-026～031を追記。UT-026は置換後のCancelled/Completed×旧重複通知の到着位置2（4変種）と置換前正常受理の対照1件。未送信の後続Completedは無視する。UT-027は保持必須の同一/異Case 2変種。UT-028は異常終端2種と未知・待機・不一致Case・処理済み通知、置換済み要求のFailed保持の追加1経路。UT-029はIdle→Dispatched→Running→Idle、Progress、Stopping→Stopped。UT-030は要求ごとのArc<AtomicBool>分離と中断理由。UT-031は空、待機のみ、実行のみ、待機と実行、置換中断済み実行＋待機の5変種で終了を検査する。
- 暫定内部契約: RequestManager.receive_notice(NoticeHeader) -> NoticeEffect。NoticeHeaderはStarted(id)、Progress(id)、Completed { request_id, case }、Cancelled(id)、Failed(id)、Stopped。NoticeEffectはStarted(id)、Progress(id)、AdoptCompleted { request_id, case }、DiscardedCompleted { request_id, case }、Cancelled { request_id, reason: Option<CancelReason> }、Failed(id)、Stopped、Ignored。idはu64、caseはCaseDescriptor。UTでは通知の識別・分類部分だけを投入し、Solverの正常結果を偽造しない。実Worker通知からこの識別部分を取得し、同じ受信経路で元の結果/失敗情報を対応する採用・失敗処理へ渡す。実payloadの所有・保持・通知経路はIT-013～027で検証する。Progressの詳細情報は従来どおりWorker通知本体に保持する。
- active_id() -> Option<u64>、execution_state() -> ExecutionState（Idle/Dispatched/Running/Stopping/Stopped）。正しいStarted/Progressでactiveを解放せず、照合した終端受信後のみ解放する。未知・未送信・処理済みID、CompletedのCase不一致は正常採用せず、別要求のactiveを解放しない。置換済みの一致Completedは終端として解放するが採用しない。実行中の一致Failedは置換済みでも失敗分類を失わない。独立保持要求の一致Completedは後続IDに関わらず採用。通信断やWorker異常終了の処理はIT-023/027に引き継ぐ。
- active_cancel_reason() -> Option<CancelReason>（Replacement/Shutdown）。GUI側が中断意図を保持し、Workerは要求専用Arc<AtomicBool>で協調中断。次要求にフラグ/理由を引き継がない。Cancelledの原因が未設定の場合はNoneとして正常結果にはしない。置換中断要求後に終了受付した場合は現在の中断意図をShutdownへ更新する（テスト記述用の具体化、置換済み結果の不採用状態は解除しない）。
- begin_shutdown() -> ShutdownEffect（discarded_ids: Vec<u64>、cancel_running: Option<u64>、send_shutdown: bool）。受付停止、FIFO破棄、activeの終了用中断、Shutdown送信指示を返す。再呼出しでShutdown再送・破棄の二重化をしない。終了中の一致Completedは採用せず終端として処理し、StoppedまではStopping。終了後に新規受付・実行しない。実チャネル送信、Strip終了待ち、joinはIT-024～027に引き継ぐ。
- enum/内部API名は暫定決定（比較に必要なDebug/PartialEqを想定）。RV-04-03の単体12件（UT-020～031）の先行コードを配置済み。Viewer crate、実行管理モジュール未作成、Workspace未変更、未接続・未コンパイル・未実行、カバレッジ未計測。次はIT-013～027。

### 5.2 Worker・GUI間通信および協調中断（結合）

実行順序の検証にはテスト用同期点・チャネル・呼出記録等を利用し、任意のsleep時間やCPU速度に基づく成功判定を避ける。テストの停止防止用タイムアウトは性能要件とは区別する。Worker内の共通ケース実行APIは第4章の仕様を前提とする。通知名は仮称。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-IT-013 | 起動して複数の保持要求を送信。各要求の開始/終端を観測 | 単一専用Workerが順次実行。GUIは1要求ずつ送信し、終端受信後に次要求を送信。実行重複なし |
| RV-P1-IT-014 | Basic/GSRの正常実行。通知チャネルを観測 | Started、必要なProgress、Completedの順。進捗と結果は同一チャネル、Request ID対応を保つ。ProgressにDebug全体を含めない。終端通知は各実行要求1回 |
| RV-P1-IT-015 | WorkerのStrip実行をテスト同期点で一時保留し、GUI側受信・操作を実施 | GUIの受信がWorker完了待ちでブロックしない。進捗/終端通知時に再描画要求を行う。待機時の常時再描画不要。実ウィンドウの操作性はWTで確認 |
| RV-P1-IT-016 | R1の実行目的が保持必須、R2/R3がFIFO内でR4に完全置換される条件を構成 | R1を中断せず、R2/R3をFIFO内で破棄。実際のWorker実行はR1→R4のみ。破棄要求のSolver実行なし |
| RV-P1-IT-017 | Basicの先頭・中間Strip実行中に完全置換要求を投入 | 実行中Stripを終了させ、次Stripを開始しない。Cancelledを1回通知、部分結果を正常結果としない。後続要求は終端受信後に実行 |
| RV-P1-IT-018 | GSRの単一Strip実行中に完全置換要求を投入 | Strip内の強制停止なし。許可されたコールバック境界で中断を確認。置換済み結果は表示採用しない。後続要求は終端受信後に実行 |
| RV-P1-IT-019 | 完全置換が成立しない後続要求を、先行Strip実行中に登録 | 先行中断なし、全Strip実行を完了。先行結果を対応要求へ返した後に後続を実行 |
| RV-P1-IT-020 | 置換要求受理前後の終端生成/受信順を同期点で変化させる（旧Completedが既に送信済みの場合を含む） | 中断が間に合わなくても、置換後の旧Completedは新表示を上書きしない。置換前の正規結果受信と区別し、後続結果を採用 |
| RV-P1-IT-021 | Cancelled、入力エラー、実行エラー、非有限結果の各終端後に有効な次要求を実行 | 各結果の分類とRequest IDが一致し、正常通信経路で終端1回。失敗要求の自動再試行なし。健全なWorkerで次要求を受理 |
| RV-P1-IT-022 | 要求内で捕捉可能なpanicを起こし、健全性を維持可能なケースで次要求を送信 | Failedを1回通知。未返却Stageを捏造しない。失敗要求を再試行せず、同じWorkerで次要求を処理 |
| RV-P1-IT-023 | Worker異常終了を模擬し、通知チャネル切断・スレッド終了状態を観測 | GUIが異常終了を検出し、実行中要求を正常完了扱いしない。自動再生成/再試行なし。手動再生成後に新規要求を受理可能 |
| RV-P1-IT-024 | Worker待機中に終了操作 | 新規受付停止→待機破棄→Shutdown通知→Worker終了→join。終了後の実行なし |
| RV-P1-IT-025 | BasicのStrip実行中に終了操作。待機要求も登録済み | 新規受付停止、待機破棄、終了通知後に実行中Stripの終了を待つ。後続Strip/要求を開始せずWorker終了・join。強制停止なし |
| RV-P1-IT-026 | GSR単一Stripを実行中に終了操作 | 単一Stripの完了を待って終了し、joinする。強制停止なし。終了中に届く結果を新しい正常操作として採用しない |
| RV-P1-IT-027 | 終了または異常終了直前に進捗・結果が到着する通信順の変種を試験 | 終了処理が破綻せず、別要求への誤対応や正常完了の二重通知なし。通信断では未送達終端を受信済みと扱わない |

panic=abort等の捕捉不能異常の復旧を本テストの成功条件に含めない。本番Solverの自動復旧を規定しない。実際のGL描画やWindows終了操作は実機テストの対象とし、本章では状態遷移、通知、実行順序と結果採用を検証する。

#### 5.2.1 Worker通信テスト実装配置（RV-04-03-C）

- [worker_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs) にIT-013～016を先行配置。IT-013はBasic/GSR混在の保持3要求について実Execute送信、専用ThreadId、実行開始/終端の非重複を照合し、Workerが終端送信済みでもGUI未受信なら次送信不可を検証。IT-014はBasic/GSR各1件の同一チャネル上Started/Progress/Completed、Strip順、Request/Case ID、終端1回、通知ごとの再描画要求、直接execute_caseの全Debug/CP/入力同値。IT-015はBasic先頭Stripの確定実行境界で保留し、GUIポーリングと登録が完了すること、空ポール時に再描画を追加しないことを確認。IT-016はR1保留中にR2/R3登録とR4によるFIFO内置換、実送信・実実行がR1/R4のみで、R1の7 StripすべてとR4の1 Stripが完了することを確認する。
- 暫定Viewer内部API: ExecutionControllerがRequestManagerと1専用Worker/通信経路を所有。enqueue(request, pairwise_facts) -> Result<EnqueueEffect, ...>、dispatch_ready() -> Result<Option<u64>, ...>（実Execute送信、activeありならNone）、poll_notifications() -> Result<Vec<ReceivedNotice>, ...>（非ブロッキング受信・RequestManager.receive_noticeとpayload伝播、GUIによる送信は別のdispatch_ready）、begin_shutdown() -> Result<ShutdownEffect, ...>、join(&mut self) -> Result<(), ...>。正常停止後のチャネル切断は正常終了として扱う。ReceivedNoticeはnotification: WorkerNotification、effect: NoticeEffect。
- WorkerNotificationはStarted { request_id }、Progress { request_id, progress: ProgressInfo }、Completed { request_id, result: ValidationCaseResult }、Cancelled { request_id }、Failed { request_id, failure: ... }、Stopped。ProgressInfoはStripStarted/StripCompleted { strip_id } その他必要な軽量進捗のみ（Debugや結果本体を含めない）。全通知は同一mpscチャネルで送る。通知送信成功ごとにWake（再描画要求アダプタ）を呼び、GUI pollingのみでは追加Wakeを発行しない。failure具体型は後続異常系ITで具体化する。
- Viewerのテスト専用 `ExecutionController::spawn_with_test_hooks(wake: Arc<dyn Fn() + Send + Sync>, hooks: ExecutionTestHooks)` は実運用と同一のWorker/チャネル/GUI処理を使う。Workerの実行を模擬しない。hooksはDefault無介入、worker_event: Option<Box<dyn FnMut(WorkerTestEvent) + Send>>、command_sent: Option<Box<dyn FnMut(CommandObservation)>>。CommandObservationは実送信成功のExecute(id)/Shutdown。WorkerTestEventはRequestStarted { request_id, thread_id: ThreadId }（実行開始）、BeforeStrip/AfterStrip { request_id, strip_id }、TerminalSent { request_id }（同一チャネルへの実終端送信とWake後）。観測型はClone/Debug/PartialEq/Eq。観測呼出位置と通知は実事象に一致させ、架空のトレースを作らない。
- BeforeStripは共通ケースAPIのStripStarted通知にてProgress送信・Wake・Continue決定後、実Solver呼出しに進む直前の同期点。AfterStripは実Solver返却・有限値検査成功後のStripCompleted通知に対応。現在のIT-015/016ではStrip実行を確定した境界を保留する（Solver内部の演算命令を直接停止する機構ではない）。既存Solverやreference側のcfg(test)フックをViewer本番依存に追加せず、既存任意コールバックで観測する。IT-017/018ではContinue確定後の協調中断を検証する予定。
- 同期点はmpscを使用し、30秒のrecv_timeoutはデッドロック防止用で性能要件ではない。任意sleepなし。ゲートはテスト異常時も送信端破棄で解除可能、タイムアウトはテスト失敗。GUI/GL実ウィンドウとOS終了処理は実機対象。停止通知/通常joinの基本経路を利用し、詳細な異常/終了競合はIT-021～027で検証する。
- 以上はテスト記述用の暫定内部境界。Viewer crate/製品実装未作成のため未接続・未コンパイル・未実行、カバレッジ未計測。次はIT-017～020（実行中置換、中断、旧終端競合）。

#### 5.2.2 協調中断・旧終端競合テスト実装（RV-04-03-D）

- [worker_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs) にIT-017～020を追記。IT-017はBasic先頭/中間Strip（0/3）の2変種、IT-018はGSR単一Stripの1変種。Continue確定後のBeforeStripゲートで完全置換要求を登録し、実行確定済みのStripはSolverを呼び完了させ、StripCompleted境界で中断確認してCancelledを1回通知することを検査する。BeforeStrip/AfterStrip列を照合し後続Stripの未実行を確認。GUI未受信の終端送信済み状態でも後続送信不可、受信後にのみ新要求を実行し採用する。
- IT-019は完全置換7必要条件の各1項目不成立×Basic/GSRの14変種。不成立の条件事実はテスト用前提として組ごとに与え、実RequestManagerが判定する。実行用CaseDescriptor自体には不正値を注入しない。先行の全Strip完了・正常結果採用・後続の逐次実行を検証する。
- IT-020はBasic/GSR×旧終端の競合順3（6変種）。(1) 旧ケース結果確定後・終端送信前に置換登録、(2) 旧終端送信済み・GUI未受信時に置換登録、(3) 旧終端正規受信後に置換登録。1/2では実Completed payloadは保持してもNoticeEffect::DiscardedCompletedで不採用、3では置換前の旧結果は正規採用し新要求も後に採用する。競合後の旧CompletedをCancelledに見せかけず、中断成否と採用判断を独立確認する。
- Viewerテスト専用WorkerTestEvent::BeforeTerminal { request_id }を追加する。実共通ケースAPIの終端結果が確定した後、同一通知チャネルへの終端送信直前の実境界。正常結果確定後はCaseCompleted以後のCancelを無効とする既存設計どおり、テスト同期点で新しい終端結果に変換しない。TerminalSentは従来どおり送信成功/Wake後。HarnessのゲートをBeforeStrip/BeforeTerminalから選択可能にし、任意sleepを使わずmpscで同期する。
- BeforeStripはContinue確定後、AfterStripは返却Debugの有限値検査成功後、StripCompletedでCancelを返す場合にも観測する。Solver内部処理を直接保留するものではなく、実行確定と協調中断の境界を検証する。異常注入やSolverアルゴリズム変更なし。実描画の上書き防止は採用効果を確認する本テストに加え後続表示側で検証する。
- IT-017～020の計23変種。Viewer crate/製品API/テスト境界未実装、未接続・未コンパイル・未実行、カバレッジ未計測。次はIT-021～023（Worker異常・復旧）、その後IT-024～027（Worker終了・競合）。

#### 5.2.3 Worker異常・復旧テスト実装（RV-04-03-E）

- [worker_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs) にIT-021～023を追記。IT-021はBasic/GSR各系統の実協調中断と、入力生成・入力検証・Query準備・Strip実行・非有限結果の5分類の計12変種。異常終端1回、Request ID・分類・診断原本の保持、失敗要求の自動再試行なし、同一Workerで次の正常要求を実行することを検査する。
- Viewer専用のcfg(test)境界としてWorkerTestHooksのcase_failure（Option<Box<dyn FnMut(&Request) -> Option<ExecutionFailure> + Send>>）を使用する。Started後の要求内panic捕捉範囲で、明示的に指定された異常要求のみ型付き失敗を返し、通常時は実共通ケースAPIを呼ぶ。非有限値の診断原本は実正常ケースのStrip Debugを取得してNaNビット列・負のゼロを注入し、通知伝播時のビット保存を検査する。異常の検出そのものは先行の共通ケースIT-006～012で検証対象とし、本項では偽の正常結果を返さない。
- WorkerFailure::Case(ExecutionFailure) / Panic { message }を区別する。IT-022はBasic/GSRの2変種。既存実行APIのBeforeStripコールバック内でpanicを起こし、要求単位の捕捉とFailed通知、未返却のStrip結果・StripCompleted通知を生成しないこと、同一Workerによる次要求実行を検査する。Solver内部のassertion経路は先行IT-012の対象であり、このテストで代替しない。
- IT-023はBasic/GSRの2変種。正常ケース計算後、終端送信前のBeforeTerminal観測境界（要求単位のpanic捕捉範囲外）でWorkerスレッドをpanic終了させる。実チャネル送信端の破棄とJoinHandleの終了を観測し、正常終端の捏造なし、TransportError::WorkerDisconnected { active_request_id: Some(id) }、fault状態での新規受付/送信拒否、自動再生成・再試行なしを検査する。OSプロセス異常終了の試験ではない。
- 暫定内部契約としてExecutionController::worker_is_finished() -> bool、worker_thread_id() -> Option<ThreadId>、is_faulted() -> bool、restart_worker()を用いる。手動再生成では旧終了ハンドルをjoinして新Workerを生成し、旧要求を再送せず、新規要求を受理する。旧異常注入フックは継承せずGUI用Wake境界を維持する。ReceivedNoticeはテストでDebug表示可能とする。同期は既存mpscゲートと期限付きスレッド終了観測を使う。これらは暫定内部API名であり、製品公開APIの追加決定ではない。
- 計16変種。Viewer crate・製品API・観測境界未実装、未接続・未コンパイル・未実行、カバレッジ未計測。次はIT-024～027（Worker終了・競合）。

#### 5.2.4 Worker終了・終端競合テスト実装（RV-04-03-F）

- [worker_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/execution/worker_tests.rs) にIT-024～027を追記。IT-024は待機要求なし/未送信FIFOありの2変種。受付停止、待機破棄、Shutdown実送信1回、再終了受付による二重送信なし、Stopped実受信、実スレッドの終了確認後にjoin、終了後の受付・実送信なしを確認する。
- IT-025はBasicの先頭/中間Strip（0/3）の2変種、IT-026はGSR単一Stripの1変種。Continue確定後のBeforeStripゲートで待機要求2件を登録して終了を受け付ける。保留中に新規受付拒否・待機破棄・Shutdown実送信・GUI非ブロッキング受信を確認し、ゲート解放後に実Solver呼出しとStripCompletedを確認する。後続Strip・要求を開始せず、Cancelled（理由Shutdown）1回、Stopped、実スレッド終了、joinを検査する。Solver内部の演算命令を直接停止するものではない。
- IT-027正常系はBasic/GSR×終端確定後送信前/送信済みGUI未受信/正規受信後の3順（6変種）。終了前に正規受信した結果と、終了後に受信したCompleted（不採用）を区別する。結果確定後にCancelledへ変換しない。いずれも待機要求の送信なし、終端1回、Stoppedとjoinを検査する。
- IT-027異常系はBasic/GSR×終端送信前/送信済みの2順（4変種）。既存BeforeTerminalとTerminalSent（実送信・Wake後）の観測境界でゲートを設け、終了受付後に要求捕捉範囲外の実Worker panicを発生させる。送信前なら終端未送達・active IDあり、送信済みなら実Completedを不採用の終端として受信・active IDなし。実チャネル切断とスレッド終了を観測し、架空の終端やStoppedを生成しない。自動再試行/新規要求の実行なし。
- 暫定受信契約の具体化: 終端送信済みで切断した場合、poll_notifications()は先に実受信済み通知を返し、切断異常は次のpollで報告する（結果を捨てることや正常切断とすることは不可）。正規Stoppedを受信した正常切断は追加異常/通知を生じない。joinは正常終了でOk、異常panic終了でErrとし、どちらも終了済みJoinHandleを回収してworker_thread_id()をNoneとする。異常状態はjoinで正常状態へ戻さない。テスト用暫定内部契約であり、製品公開APIの追加決定ではない。
- 計15変種。テスト同期は既存mpscゲートと期限付きスレッド終了観測のみ。30秒は停止防止ガードで性能要件ではない。OSのウィンドウ終了操作・描画終了は後続WTで検証する。既存Solverアルゴリズム変更なし。
- RV-04-03の全27件（UT-020～031/IT-013～027）の先行コード配置完了。Phase 1自動テスト58/117。Viewer crate・製品API・観測境界未実装、未接続・未コンパイル・未実行、カバレッジ未計測。次はRV-04-04（Stage・CP・Dirty Flag・幾何・カメラ・断面のUT/IT）。

## 6. Stage表示・表示状態・CP選択テスト（RV-03-05 承認済み）

対象: RV-01-01/02/08～12/15/17～18、暫定設計第4・7～9章、RV-02-04/21～25/32/37。実際のGL描画、カメラ/断面の幾何演算詳細、色や操作感の評価は後続の対応テストとする。

### 6.1 Stage表示・原本と派生データ（単体）

各Stageの参照先を識別可能な相異なる値で構成したテスト用Debugを利用する。Supportは別の位置配列を持たない。既存ReferenceSurfaceSolverDebug/SurfaceResponseResultの実フィールドを判定基準とする。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-032 | Initial/Support/Bridge/GravityResponse/ConformityResponse/CollisionResponse/Finalを個別選択し座標を取得 | 順に initial_positions_m / initial_positions_m / bridge_positions_m / gravity_positions_m / conformity_positions_m / collision_positions_m / final_result.positions_m を参照。全Strip/CPの対応を維持 |
| RV-P1-UT-033 | 初期入力、Support、Finalの付帯情報が異なるDebugについて、各Stageの表示項目を取得 | Initialは入力Anchor等、Supportはsupport、Finalはfinal_resultのsurface_references/surface_positions_m/surface_normals/separation_m/supportを参照。Stage固有の取得済み情報のみを表示対象とする |
| RV-P1-UT-034 | 中間Stageの未取得法線・離隔等と、実際に0である取得済み値を比較 | 未取得とゼロを区別し、Finalや推測値で補完しない。入力ContactとSolver由来の情報を混同せず、未提供フィールドを作らない |
| RV-P1-UT-035 | 複数Stripを持つ結果についてBody、Cloth Strip、CP、ワイヤーフレームの描画派生データを作成 | 実CPとStrip内順序に基づく対応を維持。Strip間の架空接続、Cloth面生成、平滑化、元座標補正なし。BodyとClothを区別 |
| RV-P1-UT-036 | 取得済み法線、入力重力方向、Anchor/支持判定、選択CP座標・取得済み離隔距離の表示データを生成 | 元の値・Stage/CP対応・単位を保持。重力OFFを架空方向で補完しない。未取得状態は明示する |
| RV-P1-UT-037 | f64原本から3D/2D表示派生データを生成して再生成 | 元の入力・全Stage結果はf64のまま変更されない。断面演算はf64、GPU/画面描画用変換のみにf32を使用。表示丸めが原本に逆流しない |
| RV-P1-UT-038 | 正常ケース結果、Cancelled、Failed（NaN/Inf診断原本を含む）を表示用データ受付境界へ渡す | 正常結果のみ正常表示用データを生成できる。異常原本を診断用に保持し、不正座標を正常描画用データへ流さない。異常を正常結果へ変換しない |

#### 6.1.1 Stage表示・原本と派生データのテスト実装（RV-04-04-A）

- [stage_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/stage_tests.rs) にUT-032～038を先行配置する。Basic（7 Strip・各21 CP）/GSR（1 Strip・9 CP）の既存共通生成入力からローカルコピーを作成し、Stageごとに判別できる有限座標と支持判定の異なる合成Debugを構成する。入力CP識別、Bodyメッシュ、重力条件は保持し、物理計算結果の妥当性を判定するfixtureではない。Solver呼出し・GL・snapshot変更なし。UTの準備にgenerate_inputを使うため、接続後は先行入力生成テストも通る必要がある。
- UT-032は両系統×7 Stageについて位置配列の値と借用元の同一性、Strip/CP対応を検査。UT-033は各Stageに対応するSupport/Final付帯情報のみを取得し、入力属性をSolver由来情報と分ける。UT-034は初期入力Contact/SurfaceReferenceとFinal面情報を分離し、未取得Noneと取得済みゼロ離隔Some(0.0)・ゼロ成分を区別する。存在しないStable IDの選択情報を生成しない。
- UT-035は両系統×7 Stageについて世界座標Bodyメッシュの頂点/三角形と、実CP・Strip内隣接線分のみからなるClothを独立照合する。順序・個数・座標・IDを検査し、Strip間接続、架空CP、Cloth面生成、平滑化を行わない。UT-036は両系統×重力ON/OFF×7 Stageの選択CP座標、入力Anchor、取得済み支持・法線・離隔、入力重力ベクトルを検査。重力OFFは表示用方向なし（None）、ONは入力のm/s²ベクトルを保持し、この境界で正規化しない。
- UT-037は両系統の全Stageを正順/逆順で生成し、f32で区別不能な座標を原点差引き後のf64投影では区別できること、GPU・2D画面描画境界でのみf32へ変換することを検査。入力全体・全Debug・CP対応・初期座標の負のゼロを再生成前後で照合し、原本の値と型を維持する。断面交差自体は後続第7章の幾何UT、画面座標・GPU実転送は後続IT/WT。
- UT-038は両系統についてAdoptCompleted、Cancelled、DiscardedCompleted、Failed（Final座標x/離隔それぞれNaN/+Inf/-Infの6種）、捕捉panicをGUI受信境界の型付き通知として投入する。正常採用結果のみ正常表示へ進み、失敗・不採用結果は正常geometryを持たない。異常StripのCP対応・診断分類/対象・異常値ビット（NaN payload含む）と他の全Debug値を保存する。実異常検出/Worker伝送は先行UT-017～019/IT-009～012/021～023、実GPU非転送は後続WTで検証対象。

テスト記述用の暫定内部境界（Viewer公開APIを追加する決定ではない）:

- `Stage` はInitial/Support/Bridge/GravityResponse/ConformityResponse/CollisionResponse/Final（Copy/Debug/PartialEq/Eq）。`stage_view(&ValidationCaseResult, Stage) -> StageView<'_>` はcase、stage、入力Body参照、Strip別のstrip_id、points（&[ControlPointIdentity]）、input（&ReferenceSurfaceSolverInput）、positions_m（&[DVec3]）、Optionのsupport/surface_references/surface_positions_m/surface_normals/separation_m配列参照を持つ。SupportとInitialは同一位置配列を借用し、supportはSupport/Final、残りの面結果はFinalのみ。入力Anchor/Contact/SurfaceReferenceは常に入力事実として区別して参照できる。原本変更・全Stage位置の重複コピーなし。
- `derive_geometry(&StageView) -> DisplayGeometry` はbody（positions_m: Vec<DVec3>、triangles: Vec<[usize;3]>）とcloth（points: 実ControlPointIdentity＋position_m: DVec3、segments: Vec<[usize;2]>）を分離する。線分の添字はcloth.points内、各Stripの隣接CPのみを結ぶ。Cloth面は定義しない。Bodyの表示メッシュは既に世界座標であるため再度姿勢変換しない。
- `inspect_point(&StageView, stable_id: u64)` はOptionの選択CP表示情報。identity、position_m、input_anchor、input_contact、input_referenceと取得済みsupport/surface_reference/surface_position_m/surface_normal/separation_m、gravity_m_per_s2（後者6項目はOption）を区別する。CaseはStageViewで限定する。表示マーカーと数値の根拠であり、具体色・線幅・法線表示長・画面描画方式を固定しない。
- `project_positions_f64(&[DVec3], origin: DVec3, u: DVec3, v: DVec3) -> Vec<DVec2>` は平面内座標の純計算境界（単位直交軸を前提）。`positions_for_gpu(&[DVec3]) -> Vec<Vec3>`、`positions_for_screen(&[DVec2]) -> Vec<Vec2>` は描画直前の変換境界であり、後者はスクリーン変換全体を意味しない。座標変換を原本に逆流させない。
- `accept_display_notice(ReceivedNotice) -> DisplayAdmission` は先行NoticeEffectに従う所有権受渡し境界。Ready(ValidationCaseResult)、Cancelled、Failed(WorkerFailure)、Ignored（不採用等）を区別する。正常geometryの入口はReadyの結果に限定し、診断原本はFailedの型付きpayloadに保持する。別途のSolver検証結果採用ルールを変更しない。

RV-04-04先行コード7/53（UT-032～038）、Phase 1自動テスト65/117。Viewer crate/製品実装/mod.rs未作成、未接続・未コンパイル・未実行、カバレッジ未計測。次はUT-039～048（CP選択・共有表示状態）。

### 6.2 CP選択・共有表示状態（単体）

CP識別はCase識別＋Stable IDとし、表示用点に新たなStable IDを付与しない。スクリーン距離は論理ピクセル単位。判定半径の具体値は未確定のためテスト設定値rを使用し、境界の内外を確認する。実際の初期値・視認性は描画評価で調整する。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-039 | 同一Caseで複数StripのCPを選択、別CPを選択 | Case＋Stable IDによる単一選択。Strip ID/Strip Orderは所属・順序情報であり主キーではない |
| RV-P1-UT-040 | 同一Caseで再計算、Stage変更、カメラ変更、断面変更、パネル変更 | 対応CPが存在する限り選択保持。CPの表示位置・数値は現在のStageに追従 |
| RV-P1-UT-041 | 別Caseに変更（同じStable IDあり）、同一Caseで選択CPが消失する変種 | 選択解除。Stable IDの数値一致だけで別Caseへ選択を引き継がない |
| RV-P1-UT-042 | 実CP、実CP投影点、補間点、Cloth断面交点、Body断面点を候補として選択 | 実CP/実CP投影点のみCP候補。その他の点を選んでも架空のCP選択を生成しない |
| RV-P1-UT-043 | 距離が0、r未満、r超の候補および候補なしの場合を評価 | 設定された論理ピクセル半径内の選択可能候補のみ対象。候補が複数なら最短距離。半径境界の包含規則は実装前に明示し境界値を追加する |
| RV-P1-UT-044 | 3Dで画面距離が同じ複数CPを用意し深度を変更。深度も同順位の変種を作る | 同距離の場合は手前を優先し、同順位ならStable ID順で決定。入力配列順に依存しない |
| RV-P1-UT-045 | 2Dで画面距離が同じ複数CPを用意し格納順を変更 | 3D深度の架空生成なし。同順位ならStable ID順で決定 |
| RV-P1-UT-046 | 遮蔽、非表示、表示可能なCPを含む候補集合で表示設定を変更 | 表示設定により表示対象外のCPは選択対象外。表示される遮蔽CPは設定に応じて候補となる。選択可能候補のみで距離/深度/ID判定。遮蔽判定自体の手法は実装と実機検証で具体化 |
| RV-P1-UT-047 | 選択済みCPが断面外となり、その後再び断面内となる | 選択キーを保持。断面外に存在しない断面点を描かず、対応CPが表示可能になれば選択表示を復元 |
| RV-P1-UT-048 | 3D単独/2D単独/同時表示、領域調整、Inspector/設定の表示切替 | 共通Stage/CP選択・現在ケース結果は保持。カメラと断面設定を相互に上書きしない |

遮蔽の確認案は「描画上のCP表示可否と選択可否を一致させる」ことに限定する。Bodyの透過率の数値、深度許容差、CPU遮蔽判定の具体方式は先行固定しない。選択済みCPの状態保持と新しいクリックの候補判定は別扱いとする。GPU Picking/空間インデックスの先行導入は行わない。

#### 6.2.1 CP選択・共有表示状態テスト実装（RV-04-04-B）

- [selection_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/selection_tests.rs) にUT-039～048を先行配置する。[stage_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/stage_tests.rs) の合成Debug fixtureをpub(super)として同じdisplay配下のテストのみで共用。既存UTの内容・製品コードは変更しない。
- UT-039はBasic複数Strip/CPの選択を順次切替し単一選択と現在の所属・順序を照合。UT-040は全7 Stage、カメラ/断面/パネル変更後の選択保持、同一Caseで選択Stable IDの所属Strip/Strip Orderを入れ替えた合成再計算結果による選択保持と最新座標/離隔を検査する。ID移動は識別キーの検証用であり、Solver topology変更をPhase 1の機能として追加しない。UT-041はBasic/GSR各系統でGravity条件変更により同じ数値IDを持つ別Caseへ変更する場合と、同一Caseで選択IDが対応配列から消失する場合の選択解除、旧キー再選択拒否を確認する。
- UT-042は実CP/実CP投影点のみ選択候補とし、補間・Cloth断面交点・Body断面点を選択不可とする。非CP候補が画面上でより近い場合も実CPを選択。UT-043は論理ピクセルで距離0、半径内、半径境界（3-4-5、反対符号）、半径外、空集合、半径0、最短距離優先を3D/2Dで検査。境界は距離<=r（包含）と暫定具体化する。テスト半径5は境界確認用で初期値ではない。
- UT-044は等距離の3候補について深度（正のカメラ空間距離、小さいほど手前）を入れ替え、深度も等しい場合は昇順Stable IDで決める。各3候補の全6格納順を確認する。UT-045は同様の2D等距離候補の全6格納順を照合し、3D深度を持たずStable IDで決定する。ここでは厳密に等しい入力による優先順位を確認し、実描画時の深度誤差許容値は固定しない。
- UT-046は可視/遮蔽/非表示の候補とCP表示ON/OFF・遮蔽CP表示ON/OFFの全4組、格納順2種、同順位の非表示候補、別Caseの候補を確認。CPマーカー表示とPickingの可否を共通の可視判定から導く。遮蔽状態は描画側の観測事実を入力するもので、遮蔽検出の手法・透過率・GPU Pickingを先行追加しない。2Dでも可視判定境界を検査するが3Dの深度や遮蔽判定を2Dへ導入する決定ではない。
- UT-047はBasic/GSRについてSectionの実CP候補が存在/不在/再出現する場合とCP表示OFFを検査する。断面外に選択マーカーを仮造せず、共通選択とInspector情報は保持する。候補集合は入力fixtureとして与え、実断面演算はUT-065～072およびIT-038に引き継ぐ。UT-048は両系統×3表示モード×2領域サイズ×Inspector/設定の各独立ON/OFF（48組）で共通Stage、単一選択、入力Arc、全Debug/CP対応を保持し、3Dカメラ状態と2D断面状態の独立性を確認する。実画面操作・選択連動はIT-028～034/WT-005で確認する。

暫定内部境界（テスト記述用。製品公開API追加の決定ではない）:

- `CpKey { case: CaseDescriptor, stable_id: u64 }` はCopy/Debug/PartialEq/Eq。ViewerStateは正常採用済みValidationCaseResult、共通Stage、Option<CpKey>、固有CameraState/SectionState/PanelStateを所有する。明示設定済みの状態を構築する `new(result, camera, section, panels)` は初回自動Fit後の状態を検査するための内部境界（初回自動Fit自身はUT-057）。`current_result()` は読み取り専用参照、`selected()` はOption<CpKey>、`select(CpKey) -> bool` は所属Case/実CP存在の検証による選択可否。selected_details()は前節inspect_point()と同じ現在StageのCP表示情報を返す。adopt_result(ValidationCaseResult)は同一Caseかつ実CPが存在する場合に選択維持、別Case/CP消失では解除。Stage/各固有状態のset/get境界を分離し、表示状態の設定でSolverを実行しない。
- CameraStateはeye_m/target_m/up: DVec3、projection（Perspective/Orthographic）、vertical_fov_rad、orthographic_height_m: f64。SectionStateはorigin_m/normal/u/v: DVec3、mode（Section/Projection/Combined）、pan_m: DVec2、metres_per_logical_pixel: f64。PanelStateはmode（ThreeD/TwoD/Both）、size_3d_px/size_2d_px: DVec2、inspector_visible/settings_visible: bool。比較可能な状態とする。明示テスト値を使い既定カメラ・表示寸法・ズーム範囲は固定しない。幾何演算・入力操作は後続第7章で具体化する。
- PickSourceはActualCp(CpKey)/ProjectedCp(CpKey)/Interpolated/ClothIntersection/BodySectionPoint。派生交点にはCPキーが存在しない。PickCandidate3dはsource、logical_px: DVec2、depth_m: f64、visibility、PickCandidate2dはsource、logical_px、visibility（深度なし）。CpVisibility（Visible/Occluded/Hidden）とPickVisibility（show_cp/show_occluded_cp: bool）を用いる。cp_marker_visible(visibility, settings)はHiddenを常に除外、Visibleをshow_cp、Occludedをshow_cp AND show_occluded_cpで決定する。PickSource及び候補/設定はCopy/Debug/PartialEqを想定する。
- pick_3d(case, cursor_px: DVec2, radius_px: f64, &[PickCandidate3d], settings) / pick_2d（2D候補型） -> Option<CpKey>。現Caseに所属する選択可能なCPのみから半径内の最短距離、3Dの等距離では小さいdepth_m、同順位では昇順Stable IDで決める。2Dは深度なし。投影と論理pixel位置の生成・実際の遮蔽は上流で行う。selected_marker_2d(&ViewerState, &[PickCandidate2d], settings) -> Option<DVec2> は現在の選択キーに対応する可視実CP/投影CPが候補集合にある場合のみ画面マーカーを返す。複数候補で同一CPが表示される場合の描画は後続Combined検証で扱う。本項では選択キーを消さない。

RV-04-04先行コード17/53、Phase 1自動テスト75/117。Viewer crate/製品実装/mod.rs未作成、未接続・未コンパイル・未実行・カバレッジ未計測。次はUT-049～052（Dirty Flag・更新状態）。

### 6.3 Dirty Flag・更新状態（単体）

依存する処理のみを更新する既定方針に基づく。フラグ名・粒度・実際の描画資源更新方式は実装前の具体化対象とする。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-049 | Solver結果/Stage/カメラ/断面/選択/表示設定/領域サイズの変更を個別に投入 | 各変更に依存する派生データ生成・資源更新・描画を更新対象とする。無関係な結果・状態は保持。表示だけの変更でSolver再実行要求を生成しない |
| RV-P1-UT-050 | 状態変化なし、更新成功、更新失敗の変種を評価 | 不要な派生データ生成・GPU資源再作成を行わない。成功した更新のみ該当フラグ解除。失敗時は更新必要状態を保持 |
| RV-P1-UT-051 | 片側パネル非表示中にSolver結果/Stage/設定を複数回変更し再表示 | 非表示側の表示専用処理は停止または保留。共通状態と必要な検証処理は継続。再表示時は最新状態で更新し、過去の表示状態を復元しない |
| RV-P1-UT-052 | GUIの再描画要求、3D描画更新、Request ID変更を個別に観測 | GUIフレーム更新と3D描画更新を区別し、Request IDとDirty Flagを混同しない。必要な更新のみ行う |

#### 6.3.1 Dirty Flag・更新状態テスト実装（RV-04-04-C）

- [dirty_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/dirty_tests.rs) にUT-049～052を先行配置。[selection_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/selection_tests.rs) のViewerStateテストfixtureをpub(super)に変更し、display内テストで共用する。既存UTの判定・製品コードは変更しない。
- UT-049は状態変更15種類と複数変更の合成について、独立した期待タスク集合との一致、同じ変更の重複解消、成功後に不要処理が残らないことを検査。新規結果のBody変更有無、Stage、カメラ、断面平面/モード/2D表示位置、選択、表示設定、3D/2D領域サイズを区別する。各変更は上流で判定済みの変更事実を入力とし、Body同一性判定・実イベント配線は後続ITで確認する。
- UT-050は新規キャッシュの全更新から正常なclean状態を作り、変化なし、未着手/依存処理未完了の完了拒否、全14タスクそれぞれの失敗・再試行・成功、依存先未実行と成功フラグのみ解除を検査する。カメラ変更後の3D描画失敗では形状・GPU資源・ターゲットストレージ再生成なし。実GL異常の試験ではなく、更新完了判定の単体試験。
- UT-051は3D/2Dの各片側を非表示、非表示中サイズ変更、Basic/GSRを交互に採用しStage/選択/設定を複数変更する。共通ViewerStateの結果・Stage・選択を進め、可視側・Inspectorの更新を継続しながら非表示側のdirtyを保持する。再表示で保留タスクの各種を1回ずつ処理可能とし、最後に採用された座標/選択が共通状態にあることを確認する。dirtyは過去snapshotのFIFOではない。clean状態の非表示/再表示ではキャッシュを保持しGUI更新のみとする（サイズ/資源の別変更があれば別途更新）。実派生データ生成と描画ディスパッチで最新結果を参照することはIT-031で検証する。
- UT-052はRequest ID変更単独（追加dirtyなし）、Worker進捗/GUI再描画要求（GUIのみ）、カメラ変更（3D描画＋GUI）、Stageのdirty中に進捗/Request IDが変化する場合を照合する。GUIフレーム要求の処理と3D描画成功は別々に管理し、一方の完了で他方を解除しない。実Wake/GUIフレームタイミング・GLはIT/WTに引き継ぐ。

暫定内部境界（テストの具体化であり公開APIの決定ではない）:

- DisplayUpdates::new()は3D/2D双方可視・初期キャッシュ未生成の状態から開始。UpdateTaskはBody3d/Cloth3d/Overlay3d（世界座標の派生データ）、BodyResources3d/ClothResources3d/OverlayResources3d（対応描画資源データの更新。新規GPUオブジェクト割当を常に要求しない）、Target3d（ターゲットストレージ更新。再登録は意味しない）、Render3d、Body2d/Cloth2d/Overlay2d、DrawData2d（画面用派生データの更新。egui Painterの毎フレーム描画命令発行とは区別）、Inspector、GuiFrame（GUIフレーム要求処理）を暫定粒度とする。
- invalidate(DisplayChange)は変更事実を受け、pending_tasks()/ready_tasks() -> Vec<UpdateTask>は重複なしの集合として観測する。独立タスクの順は指定しない。readyは可視性と未完了依存タスクを考慮し、3D資源は対応派生データ、Render3dは全3D資源更新とTarget3d、DrawData2dは2D派生データの必要更新完了後に可能。既に有効なキャッシュは再生成せず利用する。finish(task, success: bool) -> boolはreadyタスクの完了記録を受理したかを示し、成功時のみそのタスクのフラグを解除、失敗時は保持、clean/非表示/依存先待ちのタスクの完了を拒否する。実処理/GUI再起床/GLエラー回復の仕組みそのものではない。synchronousなPhase 1を前提とし非同期Revisionの導入は行わない。
- DisplayChangeはResultAdopted { body_changed: bool }、StageChanged、CameraChanged、SectionPlaneChanged、SectionModeChanged、SectionViewportChanged、SelectionChanged、OverlaySettingsChanged、BodyVisibilityChanged、Style3dChanged、Style2dChanged、Viewport3dChanged、Viewport2dChanged、Unchanged、RequestIdChanged、WorkerProgress、GuiRepaintRequested。DisplayPaneはThreeD/TwoD、set_visible(pane, bool)は可視性を変更した場合GUIのみ追加し、隠した側のpendingを消さない。再表示時も最新状態の必要更新を利用する。変更/タスク/Paneの列挙型はCopy/Debug/PartialEq/Eqを想定。
- 依存関係の具体化: 結果採用はCloth/Overlay/Inspectorを両パネルで更新し、Body変更事実がある場合のみBody派生データ/資源も更新する。StageはBody不変。カメラは3D描画、断面平面（3D平面表示有効を前提）は3D Overlayと2D Body/Cloth/Overlay、断面モードは2D派生データ、2D Pan/ズームは画面用DrawData2d。選択は両OverlayとInspector、Overlay設定は両Overlay、Body可視性と描画styleはキャッシュが有効な場合の描画/画面用データ更新。3D領域サイズはTarget3dと描画、2D領域サイズはDrawData2d。いずれも必要な後段更新とGUIフレーム要求を含む。実際の可視項目・資源寿命に応じて内部粒度/依存分岐を後続実装で検証する。選択・カメラ・表示状態はSolver入力の変更ではなく、DisplayUpdatesにSolver要求を含めない。製品操作経路からの再実行禁止はIT-032等で確認する。

RV-04-04先行コード21/53、Phase 1自動テスト79/117。Viewer crate/製品実装/mod.rs未作成、未接続・未コンパイル・未実行・カバレッジ未計測。次はIT-028～034（共有状態・表示連動）。

### 6.4 共有状態・表示連動（結合）

実機描画前に状態・表示派生データ・操作イベント間の対応を検証する。GPUへの最終転送と表示の見た目は後続WT/VTで確認する。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-IT-028 | Basic/GSRの結果について全7 Stageを切り替え3D/2D/Inspectorの参照を観測 | 同一Case・同一Stage・対応CPを各表示が参照。取得済みの数値が既存Debugと一致。Solver再実行なし |
| RV-P1-IT-029 | 3DからCP選択し2D/Inspectorを確認、次に2Dから別CPを選択 | 共通選択が単一、各表示が対応CPを反映。3Dと2Dの座標変換は分離し、CPキーを共有 |
| RV-P1-IT-030 | Stage変更・同一Case再計算・別Case採用を順次実行 | Stage/同一Caseでは対応CPを保持し、別Caseでは解除。置換済み結果を表示採用しない。Inspectorも新しい状態を参照 |
| RV-P1-IT-031 | 3D/2D表示切替・領域変更・片側非表示中にStage/選択を変更して再表示 | 共通状態保持、非表示側の更新保留、再表示時の最新状態反映。Solver再実行なし |
| RV-P1-IT-032 | カメラ・断面・選択・表示設定の個別変更と連続変更を観測 | 必要な表示処理のみ更新。原本・Solver設定・結果は変更しない。各表示の固有状態を維持 |
| RV-P1-IT-033 | 非有限値を含むFailed診断を表示側へ通知 | 異常を分類して通知・保持し、正常な描画派生データに不正座標を渡さない。未返却Stageを表示済みとしない。GPU転送禁止の実機確認は後続 |
| RV-P1-IT-034 | Body/Cloth/CP/Anchor/支持判定/取得済み法線/重力/Inspectorの設定切替 | 対象表示データだけを有効/無効にする。取得不能情報の補完やSolver再実行なし |

#### 6.4.1 共有状態・表示連動テスト実装（RV-04-04-D）

- [integration_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/integration_tests.rs) にIT-028～034を先行配置する。既存ViewerState、Stage参照、CP選択、DisplayUpdates、ExecutionControllerを実運用のGUI/Application操作経路で結合するテスト。初期正常結果は実共通execute_caseによって準備し、合成Debugによる正常描画データの代替はしない。初期設定には先行state fixtureを利用し、実結果で置換してからApplicationに渡す。初回自動Fit、幾何の詳細・GL・egui実ウィンドウは他テストの対象。
- IT-028はBasic/GSR×全7 Stage、3D/2D Projection実提出データとInspectorのCase/Stage/選択キー・実CP座標・取得済み法線/離隔を照合する。IT-029は各Viewの実提出マーカーの論理pixel座標から一意の候補を選び、3Dクリック→2Dクリックで共通選択と両View/Inspectorの反映を確認する。クリック半径0.01はテスト用で製品初期値ではない。2DはProjectionモードを利用（幾何詳細は第7章）。3D遮蔽の数値判定・GPUの選択可否は実機へ引継ぐ。
- IT-030はBasic/GSR各系統から同一Caseの実Worker再計算、次の旧Completed確定後・送信前のBeforeTerminalゲートで完全置換となる別Case要求を登録、旧Completed受信不採用、別Case採用を順に検査する。Application自身の実通知受信/採用を使用し、テストから直接結果採用しない。旧正常結果の入力Arc同一性、選択/Stage保持、別Caseの選択解除と各表示更新、実Execute ID列1,2,3を照合する。
- IT-031は3D/2Dの片側非表示各1変種。Stage/選択/両領域サイズを複数回変更する実操作について非表示側の作業未開始、可視側/Inspector更新、再表示後最新Stage/CPに対応する実提出データを検査する。IT-032は両系統のカメラ、断面平面、選択＋Anchor表示設定、同一値再設定をApplication経由で行い、実際に開始されたUpdateTask集合と原本/固有状態を照合する。変更分類をテストから直接invalidateせず、Applicationが判定してDisplayUpdatesに接続する。
- IT-033は両系統×異常座標NaN/+Inf/-Inf（6変種）。先行Workerのcase_failure境界から実正常結果をコピーして1座標に異常値を注入した型付きFailedを返す。実チャネル/GUI採用処理/診断保持と正常geometry・資源更新への不流入を検査する。異常値検出自体は先行UT-017～019/IT-009～012、捕捉panic等の分類はIT-021～023に対応する。本テストでは別CaseのFailedが来た場合に直前の正常採用結果を保持し、異常診断を別管理する暫定契約とする。直前の正常表示を失敗Caseの結果として見せないことと、診断の具体表示方法は後続WT/VTで確認する。異常原本はNaN payloadを含めビット一致を照合する。
- IT-034は両系統×Body/Cloth/CP/Anchor/Support/Normal/Gravityの個別OFF/ON、Inspector非表示中Stage変更と再表示。実提出データの描画項目別要素数を比較し、他項目は独立保持する。3D全項目が存在する代表Finalを利用し、2Dは実取得項目のみ比較する。Bridgeで法線が生成されずInspectorも未取得のままとする。遮蔽CP表示を許可し、別項目の可視性による副次的遮蔽をこのテストの合格条件にしない。色・線幅・見やすさの決定ではない。

暫定Application内部契約（製品公開APIの決定ではない）:

- ViewerApplication::from_parts(ExecutionController, ViewerState) は明示的に正常結果を採用済みのヘッドレス利用境界。view() -> &ViewerState、set_stage/set_camera/set_section/set_panels、select_cp(CpKey) -> bool、click_3d/2d(logical_px: DVec2, radius_px: f64) -> Option<CpKey> は実GUI操作と共通経路。DisplayItem（Body/Cloth/Cp/Anchor/Support/Normal/Gravity/Inspector）、set_item_visible(item,bool)、set_show_occluded_cp(bool)は表示設定操作。Inspector表示はPanelState.inspector_visibleに反映し、非表示中のInspector更新は保留する。操作による実変更を判定し、各依存dirtyを設定する。同一設定再投入は更新なし。
- enqueue_request(request,pairwise_facts)、dispatch_ready()、poll_worker() -> Result<Vec<NoticeEffect>, ...>、begin_shutdown()、join_worker() は所有する実ExecutionControllerを利用。poll_workerは正常/異常/不採用の実通知を受信し、先行accept_display_noticeと表示状態に適用した効果を返す。last_failure() -> Option<&WorkerFailure> は診断原本の参照。正常結果以外は正常geometry更新対象にしない。更新操作からの暗黙要求の有無は実Execute送信ログとdispatch_readyの空確認で検査する。正常終了・joinを実行する。
- テスト専用 update_display_with_test_sink(&mut dyn FnMut(DisplayObservation)) -> Result<(), ...> は通常のApplication更新ディスパッチと同じCPU処理・キャッシュ経路を使い、GL/Painter等の外部提出のみを成功応答のテストsinkに置換する。DisplayObservation::TaskStarted(UpdateTask)は実処理開始の観測であり、予定タスク列の転記ではない。Frame3d(Frame3d)/Frame2d(Frame2d)/Inspector(InspectorFrame)は実際の提出直前のデータをテスト観測用に所有可能な形で返す。テストsink自身は計算・採用・描画派生を代替しない。実際のGPU更新・遮蔽判定・再描画タイミングは未検証。
- Frame3d/Frame2dはcase,stage,selected: Option<CpKey>のうちcase/stageは対応するCaseDescriptor/Stage、selectedのみOption。cp_markersは提出対象の実CPマーカー列でkey/world_m/logical_pxを持ち、2Dはplane_m: DVec2も持つ。world_mは元CPのf64座標、logical_pxは表示/Picking共通座標、plane_mはf64断面平面座標。item_count(DisplayItem)は実提出された該当描画要素数であり設定値の0/1変換ではない。InspectorFrameはcase/stage/selectedとdetails（現在StageのOptionのCP表示情報）を持つ。描画要素の色、マーカー形状等は固定しない。観測用フレームのコピーを通常のViewer状態に常時重複保持する決定ではない。
- 実Workerのゲート・終端待ちはmpscと30秒停止防止ガードを使用し、任意sleepや性能保証値を用いない。テストの表示更新は同期的な処理を前提とし、GPU/eguiへの実提出や異常表示品質はWT/VTに残す。

RV-04-04先行コード28/53、Phase 1自動テスト86/117。Viewer crate/製品実装/mod.rs未作成、未接続・未コンパイル・未実行・カバレッジ未計測。次は第7.1節UT-053～058（カメラ・座標変換）。

## 7. 3Dカメラ・2D断面・幾何演算テスト（RV-03-06 計算系承認扱い）

対象: RV-01-10/11/15/17/18、暫定設計第7～9章、RV-02-05/06/26～29。2026-12-30の利用者指示により、承認済み設計に沿う計算系テスト仕様は個別承認を省略する。計算結果の検証は省略しない。表示の観察性・操作感・近似精度の最終評価は実機の描画結果に基づく。

### 7.1 カメラと座標変換

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-053 | 既知の3D点について透視/平行投影を計算 | 注視点は画面中央、右/上方向は画面上の対応方向、透視では深度に応じ縮尺が変化、平行では深度非依存。レンダリングとPickingで同じ投影条件を使用 |
| RV-P1-UT-054 | Orbit回転、Pan、ズームを個別に操作 | 回転は注視点周り、Panはカメラと注視点の相対関係を保持、ズームで対象の見かけの大きさが意図方向に変化。有限有効状態を保持 |
| RV-P1-UT-055 | 六方向プリセットを選択し基準軸を観測 | ±X/±Y/±Zの対応する視線方向、上下方向の定義を保持。Y軸方向の視点でも退化しない |
| RV-P1-UT-056 | 有限のBody/Cloth包含範囲にFit、選択CP注視を実行 | Fitで対象範囲を画面内に収める。選択CP注視の座標は実CPの現在Stage位置。Solver原本を変更しない |
| RV-P1-UT-057 | 初回結果採用、ケース/Stage/再計算/パネル変更を順に実行 | 初回のみ自動Fit。以後は明示Fit/カメラ操作を除き状態を保持 |
| RV-P1-UT-058 | 異なる表示領域寸法・DPIで既知の投影点とPicking位置を照合 | 縦横比、論理ピクセルへの変換、領域オフセットが一致。3D投影と2D断面座標変換は別。無効領域を正常投影扱いしない |

#### 7.1.1 カメラ・座標変換テスト実装（RV-04-04-E）

- [camera_tests.rs](../../reference/crates/sansacloth-reference-viewer/src/display/camera_tests.rs) にUT-053～058を先行配置する。既知座標・独立計算式と先行ViewerState/Stage fixtureを使用し、Solver実行、GL/実ウィンドウ、snapshot変更を行わない。既存CameraState/SectionStateとCP Picking契約を維持する。
- UT-053は透視/平行投影について注視点中央、±X/±Y方向、異なる深度での縮尺、カメラ背後点の除外を確認する。既知の縦FOV 90度、平行投影高さ4m、800×400論理pixel、原点(24,40)を用い、独立期待pixelとCPU投影・描画向け同一行列から算出したpixelの双方を比較する。GPUへの実行列転送・texture上下方向は後続IT/WT。
- UT-054は両投影についてOrbitの注視点/距離維持、正yaw 90度、pitch操作と極付近の有限有効基底、カメラ平面内Panでeye/target相対位置維持、ズーム拡大/縮小と不正倍率拒否を検査する。マウスドラッグの感度や符号変換、ズーム限界・極付近の制限角は実描画で評価する。
- UT-055は両投影×6方向。視点名は注視点から見たカメラ位置の±軸（視線は反対向き）とし、水平視点up=+Y、+Y視点up=-Z、-Y視点up=+Zを暫定具体化する。注視点/距離/投影を保持し、上・右方向の画面対応とY方向での非退化を確認する。向きのユーザー操作感は後続評価。
- UT-056は両投影×横長/縦長の既知8頂点範囲、空/非有限入力拒否、単一点Fitの有限性、および両投影×Basic/GSRのBodyと現在Stage Cloth全CPのFit、選択CP注視を検査する。画面内に収まることを条件とし具体余白・Fit距離・near/far数値を固定しない。未選択時は注視なし。入力Arc・全Debug/CP原本不変を照合する。
- UT-057はBasic/GSRそれぞれ、明示的な初回正常結果採用と有効領域で自動Fitを確認し、その後のユーザーPan、Stage変更、同一/異Case採用、領域変更/片側非表示・再表示でカメラ保持、明示Fitが引き続き可能であることを検査する。先行ViewerState::newは自動Fit済みの境界と区別する。領域未確定時の実初回起動処理は後続Application/WT。
- UT-058は横長/縦長/正方形の3領域×DPI1/1.25/2、非ゼロ領域原点。独立期待pixel、描画行列、Picking位置、物理pixel変換と2D平面の別座標変換を比較する。ゼロ/負/非有限寸法、非有限原点、不正DPIを正常投影扱いしない。物理寸法が整数となる試験値を用い、非整数サイズの丸め・実FBOテクスチャ方向は後続描画検証で具体化する。

テスト記述用の暫定内部境界:

- CameraState/CameraProjectionは先行第6.2.1節の型を維持（ProjectionはCopy/Debug/PartialEq/Eq、CameraStateはClone/Debug/PartialEq）。ViewportはCopy/Debug/PartialEq、origin_px/size_px: DVec2（GUI全体の論理pixelで左上原点・下向きY）、pixels_per_point: f64。有効な有限正寸法・DPIを前提とし、framebuffer_size_px() -> Option<[u32;2]>、framebuffer_to_logical_px(local_physical_px: DVec2) -> Option<DVec2>は局所左上基準の物理pixelを論理pixelへ戻す。OpenGLの下原点との差は描画境界で変換し二重DPI変換を行わない。
- camera_mapping(&CameraState, Viewport) -> Option<CameraMapping>は描画用f64 view_projection: DMat4と論理pixel投影条件を共通化する。project(world: DVec3) -> Option<ProjectedPoint>はlogical_px: DVec2、depth_m: f64（正のカメラ空間距離、小さいほど手前）を返す。行列のclip x/y/wと画面座標が対応し、カメラ背後点/無効領域は正常Picking対象にしない。実GPU投影の深度範囲・clipping詳細はIT/WTへ引継ぐ。
- orbit_camera(&mut CameraState,yaw_rad,pitch_rad)、pan_camera(&mut CameraState,delta_m: DVec2)、zoom_camera(&mut CameraState,factor: f64)、apply_view_preset(&mut CameraState,ViewDirection)、fit_camera(&mut CameraState,&[DVec3],Viewport) -> boolは実変更/有効操作の内部境界。yawは+Y周り右手系、Panはカメラ右/上方向のm単位移動（入力デバイスの符号/感度は別）、倍率>1は拡大、ViewDirectionはPositiveX/NegativeX/PositiveY/NegativeY/PositiveZ/NegativeZ。無効なFit・ズーム入力は元状態を保持しfalseとする。単一点も有限の有効カメラ状態を作り、具体距離は固定しない。
- ViewerState::fit_current(Viewport) -> boolはBody表示メッシュと現在Stageの全Cloth CPを対象、focus_selected_cp() -> boolは選択実CPの現在Stage位置に注視。from_first_result(result,camera,section,panels,Viewport) -> Result<ViewerState,...>は最初の正常採用結果について有効領域で自動Fitした状態を構築する内部境界。後続adopt_result/set_stage/set_panelsは自動Fitしない。ViewerState::new（既に設定済み状態）、採用手順、既存Solverと表示派生の分離を変更しない。
- section_to_logical_px(&SectionState,Viewport,plane_m: DVec2) -> Option<DVec2>は2D平面点の画面変換。pan_mを表示中心に対応する平面内m座標とし、metres_per_logical_pixelで等方変換、画面Yのみ反転する暫定規則。3D camera_mappingを使わない。断面幾何/2D Pan・Fit操作は第7.2節以降で具体化する。試験の数値誤差許容値1e-10（カメラ基底/座標）・1e-8（論理pixel）は比較用で製品の表示精度/判定半径ではない。

RV-04-04先行コード34/53、Phase 1自動テスト92/117。Viewer crate/製品実装/mod.rs未作成、未接続・未コンパイル・未実行・カバレッジ未計測。次はUT-059～064（断面座標・投影・許容誤差）。

### 7.2 断面座標・投影・許容誤差

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-059 | XY/YZ/XZプリセットと任意方向・位置を設定 | 原点、単位法線、直交する平面内U/V軸が対応。点の符号付き平面距離と2D座標が既知解と一致 |
| RV-P1-UT-060 | 平面上・表裏にある既知点の正射影を計算 | 平面上の点は同じ平面座標、表裏の点は法線方向を除いた投影座標へ対応。投影を接触/貫通とは判定しない |
| RV-P1-UT-061 | 2Dの縦横縮尺、Pan、ズーム、Fit、領域変更を実行 | 原則縦横同一縮尺、表示位置/縮尺が操作に対応。断面の世界座標、Solver原本は変化しない |
| RV-P1-UT-062 | Bodyと初期Clothの既知AABB、複数Stageの変形位置を用意 | 代表寸法Lは入力時の包含AABB対角線長。Stage切替で変わらない |
| RV-P1-UT-063 | テスト用epsilon_abs/epsilon_rel/Lを与え、絶対項優勢・相対項優勢・同値を検査 | epsilon=max(epsilon_abs,L*epsilon_rel)。Solver衝突、解析断面近似、CP選択の許容値とは独立 |
| RV-P1-UT-064 | 平面距離が0、±epsilon内、±epsilon外、閾値付近の変種を評価 | 設定された断面交差許容値による分類が一貫し、反対符号間で対称。境界規則と暫定初期値は実装前に明記し、表示評価で調整可能。元座標は補正しない |

### 7.3 三角形・Strip線分・解析Bodyの断面

既知解を持つ合成幾何をテストに用いる。生成元、実CP、補間交点および表示用近似を区別する。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-065 | Strip線分の両端が同側、反対側、片端が平面上、両端が平面上、同一点の変種 | 交差なし/点/線分を区別。反対側では線分内の正しい交点。元の実CPと派生交点を区別し架空のCP IDを生成しない |
| RV-P1-UT-066 | 三角形の全頂点同側、平面横断、頂点接触、辺接触、全面共面の変種 | 交差なし/点/線分/共面三角形を区別し、既知の交点・辺に一致 |
| RV-P1-UT-067 | 共面の2三角形からなる四角形および離れた複数領域を切断 | 共面内部辺を外周と誤表示しない。外周と独立領域を保持し、存在しない接続を追加しない |
| RV-P1-UT-068 | 隣接三角形・連続Stripの共通頂点/辺に由来する重複交点を生成 | 同じ交差要素を重複外周として表現せず、異なる実CP/独立領域を誤結合しない。重複排除の許容条件は実描画も確認して調整 |
| RV-P1-UT-069 | 平面、凸面、浅い凹面、深い凹面の解析Bodyを既知の軸平面で切断 | Fixtureの既知式、外形、中心高さ/深さに対応。近似生成の場合は近似として記録。形状の符号・向きが正しい |
| RV-P1-UT-070 | Body Transformを含むFixture（SR-003）を切断し、変換済みの既知幾何と比較 | Body姿勢と断面平面の座標系が一致し、回転を二重適用しない。解析形状とメッシュの生成元を区別 |
| RV-P1-UT-071 | Section/Projection/Combinedで同一入力の表示派生データを生成 | Sectionは交差要素、Projectionは投影要素、Combinedは両者を区別。実CP/投影CP以外に選択IDを付与しない |
| RV-P1-UT-072 | 同一入力を複数Stage・断面位置で再生成し原本と比較 | f64原本を変更せず、平滑化・補正・架空接続を行わない。未交差状態を架空点で埋めない |

### 7.4 カメラ・断面連動（結合）

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-IT-035 | 3Dの視点・投影・Fit・選択CP注視を順に操作 | 表示座標とCP選択座標が同じ変換を使用。Solver再実行なし |
| RV-P1-IT-036 | 2D断面位置・方向を変更し3D断面平面表示と比較 | 同じ世界座標の平面設定を参照。3Dカメラ操作が2D断面平面を勝手に変更しない |
| RV-P1-IT-037 | 解析/メッシュ断面を個別、必要時は両方生成 | 生成元と近似/厳密を識別し、必要な処理のみ行う。Solver Queryや元形状を切り替えない |
| RV-P1-IT-038 | Basic/GSRでStage・Section/Projection/Combinedを切替 | 正しいStageのStripとBodyに由来する表示が更新され、既存CP選択・座標・描画設定との対応を維持 |
| RV-P1-IT-039 | 2DのPan/ズーム/Fitと3Dの操作を行い各状態を検査 | 共通状態を保ち固有状態を独立に更新。表示変更のみで新規Solver要求を発行しない |

許容誤差の実装初期値・境界包含規則・幾何の退化入力処理はテストコード作成前に具体化する。画面上の近似品質は現時点で合格とはしない。

## 8. 旧実装との回帰テスト（RV-03-07 計算系承認扱い）

対象: RV-01-01/03/08～09/12/17～18、暫定設計第1/3～5章。既存検証の期待値を新Viewer出力から再生成しない。独立した既存ソース、保存済み出力および既存テストを基準にする。

2026-12-30時点: reference/validation/surface-response-result/basic-v1 にBasic 30ファイルとGSR-007L-integrated.jsonが存在。GSR-007L-full-stage.jsonは同ディレクトリで未確認。Full Stage生成コードは存在するが明示実行でファイルを書き込むため、正本作業ツリーを直接上書きせず、必要時は変更前の基準コミットを別作業ディレクトリに用意し出力を比較用に確保する。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-RT-001 | 既存Cargo Workspaceの通常テストを変更前後で実行 | 既存core/fixture/referenceテストが退行しない。既存ignored snapshot生成は通常テストから区別し、未実行をPASS扱いしない |
| RV-P1-RT-002 | Basic全30ケースを共通実行APIで計算し、既存Exporterの保存結果30ファイルとStable IDで比較 | 4,410 CPの既存support/contact/各Stage位置/最終面位置・法線・離隔・集計・Case ID/formatの互換性。Basic contactの既存式 separation <= collision_tolerance_m を維持 |
| RV-P1-RT-003 | GSR全36ケースを共通実行APIで計算し、保存済みIntegrated結果と構造化Case/Stable IDで比較 | 324 CP、既存各Stage・support/contact・最終面情報、入力条件が一致。Contactは既存is_surface_contactの規則。Case IDのC0/C5/C10維持 |
| RV-P1-RT-004 | 基準コミットの既存Full Stage生成経路を隔離実行して比較用結果を取得し、新APIの結果を照合 | 同じ36ケース・324 CP、C0/C05/C1のFull Stage ID、全取得項目の互換性。比較用参照の確保ができない場合は未実施として記録しPASSにしない |
| RV-P1-RT-005 | 全66ケースについて直接既存Solverと共通ケース実行の同一条件結果を比較し、通常表示操作も実行 | Raw f64結果とCP対応は同じ。表示操作後も原本不変。GSRの非ゼロGravity/Conformityが少なくとも1点を変位させる既存検証条件を維持 |
| RV-P1-RT-006 | 実行前後の既存正本snapshot/Fixture・交換形式・期待値・Solver公開API/ソース差分を照合 | テスト出力による上書き・期待値すり替え・既存Solverアルゴリズム変更なし。共通化のための追加実装と既存部の変更を区別 |

既存比較基準: Basicの保存結果については既存OSR006の比較ルーチン（ベクトル成分最大絶対差、位置/離隔1e-12 m、法線成分1e-12、support/contact完全一致）をViewer同一Reference回帰の暫定比較基準に利用する。GSR-007Lは既存テスト仕様の1e-6（位置/離隔m、法線は無次元）およびsupport/contact完全一致を維持する。直接同一実行条件比較は原本の一致を要求し、保存形式を経由した差は既存基準と最大差を記録する。閾値は表示品質の判定基準ではなく、失敗時に期待値や閾値を自動更新しない。

## 9. Windows実機・目視評価テスト（RV-03-08 承認済み）

対象: RV-01-08～12/15/17/18、暫定設計第7～9章。自動テストは計算・状態・互換性を判定し、実機評価は表現が理解しやすく形状妥当性を観察できるかを重視する。目視テスト仕様の確認は評価結果の承認ではない。

### 9.1 実機機能・描画基盤

Windows 11の実機を使用。commit、Rust版、依存解決、GL情報、実行ログ・スクリーンショット等を記録。共通バックアップ方針に従い、検証証跡はD:\WORKPLACE\M1SH\DEV\Backups\SansaCloth\（検証番号）に保存しTempを使用しない。具体コマンドと実行手順はRV-06で確定する。

| テスト番号 | 前提・操作 | 期待結果 |
|---|---|---|
| RV-P1-WT-001 | Windowsで既存WorkspaceとViewerをビルドし起動 | Rust/依存解決とOpenGL 3.3以上の実際の環境を確認、GUI/Worker起動。エラーがあれば記録しPASS扱いしない |
| RV-P1-WT-002 | 3D/2D/同時表示を切替、領域を連続リサイズ・DPI変更 | GL共有/FBO完全性・深度・色・上下方向・DPI・GL状態復元を確認。描画が破綻せずGPU色texture登録が無制限に増加しない。CPU画像転送を通常表示経路に使わない |
| RV-P1-WT-003 | Case実行・Stage切替・再計算中にGUI操作 | Worker実行とUIが分離、画面応答・通知が確認でき、旧結果上書きなし。操作だけでSolver再実行しない |
| RV-P1-WT-004 | 片側パネル非表示・再表示、静止時/操作時の更新ログを確認 | 非表示側の表示専用処理は停止/保留、再表示時最新情報。通知/操作で必要な描画。無条件常時描画を行わない |
| RV-P1-WT-005 | 3D/2D表示でCP選択、遮蔽・表示無効化、断面外、パネル切替を実行 | 実際に見える選択対象とクリック結果が対応。選択保持/解除、Inspector連動を確認。遮蔽を表示設定と連動 |
| RV-P1-WT-006 | テスト用異常結果・捕捉可能panicをViewerに通知 | 異常の分類・取得済み原本の診断保持、不正座標GPU転送なし。Worker継続可能時に次要求を処理。実装の観測機構で転送を確認 |
| RV-P1-WT-007 | 待機中/実行中に終了、再起動を検証 | Workerの協調停止・join、所有するGPU資源の解放、登録済みtextureの重複解放防止。GLエラーや終了異常を記録 |

### 9.2 代表ケースの目視評価

初回候補（全66ケースの目視を必須としない）。Basicの平面/凸/側面/浅凹/深凹、GSRの凸/浅凹/深凹、両端/片端、Gravity ON/OFF、Conformity 0/0.5/1が含まれるよう8ケースを選定した。実際の描画で問題が確認された場合は条件を追加する。

| 系統 | Case ID |
|---|---|
| Basic | SR-001-C0-G0 |
| Basic | SR-002-C05-G1 |
| Basic | SR-003-C1-G1 |
| Basic | SR-004-C1-G1 |
| Basic | SR-005-C05-G1 |
| GSR | GSR-007L-convex-both-G0-C0 |
| GSR | GSR-007L-concave_shallow-one-G1-C05 |
| GSR | GSR-007L-concave_deep-both-G1-C1 |

| テスト番号 | 前提・操作 | 評価観点 |
|---|---|---|
| RV-P1-VT-001 | 代表ケースを3D表示し全7 Stageを切替、視点を変える | BodyとClothの位置関係、支持/変形/離隔の推移、不連続や貫通を観察できるか。表示による平滑化や破綻隠蔽なし |
| RV-P1-VT-002 | 代表ケースをSection/Projection/Combinedで観察し断面位置/方向を変更 | 断面形状と投影の違いが理解できるか、凹凸や離隔が視認できるか。近似と実CPの区別、共面内部辺の誤表示なし |
| RV-P1-VT-003 | 3D/2D/Inspectorを同時表示しCP、Anchor、支持判定、法線、重力を切替 | 色・線幅・点サイズ・透過・表示ラベル・数値が読め、CP対応とStage変更が理解できるか |
| RV-P1-VT-004 | 回転/Pan/ズーム/Fit、六方向視点、投影切替、パネル調整を操作 | 操作が自然で、対象を見失わず観察可能か。表示切替/再計算で不要な視点初期化がないか |
| RV-P1-VT-005 | 解析/メッシュ断面を比較し、重複や近似、表示の欠落を観察 | ソースの相違を識別でき、観察に支障がないか。断面精度の調整が必要なら対象Case/Stage/断面条件を記録 |
| RV-P1-VT-006 | 異常診断状態と正常状態の切替を観察 | 異常が隠蔽されず正常結果と区別できるか。取得不能な値を補って正常に見せていないか |

目視は画面キャプチャと所見を記録し、未評価/評価済みを区別する。視認性・操作感・線幅/点サイズ/色・近似分割等の具体的な合否は実描画を確認して利用者判断とする。計算テストの成功を目視評価の代替としない。

## 10. テスト仕様統合・完了条件（RV-03-09 承認済み）

### 10.1 件数・対応

| 分類 | 番号範囲 | 定義数 |
|---|---|---:|
| 単体 | RV-P1-UT-001～072 | 72 |
| 結合 | RV-P1-IT-001～039 | 39 |
| 回帰 | RV-P1-RT-001～006 | 6 |
| Windows実機 | RV-P1-WT-001～007 | 7 |
| 目視 | RV-P1-VT-001～006 | 6 |
| 合計 | | 130 |

件数は仕様上のテスト番号数であり、個別のケース・変種や実行数ではない。全66ケースの自動検証と代表8ケースの初回目視評価を維持する。

### 10.2 要件との対応（Phase 1）

UT/IT/RT/WT/VTは上記接頭辞 RV-P1- を省略したもの。以下は暫定設計第10章との照合であり、後続Phaseの要件を削除せず未実施をPASS扱いしない。

| 要件 | Phase 1の検証対応 | 後続範囲 |
|---|---|---|
| RV-01-01 | IT-001～003、IT-028、IT-038、VT-001 | Snapshot等 |
| RV-01-02 | UT-020～030、IT-013～021、IT-030、WT-003 | 入力変更/debounce/Reset等はPhase 2、Snapshotは後続 |
| RV-01-03 | UT-009、IT-008、RT-005 | ContinuousはPhase 2 |
| RV-01-04 | IT-013～021、UT-029～031、IT-032、WT-003～004 | Run/Pause/Step/Interval等の拡張はPhase 2 |
| RV-01-05 | 本Phase対象外 | Phase 3 |
| RV-01-06 | 本Phase対象外 | Phase 4 |
| RV-01-07 | 本Phase対象外 | 手動変更Phase 2、シナリオPhase 4 |
| RV-01-08 | UT-017～019、IT-009～012、IT-021～023、UT-038、IT-033、WT-006、VT-006 | 一般異常検出/設定/強調はPhase 3 |
| RV-01-09 | UT-018、IT-009～012、IT-033、VT-006 | 検出対象段階の項目別設定等はPhase 3 |
| RV-01-10 | UT-032～052、UT-053～072、IT-028～039、WT-002/005、VT-001～005 | 初期重ね/比較/一般異常等は後続 |
| RV-01-11 | UT-040～048、UT-057、IT-028～031、IT-038、VT-001/004 | 詳細比較/重ね/差分等はPhase 3以降 |
| RV-01-12 | UT-001～016、IT-001/006、RT-002～006 | 外部入力等はPhase 5 |
| RV-01-13 | 本Phaseの製品機能対象外（テスト証跡のみ別途取得） | Phase 4 |
| RV-01-14 | 本Phaseの製品機能対象外（全66ケース自動テストとは区別） | Phase 5 |
| RV-01-15 | UT-033～036、UT-039～052、IT-028～034、WT-004/005、VT-003 | 集計/履歴グラフ/比較差分等はPhase 3 |
| RV-01-16 | 本Phase対象外 | Phase 5 |
| RV-01-17 | IT-001/008/013、RT-001/006、WT-001～007 | 他OS等は後続 |
| RV-01-18 | UT-001～072、IT-001～039、RT-005/006、WT-001～007 | 後続機能の責務分離・拡張は各Phase |
| RV-01-19 | 工程管理上の確認。本書とWorklogで各工程・Phase 1の範囲を管理 | Phase 2～5を削除しない |

### 10.3 単体カバレッジ測定方針

100%の要求を維持する。以下はRV-03-09で承認済みの測定方針であり、具体的な測定環境はRV-04で確認する。未実装のコードや未計測の値を合格としない。

- 今回追加・変更する自プロジェクトの計算、Query、実行制御、状態管理、表示派生、選択、カメラ・断面幾何および描画更新の判定ロジックは単体テスト対象。既存crate内の共通化コードも対象。依存crate全部を一律に測定対象とはしない。
- GUI/OS/GL実呼出しと計算・判定を分離する。実機依存呼出しそのものはIT/WTで確認する候補とし、対象外とするソース・理由・対応IT/WT番号を明示して承認を得る。GUIモジュール全体や未到達分岐の一律除外は認めない。
- 単体対象の行・関数・分岐カバレッジ100%を目標兼完了条件とする。計測環境による分岐測定可否をRV-04で確認し、計測不可能な項目を達成済みとは扱わない。範囲変更や例外が必要なら理由と代替検証を明示して別途確認する。
- RustのLLVMベース計測（cargo-llvm-cov候補）を用いる。利用可能なツール版、toolchain、実行方法、対象・除外パス、単体テストのみの計測条件をRV-04で確定する。既存CIのfmt/clippy/cargo testは維持し、現時点では新しい依存追加・インストール・CI変更を行わない。
- 単体測定に結合・回帰・実機テストを混在させて100%達成を宣言しない。対象別/全体の測定値、未到達箇所、実行したテスト番号、実行環境、commit、計測コマンドを証跡に残す。
- 計測のための本番Solver挙動変更・アサーション無効化・期待値変更をしない。テスト用異常注入/同期点は既存設計境界に限定する。

### 10.4 RV-04以降への引継ぎ

| 工程 | 内容 |
|---|---|
| RV-04-01 | 既存Workspace/CI、テスト配置・実行方法、テスト専用観測境界、計測ツールと対象を確認。基準コミットと隔離証跡を確保 |
| RV-04-02 | 入力/識別/Query/共通実行/NaN・InfのUT/ITを実装 |
| RV-04-03 | Worker・要求管理のUT/ITを実装 |
| RV-04-04 | Stage・CP・Dirty Flag・幾何・カメラ・断面のUT/ITを実装 |
| RV-04-05 | 回帰テストと実機/目視手順・記録様式、全テスト番号との対応を整理し、テスト実装の完了確認 |
| RV-05 | テストコードを先に完成させた上で機能実装。既存Solverアルゴリズム変更なし |
| RV-06 | 全自動テスト・カバレッジ・Windows実機・利用者による目視評価。結果に応じ調整・再検証 |

RV-04の具体的な配置/シグネチャはテストコード作成に必要な範囲で決定する。実装前のテストが機能未実装で失敗/コンパイル不能の場合はその状態を明示し、テストを通すための機能実装や合格の仮装は行わない。必要な最小API宣言と機能実装を区別する。

RV-03完了判定は、番号付きテスト仕様・Phase 1要件照合・測定方針および引継ぎ確認とする。HLDocS正式文書化は既定どおり保留し、今回の開発工程完了条件に含めない。RV-03完了は実機動作・数値合格・カバレッジ達成・目視合格を意味しない。

2027-01-01 利用者承認OK: RV-03を完了し、RV-04-01へ移行する。実行・カバレッジ測定・表現評価は未実施。既存設計に沿う計算系テストは個別承認不要とし、表示品質は実描画で評価する。

## 11. 参照元

- [既存CI](../../.github/workflows/ci.yml)（blob c8c78d6a89688ebcaf8c6f1c0ef263c3cbe920e4）
- [Cargo Workspace](../../reference/Cargo.toml)（blob 5bc873bf5438e6c26ebd1da2779290de65df5c6e）
- [Reference Viewer 要件定義](../../docs/ja-JP/draft/specification/reference-viewer-requirements.md)（blob 3c333c4026ee473d69779cb7e2aa94b9533e6cea）
- [Phase 1暫定設計書](./reference-viewer-phase1-design-review.md)（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）
- [Test Definition Model](../../docs/ja-JP/draft/specification/test-definition-model.md)（blob 4bc98081d24489f9597b10d6daf51ae0932791ba）
- [Validation Fixtures](../../docs/ja-JP/draft/specification/validation-fixtures.md)（blob f4f35be62f8cc05cc9d8427c800dcc9aa7388374）
- [FixtureExchange](../../reference/crates/sansacloth-fixture/src/exchange.rs)（blob ae0517031c9858a891281d0087af055411545bc5）
- [Reference Solver](../../reference/crates/sansacloth-reference/src/lib.rs)（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）
- [Basic Exchange exporter](../../reference/crates/sansacloth-reference/examples/export_surface_response_result_matrix.rs)（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）
- [GSR Full Stage](../../reference/crates/sansacloth-reference/tests/gsr_007l_full_stage_snapshot.rs)（blob 6986f0bd23beaff3ff426fa42939621bfa816053）
- [GSR-007Lテスト仕様](../../reference/validation/GSR-007L-test-spec.md)（blob b1a9dca555293588e0944ece0714e27c07e8f074）
- [保存結果ディレクトリ](../../reference/validation/surface-response-result/basic-v1/)
- [OSR006既存比較](../../engines/o3de/pc/probe/Editor/Scripts/SansaCloth/sansacloth_osr006_full_compare.py)（blob 1d8cb0619b4d5fdf29d1e12ada0c503e348c3eaa）
- [比較ルーチン](../../engines/o3de/pc/probe/Editor/Scripts/SansaCloth/sansacloth_surface_response_compare.py)（blob b3c05ac5b8e21f4f266b1fd46fe8bcf6aa3e3f11）
- [GSR Integrated](../../reference/crates/sansacloth-reference/tests/gsr_007l_integrated_snapshot.rs)（blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）

---

[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

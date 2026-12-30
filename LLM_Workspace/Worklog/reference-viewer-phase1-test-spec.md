[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

# Reference Viewer Phase 1 テスト仕様（暫定）

2026-12-30 / RV-03-07 / 作成中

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

入力生成・識別、共通実行・Query・異常停止の仕様を順次作成する。Worker・要求管理、Stage表示・表示状態・CP選択の仕様を追加する。幾何・回帰を追加する。実機、目視の詳細仕様は後続で追加する。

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

### 6.3 Dirty Flag・更新状態（単体）

依存する処理のみを更新する既定方針に基づく。フラグ名・粒度・実際の描画資源更新方式は実装前の具体化対象とする。

| テスト番号 | 前提・操作 | 期待結果（全変種が成立してPASS） |
|---|---|---|
| RV-P1-UT-049 | Solver結果/Stage/カメラ/断面/選択/表示設定/領域サイズの変更を個別に投入 | 各変更に依存する派生データ生成・資源更新・描画を更新対象とする。無関係な結果・状態は保持。表示だけの変更でSolver再実行要求を生成しない |
| RV-P1-UT-050 | 状態変化なし、更新成功、更新失敗の変種を評価 | 不要な派生データ生成・GPU資源再作成を行わない。成功した更新のみ該当フラグ解除。失敗時は更新必要状態を保持 |
| RV-P1-UT-051 | 片側パネル非表示中にSolver結果/Stage/設定を複数回変更し再表示 | 非表示側の表示専用処理は停止または保留。共通状態と必要な検証処理は継続。再表示時は最新状態で更新し、過去の表示状態を復元しない |
| RV-P1-UT-052 | GUIの再描画要求、3D描画更新、Request ID変更を個別に観測 | GUIフレーム更新と3D描画更新を区別し、Request IDとDirty Flagを混同しない。必要な更新のみ行う |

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

## 9. 参照元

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

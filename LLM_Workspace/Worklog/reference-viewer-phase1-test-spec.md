[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

# Reference Viewer Phase 1 テスト仕様（暫定）

2026-12-29 / RV-03-04 / 作成中

## 1. 基本方針（RV-03-01 承認A案）

- Phase 1のみ対象。要件・承認済み設計を変更しない。HLDocS正式文書化は保留。
- 自動検証はBasic Exchange全30ケース、GSR-007L全36ケース（計66）。既存GSRの2種類のsnapshotは同一36ケースとして扱う。
- 単体、結合、既存回帰、Windows実機、目視を別の判定軸とする。目視は代表ケースで実施し、問題発見時に対象を追加する。全66ケースの目視は必須としない。
- 全テストに一意の番号、対象要件/設計、前提・操作、期待結果、判定根拠を付ける。パラメータ化テストは同一番号の下でCase IDまたは入力変種を識別し、個別結果を残す。
- 単体テストのカバレッジ100%を必須とする。対象・計測方法とGUI/GL実機検証境界は後続で具体化する。未計測・未実施をPASS扱いしない。
- 入力・既存期待値・交換データ形式を変更しない。テスト実行で正本snapshotを上書きしない。数値は既存の比較基準を再利用し、目視評価に根拠のない数値閾値を追加しない。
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

入力生成・識別、共通実行・Query・異常停止の仕様を順次作成する。Worker・要求管理の仕様を追加する。表示、幾何、回帰、実機、目視の詳細仕様は後続で追加する。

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

## 5. Worker・要求管理テスト（RV-03-04 確認案）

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

## 6. 参照元

- [Reference Viewer 要件定義](../../docs/ja-JP/draft/specification/reference-viewer-requirements.md)（blob 3c333c4026ee473d69779cb7e2aa94b9533e6cea）
- [Phase 1暫定設計書](./reference-viewer-phase1-design-review.md)（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）
- [Test Definition Model](../../docs/ja-JP/draft/specification/test-definition-model.md)（blob 4bc98081d24489f9597b10d6daf51ae0932791ba）
- [Validation Fixtures](../../docs/ja-JP/draft/specification/validation-fixtures.md)（blob f4f35be62f8cc05cc9d8427c800dcc9aa7388374）
- [FixtureExchange](../../reference/crates/sansacloth-fixture/src/exchange.rs)（blob ae0517031c9858a891281d0087af055411545bc5）
- [Reference Solver](../../reference/crates/sansacloth-reference/src/lib.rs)（blob 46e20ef7cff5d74e8d94d5524c154b639c265955）
- [Basic Exchange exporter](../../reference/crates/sansacloth-reference/examples/export_surface_response_result_matrix.rs)（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）
- [GSR Full Stage](../../reference/crates/sansacloth-reference/tests/gsr_007l_full_stage_snapshot.rs)（blob 6986f0bd23beaff3ff426fa42939621bfa816053）
- [GSR Integrated](../../reference/crates/sansacloth-reference/tests/gsr_007l_integrated_snapshot.rs)（blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）

---

[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

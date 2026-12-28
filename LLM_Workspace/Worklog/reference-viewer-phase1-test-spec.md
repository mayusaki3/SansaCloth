[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

# Reference Viewer Phase 1 テスト仕様（暫定）

2026-12-28 / RV-03-02 / 作成中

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

本版は入力生成・識別の単体テストから作成する。共通実行、異常、要求管理、表示、幾何、回帰、実機、目視の詳細仕様は後続で追加する。

## 3. 入力生成・識別テスト（RV-03-02 確認案）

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

## 4. 参照元

- [Reference Viewer 要件定義](../../docs/ja-JP/draft/specification/reference-viewer-requirements.md)（blob 3c333c4026ee473d69779cb7e2aa94b9533e6cea）
- [Phase 1暫定設計書](./reference-viewer-phase1-design-review.md)（blob cde03d2dbcde37e0eebe9b4d7dbd2efcf1a4e6b4）
- [Test Definition Model](../../docs/ja-JP/draft/specification/test-definition-model.md)（blob 4bc98081d24489f9597b10d6daf51ae0932791ba）
- [Validation Fixtures](../../docs/ja-JP/draft/specification/validation-fixtures.md)（blob f4f35be62f8cc05cc9d8427c800dcc9aa7388374）
- [FixtureExchange](../../reference/crates/sansacloth-fixture/src/exchange.rs)（blob ae0517031c9858a891281d0087af055411545bc5）
- [Basic Exchange exporter](../../reference/crates/sansacloth-reference/examples/export_surface_response_result_matrix.rs)（blob 9411ca5df3ba1a4c19b1379650800f0e1efa714e）
- [GSR Full Stage](../../reference/crates/sansacloth-reference/tests/gsr_007l_full_stage_snapshot.rs)（blob 6986f0bd23beaff3ff426fa42939621bfa816053）
- [GSR Integrated](../../reference/crates/sansacloth-reference/tests/gsr_007l_integrated_snapshot.rs)（blob d56a2c6ddfee2b139053e1c8c316f1408c4b490a）

---

[SansaCloth](../../README.md) > [LLM_Workspace](../) > [Worklog](./) > Reference Viewer Phase 1 テスト仕様（暫定）

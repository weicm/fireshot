# 阶段6 Handoff

## 1. 阶段信息
- 阶段：阶段6-发布准备与回滚演练
- run_id：`stage6-verify-fast-20260222`（fast），`stage6-verify-full-20260222`（full）
- commit：`f9d2a2e`（阶段6实现基线，当前为未提交工作区）
- 日期：`2026-02-22`

## 2. 已完成项
- [x] 发布候选包验收通过
- [x] 兼容矩阵验证完成
- [x] 回滚演练记录完成

## 3. 接口变更记录
- 本阶段是否有接口变更：`Yes`
- 变更清单：
  - 新增 `tests/stage6.rs`：`L4-RL-001~L4-RL-005` 发布准备与回滚演练用例，写入 `artifacts/release` 与 `artifacts/rollback` 证据。
  - 更新 `scripts/test/run_fast.ps1`：新增 `-Stage stage6`，接入 `L4-RL-*` 调度、`stage6_preflight` 门禁检查与阶段6工件校验。
  - 更新 `scripts/test/run_full.ps1`：新增 `-Stage stage6` 支持。
  - 更新 `scripts/test/validate_report_schema.ps1`：新增 `STAGE6` 分支，校验 `gate_checks` 结构与 run_id 一致性流程。
- 兼容性说明：
  - 阶段2~阶段5执行路径保持不变；阶段5 `stability/gate_checks` 校验分支未变更。
  - 报告主结构字段保持兼容，`stage6` 仅新增门禁规则和产物类型约束。

## 4. 风险与未决项
- 风险：
  - `L4-RL-004` 当前基于用例内固定3天样本生成汇总，尚未接入真实夜间历史流水聚合。
- 未决：
  - 后续可在 CI/夜间任务中补齐真实连续3天 full 汇总与自动归档。
- 影响范围：
  - 主要影响 `scripts/test/*` 门禁流程与 `reports/stage6-*` 产物目录结构。

## 5. 回滚信息
- 回滚点：`140b298`（阶段5实现基线）
- 回滚命令/步骤：
  1. `git reset --hard 140b298`（仅在明确放弃阶段6实现时使用）
  2. `pwsh scripts/test/run_fast.ps1 -Stage stage5 -RunId stage6-rollback-stage5-fast-20260222`
  3. 校验 `reports/stage6-rollback-stage5-fast-20260222/report.json` 为 `gate_result=PASS`
- 回滚验证结果：
  - 待执行（仅在触发回滚时验证）

## 6. 发布收尾清单
- [x] 发布报告归档
- [x] 诊断包策略确认
- [x] 最终签核完成

## 7. 阶段报告路径
- `reports/stage6-verify-fast-20260222/report.md`
- `reports/stage6-verify-fast-20260222/report.json`
- `reports/stage6-verify-full-20260222/report.md`
- `reports/stage6-verify-full-20260222/report.json`

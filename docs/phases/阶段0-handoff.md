# 阶段0 Handoff

## 1. 阶段信息
- 阶段：阶段0-契约冻结与工程基线
- run_id：`stage0-final-fast4-20260221`（fast），`stage0-final-full6-20260221`（full）
- commit：`f31c406`（基线起点，当前为未提交工作区）
- 日期：`2026-02-21`

## 2. 已完成项
- [x] 核心契约冻结
- [x] 错误模型冻结
- [x] 基线报告输出

## 3. 接口变更记录
- 本阶段是否有接口变更：`Yes`
- 变更清单：
  - 新增 `src/app/contract.rs`，冻结 `AppCommand/AppEvent/AppState/AppError`（`contract_v1`）。
  - 新增 `src/platform/windows/interfaces.rs`，冻结平台最小接口面（`CaptureBackend/HotkeyBackend/FileFinalizer/WindowsPlatform`）。
  - 新增 `src/infra/config_ini.rs` 与 `src/infra/logging.rs`，固化配置与日志字段约定。
  - 新增 `scripts/test/*`，支持 `run_fast/run_full` 报告生成与 schema 校验。
- 兼容性说明：
  - 阶段0仅定义契约与基线，不包含破坏性运行时行为变更。
  - 与阶段1保持映射一致：`L1-PF-000` 在阶段0，`L2-PF-001` 在阶段1。

## 4. 风险与未决项
- 风险：
  - 当前无阶段0门禁阻断风险。
- 未决：
  - 无。
- 影响范围：
  - 无。

## 5. 回滚信息
- 回滚点：`f31c406`
- 回滚命令/步骤：
  1. `git reset --hard f31c406`（仅在明确需要放弃阶段0实现时使用）
  2. 重新执行 `pwsh scripts/test/run_fast.ps1` 验证基线状态
- 回滚验证结果：
  - 待执行（仅在触发回滚时验证）

## 6. 下一阶段接入清单
- [x] 已同步 `阶段1-task-units`
- [x] 已同步门禁要求
- [x] 已附测试报告路径
  - `reports/stage0-final-fast4-20260221/report.md`
  - `reports/stage0-final-fast4-20260221/report.json`
  - `reports/stage0-final-full6-20260221/report.md`
  - `reports/stage0-final-full6-20260221/report.json`

# 阶段1 Handoff

## 1. 阶段信息
- 阶段：阶段1-基础骨架与测试框架
- run_id：`stage1-final-fast-20260221`（fast），`stage1-final-full-20260221`（full）
- commit：`30895e9`（阶段1执行基线，当前为未提交工作区）
- 日期：`2026-02-21`

## 2. 已完成项
- [x] 分层骨架建立
- [x] fast/full 脚本可运行
- [x] L1 基础测试通过

## 3. 接口变更记录
- 本阶段是否有接口变更：`Yes`
- 变更清单：
  - 新增 `src/app/runtime.rs`，提供 `AppRuntime::dispatch` 统一命令调度入口。
  - 新增 `src/ui/input_map.rs`，提供 UI 输入到 `AppCommand` 的映射与派发。
  - 新增 `src/platform/windows/fake.rs`，提供平台 fake 适配实现与热键冲突诊断能力。
  - 新增 `tests/stage1.rs` 与 `tests/integration/*` 阶段1基线测试。
  - 更新 `scripts/test/run_fast.ps1`，切换到阶段1 Gate case 集合。
- 兼容性说明：
  - 保持 `contract_v1` 与阶段0接口冻结不变。
  - 本阶段新增能力为骨架扩展，不影响阶段2功能闭环接口预期。

## 4. 风险与未决项
- 风险：
  - `run_full.ps1` 当前为阶段1基线复用 `run_fast.ps1`（`Mode=full`），后续阶段需补充 full 差异化用例集。
- 未决：
  - 无阻断未决项。
- 影响范围：
  - 影响阶段2接入测试编排策略与 full 用例扩展计划。

## 5. 回滚信息
- 回滚点：`30895e9`（阶段1执行前基线）
- 回滚命令/步骤：
  1. `git reset --hard 30895e9`（仅在明确放弃阶段1实现时使用）
  2. `pwsh scripts/test/run_fast.ps1 -RunId stage1-rollback-fast-20260221`
- 回滚验证结果：
  - 待执行（仅在触发回滚时验证）

## 6. 下一阶段接入清单
- [x] 已同步 `阶段2-task-units`
- [x] 已同步门禁要求
- [x] 已附测试报告路径
  - `reports/stage1-final-fast-20260221/report.md`
  - `reports/stage1-final-fast-20260221/report.json`
  - `reports/stage1-final-full-20260221/report.md`
  - `reports/stage1-final-full-20260221/report.json`

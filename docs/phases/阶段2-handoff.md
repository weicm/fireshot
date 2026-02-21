# 阶段2 Handoff

## 1. 阶段信息
- 阶段：阶段2-截图与标注闭环
- run_id：`stage2-verify-fast-20260221-r2`（fast），`stage2-verify-full-20260221-r2`（full）
- commit：`6ed004d`（阶段2门禁补证后基线，当前为未提交工作区）
- 日期：`2026-02-21`

## 2. 已完成项
- [x] Selection 流程打通
- [x] Annotation + Undo/Redo 可用
- [x] PNG 输出可验收

## 3. 接口变更记录
- 本阶段是否有接口变更：`Yes`
- 变更清单：
  - 扩展 `src/domain/annotation.rs`：新增标注合法性校验与 `AnnotationDocument`（Undo/Redo 栈）。
  - 扩展 `src/app/runtime.rs`：新增截图保存端口 `ScreenshotSaver`，`SaveTo` 命令可触发 PNG 保存并回到 `Idle`。
  - 扩展 `src/platform/windows/interfaces.rs` 与 `src/platform/windows/fake.rs`：新增 `WicBackend` 与可注入失败路径。
  - 新增 `src/infra/image_encoder_wic.rs`：PNG 编码器（WIC 初始化抽象 + PNG 输出）。
  - 新增 `src/infra/capture_pipeline.rs`：Selection 到 PNG 的基础保存管线。
  - 扩展 `src/ui/input_map.rs`：Selection 拖拽事件序列、DPI 命中测试辅助、v1 UI 基线常量。
  - 新增 `tests/stage2.rs`：阶段2 Gate 用例集合（L1/L2/L3）。
  - 更新 `scripts/test/run_fast.ps1`：切换为阶段2 Gate case 集合。
- 兼容性说明：
  - 保持 `contract_v1` 常量与阶段1公共命令面不变。
  - 阶段1测试 (`tests/stage1.rs`) 与既有 unit 测试保持可通过。

## 4. 风险与未决项
- 风险：
  - `run_full.ps1` 目前仍复用 `run_fast.ps1 -Mode full`，full 场景尚未差异化扩展。
- 未决：
  - 阶段2 UI 交互为测试基线实现，真实窗口/绘制层将在后续阶段逐步接入。
- 影响范围：
  - 影响阶段3接入时的 full 回归覆盖深度，需要在阶段3补齐差异化 full 用例集。

## 5. 回滚信息
- 回滚点：`84067a3`（阶段2执行前基线）
- 回滚命令/步骤：
  1. `git reset --hard 84067a3`（仅在明确放弃阶段2实现时使用）
  2. `pwsh scripts/test/run_fast.ps1 -RunId stage2-rollback-fast-20260221`
- 回滚验证结果：
  - 待执行（仅在触发回滚时验证）

## 6. 下一阶段接入清单
- [x] 已同步 `阶段3-task-units`
- [x] 已同步门禁要求
- [x] 已附测试报告路径
  - `reports/stage2-verify-fast-20260221-r2/report.md`
  - `reports/stage2-verify-fast-20260221-r2/report.json`
  - `reports/stage2-verify-full-20260221-r2/report.md`
  - `reports/stage2-verify-full-20260221-r2/report.json`

# Fireshot 阶段实施总览（单 Agent 串行 + 多 Agent 协作）

## 1. 目标
- 将复杂实现拆解为可独立失败、可独立验收、可独立回滚的阶段任务。
- 同一套阶段文档同时支持：`Serial Mode`（单 agent）与 `Collaborative Mode`（多 agent）。
- 每个阶段必须产出统一测试报告：`report.md` + `report.json`。

## 2. 目录约定
- `阶段X-*.md`：阶段主文档（目标、门禁、回滚、执行模式）
- `阶段X-task-units.md`：阶段内可分配任务单元（Task Unit）
- `阶段X-handoff.md`：阶段交接记录
- `测试覆盖矩阵.md`：测试条目到阶段任务与门禁的映射表

## 3. 全局执行规则
1. 先过阶段门禁，再进入下一阶段。
2. 每阶段必须有 `Midpoint Check`（中期集成检查）和 `Stage Gate`（阶段门禁）。
3. 接口变更仅允许在阶段开始或接口同步点进行。
4. 所有变更都要回填交接文档，禁止口头同步。

## 4. 两种执行模式
### Serial Mode（单 Agent）
1. 按 `Task Unit` 的 `depends_on` 顺序串行执行。
2. 每完成一个 Unit 立即跑最小测试。
3. 阶段末执行 `run_fast.ps1` 并生成报告。

### Collaborative Mode（多 Agent）
1. 按 `owner_scope` 并行分配 Unit，禁止跨 owner 修改。
2. 每日一次接口同步点，仅在同步点调整公共契约。
3. 合并顺序固定：`Core -> Adapter -> Integration`。
4. 阶段末由集成 Agent 汇总报告并执行门禁。

## 5. 全局门禁（发布级）
- 阻断条件：
- 任一 L1 单测失败
- 任一关键 E2E 失败
- 报告缺失或字段不完整
- `report.json` schema 校验失败

- 建议阈值：
- 每阶段关键流程通过率 100%
- 阶段报告必须包含产物路径与失败明细

## 6. 覆盖矩阵规则
1. 阶段签核前必须检查 `docs/phases/测试覆盖矩阵.md`。
2. 矩阵中的关键条目必须为 `covered=yes`。
3. 每个 Task Unit 必须绑定至少一个 `test_case_id`。
4. 单 agent 与多 agent 模式都执行同一套 `test_case_id`。

## 7. 阶段索引
1. `阶段0-契约冻结与工程基线.md`
2. `阶段1-基础骨架与测试框架.md`
3. `阶段2-截图与标注闭环.md`
4. `阶段3-录屏MP4闭环.md`
5. `阶段4-GIF录制闭环.md`
6. `阶段5-稳定性与门禁强化.md`
7. `阶段6-发布准备与回滚演练.md`

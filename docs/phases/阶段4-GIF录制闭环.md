# 阶段4：GIF 录制闭环

## 1. Stage Goal
打通 `Record GIF -> Stop -> GIF`，保证输出结构合法与可播放。

## 2. Inputs
- 阶段3门禁通过
- 采集与编码线程稳定运行

## 3. Task Units
- 参见：`docs/phases/阶段4-task-units.md`

## 4. Deliverables
- GIF 最小编码器（量化 + LZW）
- 固定 FPS 采样与拥塞降采样
- GIF 结构校验工具

## 5. Verification
- 3 秒 GIF E2E 通过
- 帧数与延迟字段正确
- 文件可由系统查看器打开

## 6. Midpoint Check
- 最小 GIF 正确性先通过
- 再做采样策略优化

## 7. Stage Gate
1. GIF 关键 E2E 通过
2. 编码异常路径测试通过
3. 报告包含 GIF 元数据
4. `report.json` schema 校验通过
5. `report.md` 与 `report.json` run_id 一致
6. `fast` 执行记录存在
7. ull 执行记录建议提供
8. 扩展入口隔离测试通过（L2-UI-008）

## 8. Rollback
- 回退到 MP4 功能稳定版本
- 暂时关闭 GIF 入口开关

## 9. Handoff Notes
- 参见：`docs/phases/阶段4-handoff.md`

## 10. Execution Mode
### Serial Mode
- 执行顺序：`U4-01 -> U4-02 -> U4-03 -> U4-04 -> U4-05`

### Collaborative Mode
- 并行：`U4-02`（量化/LZW）、`U4-03`（采样背压）、`U4-04`（UI）
- 汇总：`U4-05`

## 11. Verification Evidence
- `reports/<run_id>/report.json`
- `reports/<run_id>/report.md`
- `reports/<run_id>/logs/*`
- `reports/<run_id>/artifacts/gif/*`


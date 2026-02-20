# 阶段4 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U4-01 | `src/app` | U3-05 | `L1-AP-003` | 阶段4 Gate | GIF 会话状态与命令完成 | app 单测 | 状态报告 |
| U4-02 | `src/infra/gif_encoder.rs` | U4-01 | `L2-IF-003` | 阶段4 Gate | 最小 GIF 编码（量化+LZW）完成 | GIF 结构测试 | GIF 样例产物 |
| U4-03 | `src/infra/capture_pipeline.rs` | U4-01 | `L2-IF-004` | 阶段4 Gate | FPS 采样与拥塞降采样完成 | 性能冒烟测试 | 采样日志 |
| U4-04 | `src/ui` | U4-01 | `L2-UI-004`,`L2-UI-008` | 阶段4 Gate | GIF 录制 UI 控制打通，并验证扩展入口不影响 v1 主界面 | UI 流程测试 | UI 控制日志 |
| U4-05 | `tests/e2e`,`scripts/test` | U4-02,U4-03,U4-04 | `L3-E2E-003` | 阶段4 Gate | GIF E2E 通过 | E2E-GIF | 阶段报告 |

## Serial 顺序
`U4-01 -> U4-02 -> U4-03 -> U4-04 -> U4-05`

## Collaborative 并行建议
- 并行：`U4-02`,`U4-03`,`U4-04`
- 收敛：`U4-05`


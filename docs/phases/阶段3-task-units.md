# 阶段3 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U3-01 | `src/app` | U2-05 | `L1-AP-002` | 阶段3 Gate | 录屏会话状态与控制命令完成 | app 单测 | 状态报告 |
| U3-02 | `src/platform/windows/gdi*` | U3-01 | `L2-PF-002` | 阶段3 Gate | GDI 采集链路可稳定出帧 | 平台冒烟测试 | GDI 帧样本 |
| U3-03 | `src/platform/windows/dxgi*` | U3-01 | `L2-PF-003` | 阶段3 Gate | DXGI 采集链路与失败回退触发 | fallback 测试 | DXGI/fallback 日志 |
| U3-04 | `src/infra/video_encoder_mf.rs` | U3-02 | `L2-IF-002`,`L2-PF-006` | 阶段3 Gate | MP4 编码可播放 | MP4 编码测试 | MP4 样例产物 |
| U3-05 | `tests/e2e`,`scripts/test` | U3-03,U3-04 | `L3-E2E-002`,`L3-E2E-004`,`L2-UI-008` | 阶段3 Gate | 录屏 E2E 与元数据校验通过，并验证扩展入口不影响 v1 主界面 | E2E-Record | 阶段报告 |

## Serial 顺序
`U3-01 -> U3-02 -> U3-03 -> U3-04 -> U3-05`

## Collaborative 并行建议
- 并行：`U3-02`,`U3-03`,`U3-04`
- 收敛：`U3-05`


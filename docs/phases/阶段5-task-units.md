# 阶段5 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U5-01 | `tests/stability` | U4-05 | `L4-ST-001`,`L4-ST-002` | 阶段5 Gate | 长时测试脚本与基线阈值完成 | 稳定性冒烟 | 稳定性日志 |
| U5-02 | `src/platform/windows`,`src/infra` | U5-01 | `L4-ST-003` | 阶段5 Gate | 句柄/内存监测埋点接入 | 资源监测测试 | 监测报表 |
| U5-03 | `src/app`,`src/infra` | U5-01 | `L4-ST-004` | 阶段5 Gate | 崩溃恢复与临时文件清理完成 | 恢复流程测试 | 恢复日志 |
| U5-04 | `scripts/test` | U5-02,U5-03 | `L4-ST-005` | 阶段5 Gate | 门禁脚本强化（阻断规则） | 门禁自测 | 门禁执行记录 |
| U5-05 | `tests/e2e`,`docs/phases` | U5-04 | `L4-ST-001`,`L4-ST-002`,`L4-ST-005` | 阶段5 Gate | full 流程验证与阶段签核 | full 回归 | 阶段报告 |

## Serial 顺序
`U5-01 -> U5-02 -> U5-03 -> U5-04 -> U5-05`

## Collaborative 并行建议
- 并行：`U5-02`,`U5-03`,`U5-04`
- 收敛：`U5-05`

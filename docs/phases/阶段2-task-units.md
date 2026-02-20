# 阶段2 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U2-01 | `src/domain` | U1-05 | `L1-DM-001` | 阶段2 Gate | 标注模型与 Undo/Redo 完成 | domain 单测 | 逻辑测试报告 |
| U2-02 | `src/ui` | U2-01 | `L2-UI-002`,`L2-UI-003`,`L2-UI-005`,`L2-UI-006`,`L2-UI-007` | 阶段2 Gate | 选区层与工具栏事件打通，且与截图基线一致 | UI 交互测试 | 交互日志 |
| U2-03 | `src/app` | U2-01,U2-02 | `L1-AP-001` | 阶段2 Gate | Selection 到 Annotating 状态流转稳定 | app 状态机测试 | 状态迁移报告 |
| U2-04 | `src/infra` | U2-03 | `L2-IF-001`,`L2-PF-005` | 阶段2 Gate | PNG 保存链路可用 | PNG 编码测试 | PNG 样例产物 |
| U2-05 | `tests/e2e`,`scripts/test` | U2-04 | `L3-E2E-001` | 阶段2 Gate | 截图主流程 E2E 通过 | E2E-Selection | 阶段报告 |

## Serial 顺序
`U2-01 -> U2-02 -> U2-03 -> U2-04 -> U2-05`

## Collaborative 并行建议
- 并行：`U2-02`,`U2-03`
- 收敛：`U2-05`


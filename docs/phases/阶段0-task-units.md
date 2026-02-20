# 阶段0 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U0-01 | `src/app`,`src/domain` | - | `L1-CT-001`,`L1-CT-002` | 阶段0 Gate | 完成命令、事件、状态、错误模型清单 | 契约单测 | `report.md/json` |
| U0-02 | `src/platform/windows` | U0-01 | `L2-PF-001` | 阶段0 Gate | 平台接口最小面定义完成 | 编译检查 | 接口评审记录 |
| U0-03 | `scripts/test` | U0-01 | `L1-TS-001` | 阶段0 Gate | 报告脚本输出空跑结果 | 报告结构测试 | `reports/<run_id>/*` |
| U0-04 | `src/infra` | U0-01,U0-02 | `L1-CF-001` | 阶段0 Gate | 配置/日志字段约定固化 | 配置解析基础测试 | 字段约定文档 |
| U0-05 | `docs/phases` | U0-01,U0-02,U0-03,U0-04 | `L3-RP-001` | 阶段0 Gate | 完成阶段评审与冻结签核 | 阶段门禁检查 | 交接文档 |

## Serial 顺序
`U0-01 -> U0-02 -> U0-03 -> U0-04 -> U0-05`

## Collaborative 并行建议
- 并行：`U0-02`,`U0-03`
- 收敛：`U0-05`

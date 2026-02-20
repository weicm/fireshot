# 阶段1 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U1-01 | `src/bin`,`src/app` | U0-05 | `L1-BS-001` | 阶段1 Gate | 装配入口与模块引用骨架建立 | 编译检查 | 构建日志 |
| U1-02 | `src/ui` | U1-01 | `L2-UI-001` | 阶段1 Gate | UI 输入事件骨架可发出命令 | UI 输入映射测试 | UI 事件日志 |
| U1-03 | `src/infra`,`src/platform/windows` | U1-01 | `L2-PF-001`,`L2-PF-004` | 阶段1 Gate | 平台适配占位与 fake 实现完成 | 集成冒烟测试 | 适配测试报告 |
| U1-04 | `tests/*` | U1-02,U1-03 | `L1-TS-002` | 阶段1 Gate | L1/L2 基础测试框架完成 | 测试框架自检 | `report.md/json` |
| U1-05 | `scripts/test`,`docs/phases` | U1-04 | `L3-RP-001` | 阶段1 Gate | fast/full 脚本首版可运行 | `run_fast` | 阶段交接记录 |

## Serial 顺序
`U1-01 -> U1-02 -> U1-03 -> U1-04 -> U1-05`

## Collaborative 并行建议
- 并行：`U1-02`,`U1-03`
- 收敛：`U1-05`

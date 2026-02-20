# 阶段6 Task Units

| Unit | owner_scope | depends_on | test_case_id | gate_binding | definition_of_done | tests_required | artifacts_required |
|---|---|---|---|---|---|---|---|
| U6-01 | `build/release` | U5-05 | `L4-RL-001` | 阶段6 Gate | Release 参数与打包流程固定 | 构建验证 | 发布候选包 |
| U6-02 | `tests/e2e`,`tests/stability` | U6-01 | `L4-RL-002` | 阶段6 Gate | 兼容矩阵验证完成 | 兼容回归 | 兼容性报告 |
| U6-03 | `ops/release`,`docs` | U6-01 | `L4-RL-003` | 阶段6 Gate | 回滚预案与演练脚本完成 | 回滚演练测试 | 演练记录 |
| U6-04 | `scripts/test` | U6-02,U6-03 | `L4-RL-004` | 阶段6 Gate | 连续 3 天 full 结果汇总 | 门禁复核 | 汇总报告 |
| U6-05 | `docs/phases` | U6-04 | `L4-RL-005` | 阶段6 Gate | 发布签核与归档完成 | 发布检查清单核验 | 最终签核文档 |

## Serial 顺序
`U6-01 -> U6-02 -> U6-03 -> U6-04 -> U6-05`

## Collaborative 并行建议
- 并行：`U6-02`,`U6-03`
- 收敛：`U6-05`

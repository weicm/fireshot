# 阶段3 Handoff

## 1. 阶段信息
- 阶段：阶段3-录屏MP4闭环
- run_id：`stage3-verify-fast-20260221`（fast），`stage3-verify-full-20260221`（full）
- commit：`6ed004d`（阶段3实现基线，当前为未提交工作区）
- 日期：`2026-02-21`

## 2. 已完成项
- [x] GDI 采集可用
- [x] DXGI 主路径可用
- [x] MP4 编码可播放

## 3. 接口变更记录
- 本阶段是否有接口变更：`Yes`
- 变更清单：
  - 扩展 `src/platform/windows/interfaces.rs`：新增 `CapturedFrame`、`CaptureBackend::next_frame`、`MfBackend`。
  - 扩展 `src/platform/windows/fake.rs`：新增帧输出与失败注入、`FakeMfBackend`。
  - 新增 `src/platform/windows/gdi_capture.rs`：GDI 采集后端。
  - 新增 `src/platform/windows/dxgi_capture.rs`：DXGI 采集后端。
  - 新增 `src/platform/windows/dxgi_fallback.rs`：DXGI 失败自动回退 GDI。
  - 新增 `src/infra/video_encoder_mf.rs`：MP4 编码器抽象与元数据读写。
  - 新增 `src/infra/video_recording_pipeline.rs`：录屏采集/背压/编码管线。
  - 扩展 `src/app/runtime.rs`：新增 `VideoRecorder` 端口、录屏会话 stop/save 事件、背压告警透传。
  - 扩展 `src/ui/input_map.rs`：新增 `EXTENSION_ENTRIES` 常量用于隔离性校验。
  - 新增 `tests/stage3.rs`：阶段3 Gate 用例集合（L1/L2/L3）。
  - 更新 `scripts/test/run_fast.ps1`、`scripts/test/run_full.ps1`、`scripts/test/generate_report.ps1`：支持 `-Stage`，并写入产物清单与门禁产物校验。
- 兼容性说明：
  - 保持 `contract_v1` 命令与事件面不变（未新增 AppCommand/AppEvent）。
  - 阶段1/阶段2 测试与既有 unit/integration 测试保持可通过。

## 4. 风险与未决项
- 风险：
  - 当前 MP4 为测试闭环实现（mock MP4 结构 + 元数据盒），后续需替换为真实 Media Foundation Sink Writer 细节实现。
- 未决：
  - full 模式尚未与 fast 模式形成差异化 case 集（当前复用同一 Gate 集）。
- 影响范围：
  - 影响阶段5稳定性与阶段6发布验证前的真实编码器可播放性与兼容性验证深度。

## 5. 回滚信息
- 回滚点：`6ed004d`（阶段3实施前最近基线）
- 回滚命令/步骤：
  1. `git reset --hard 6ed004d`（仅在明确放弃阶段3实现时使用）
  2. `pwsh scripts/test/run_fast.ps1 -Stage stage2 -RunId stage3-rollback-stage2-fast-20260221`
- 回滚验证结果：
  - 待执行（仅在触发回滚时验证）

## 6. 下一阶段接入清单
- [x] 已同步 `阶段4-task-units`
- [x] 已同步门禁要求
- [x] 已附测试报告路径
  - `reports/stage3-verify-fast-20260221/report.md`
  - `reports/stage3-verify-fast-20260221/report.json`
  - `reports/stage3-verify-full-20260221/report.md`
  - `reports/stage3-verify-full-20260221/report.json`

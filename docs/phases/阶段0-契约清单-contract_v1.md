# 阶段0 契约清单（contract_v1）

## 1. 契约版本
- contract_version: `contract_v1`
- 代码位置：`src/app/contract.rs`

## 2. AppState
- `Idle`
- `Selecting`
- `Annotating`
- `RecordingVideo`
- `RecordingGif`
- `Saving`
- `Error`

## 3. AppCommand
- `StartSelection`
- `StartRecord`
- `StartGif`
- `ApplyAnnotation(AnnotationOp)`
- `Undo`
- `Redo`
- `Cancel`
- `Done`
- `SaveTo(PathBuf)`
- `StopSession`

## 4. AppEvent
- `StateChanged(AppState)`
- `PreviewReady(PreviewFrameMeta)`
- `Saved(PathBuf)`
- `Warning(AppWarning)`
- `Error(AppError)`

## 5. AppWarning
- `InvalidState { from, command }`
- `ConfigFallback { key, raw_value, fallback }`
- `QueueBackpressure { dropped }`

## 6. AppError
- `Platform { api, code }`
- `Io { kind }`
- `InvalidState { from, command }`
- `Encode { message }`
- `Config { key, message }`

## 7. 冻结说明
- 本阶段只允许定义契约，不引入跨层行为实现。
- 后续阶段若需新增字段或变更语义，必须先更新本清单并经阶段门禁评审。

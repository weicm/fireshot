# Repository Guidelines

## Project Structure & Module Organization
- `docs/` is the source of truth for product, architecture, and testing plans.
- `docs/phases/` contains stage-by-stage execution docs, task units, handoff templates, and `测试覆盖矩阵.md`.
- `pics/` contains UI reference screenshots (`主界面.png`, `工具栏.png`).
- Planned implementation layout (follow when scaffolding code): `src/ui`, `src/app`, `src/domain`, `src/infra`, `src/platform/windows`, plus `tests/unit`, `tests/integration`, `tests/e2e`, `tests/stability`.

## Build, Test, and Development Commands
- Current repository is documentation-first; use:
- `rg --files docs` to list documentation assets quickly.
- `rg "test_case_id|Stage Gate|schema 校验" docs/phases` to validate process coverage.
- When Rust code is scaffolded, standard commands are:
- `cargo check` for compile validation.
- `cargo test` for unit/integration suites.
- `pwsh scripts/test/run_fast.ps1` for stage-level validation.
- `pwsh scripts/test/run_full.ps1` for release-level gates.

## Coding Style & Naming Conventions
- Rust style: 4-space indentation, `snake_case` for functions/files, `PascalCase` for types, `UPPER_SNAKE_CASE` for constants.
- Keep `unsafe` code isolated to `src/platform/windows`.
- Maintain strict layer boundaries: `ui -> app -> domain`, and platform details behind infra/platform abstractions.
- Test IDs must follow `L{level}-{domain}-{number}` (example: `L3-E2E-002`).

## Testing Guidelines
- Follow L1-L4 model defined in `docs/测试设计方案.md`.
- Every task unit must include `test_case_id` and `gate_binding`.
- Every gate requires `report.md` and `report.json` with matching `run_id`.
- Stage 5 and Stage 6 must include `run_full` evidence before sign-off.

## Commit & Pull Request Guidelines
- No usable Git history is available in this workspace; use Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`) until history forms.
- Keep commits scoped to one phase or one module boundary.
- PRs must include:
- changed paths
- linked phase/unit IDs (for example `U3-04`, `阶段3`)
- test report paths (for example `reports/<run_id>/report.json`)
- risk/rollback notes when gate-related docs change

## Security & Configuration Tips
- Do not introduce third-party crates unless explicitly approved.
- Do not commit generated reports/artifacts from `reports/`.
- Keep local machine-specific paths and credentials out of docs and configs.

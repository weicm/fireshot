$ErrorActionPreference = "Stop"

. (Join-Path $PSScriptRoot "..\common\load_windows_build_env.ps1")
Initialize-WindowsBuildEnv

cargo check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --test unit
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --test stage1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

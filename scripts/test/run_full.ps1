param(
    [ValidateSet("stage2", "stage3", "stage4", "stage5", "stage6")]
    [string]$Stage = "stage3",
    [string]$RunId = ""
)

$ErrorActionPreference = "Stop"

& (Join-Path $PSScriptRoot "run_fast.ps1") -Mode "full" -Stage $Stage -RunId $RunId
exit $LASTEXITCODE

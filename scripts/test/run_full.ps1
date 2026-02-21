param(
    [string]$RunId = ""
)

$ErrorActionPreference = "Stop"

& (Join-Path $PSScriptRoot "run_fast.ps1") -Mode "full" -RunId $RunId
exit $LASTEXITCODE

param(
    [ValidateSet("fast", "full")]
    [string]$Mode = "fast",
    [string]$RunId = "",
    [string]$Case = ""
)

$ErrorActionPreference = "Stop"

. (Join-Path $PSScriptRoot "..\common\load_windows_build_env.ps1")
Initialize-WindowsBuildEnv

function Invoke-Case {
    param(
        [string]$CaseId,
        [string]$Name,
        [scriptblock]$Command
    )

    $started = Get-Date
    $status = "passed"
    $message = "ok"

    try {
        $outputLines = @(& $Command 2>&1)
        if ($outputLines.Count -gt 0) {
            $outputLines | Out-Host
        }
        if ($LASTEXITCODE -ne 0) {
            $status = "failed"
            $tail = @($outputLines | Select-Object -Last 3)
            if ($tail.Count -gt 0) {
                $message = "exit_code=$LASTEXITCODE; $($tail -join ' | ')"
            } else {
                $message = "exit_code=$LASTEXITCODE"
            }
        }
    } catch {
        $status = "failed"
        $message = $_.Exception.Message
    }

    $duration = [int](((Get-Date) - $started).TotalMilliseconds)

    return [ordered]@{
        id = $CaseId
        name = $Name
        status = $status
        duration_ms = $duration
        message = $message
    }
}

function New-Result {
    param(
        [System.Collections.IEnumerable]$Cases,
        [datetime]$StartedAt,
        [datetime]$EndedAt
    )

    $caseArray = @($Cases)
    $passed = (@($caseArray | Where-Object { $_.status -eq "passed" })).Count
    $failed = (@($caseArray | Where-Object { $_.status -eq "failed" })).Count
    $skipped = (@($caseArray | Where-Object { $_.status -eq "skipped" })).Count
    $total = $caseArray.Count
    $gateResult = if ($failed -eq 0) { "PASS" } else { "FAIL" }

    return [ordered]@{
        summary = [ordered]@{
            total = $total
            passed = $passed
            failed = $failed
            skipped = $skipped
            duration_seconds = [int](($EndedAt - $StartedAt).TotalSeconds)
        }
        suites = @(
            [ordered]@{
                id = "L1"
                name = "Stage0 baseline"
                total = $total
                passed = $passed
                failed = $failed
                skipped = $skipped
            }
        )
        cases = $caseArray
        artifacts = @()
        gate_result = $gateResult
    }
}

$suiteStarted = Get-Date
$cases = @()

$caseDefinitions = @(
    @{
        id = "L1-PF-000"
        name = "Platform interface compile check (cargo check)"
        command = { cargo check }
    },
    @{
        id = "L1-CT-001"
        name = "Contract surface freeze test"
        command = { cargo test --test unit contract_tests::l1_ct_001_contract_surface_is_frozen -- --exact }
    },
    @{
        id = "L1-CT-002"
        name = "Error model consistency test"
        command = { cargo test --test unit contract_tests::l1_ct_002_error_model_consistency -- --exact }
    },
    @{
        id = "L1-CF-001"
        name = "Config INI parse baseline test"
        command = { cargo test --test unit config_ini_tests::l1_cf_001_config_ini_parses_and_falls_back -- --exact }
    }
)

if ($Case) {
    $caseDefinitions = @($caseDefinitions | Where-Object { $_.id -eq $Case -or $_.name -eq $Case })
    if ($caseDefinitions.Count -eq 0) {
        throw "Unknown case selector '$Case'. Supported ids: L1-PF-000, L1-CT-001, L1-CT-002, L1-CF-001."
    }
}

foreach ($definition in $caseDefinitions) {
    $cases += Invoke-Case -CaseId $definition.id -Name $definition.name -Command $definition.command
}

$suiteEnded = Get-Date
$intermediateResult = New-Result -Cases $cases -StartedAt $suiteStarted -EndedAt $suiteEnded
$resultFile = New-TemporaryFile
$intermediateResult | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath $resultFile -Encoding UTF8

$generatedRunDir = & (Join-Path $PSScriptRoot "generate_report.ps1") `
    -Mode $Mode `
    -RunId $RunId `
    -StartedAt $suiteStarted.ToUniversalTime().ToString("o") `
    -EndedAt $suiteEnded.ToUniversalTime().ToString("o") `
    -ResultJsonPath $resultFile

$schemaCase = Invoke-Case -CaseId "L1-TS-001" -Name "Report schema + run_id consistency validation" -Command {
    & (Join-Path $PSScriptRoot "validate_report_schema.ps1") -RunDir $generatedRunDir | Out-Host
}
$cases += $schemaCase

$finalEnded = Get-Date
$finalResult = New-Result -Cases $cases -StartedAt $suiteStarted -EndedAt $finalEnded
$finalResult | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath $resultFile -Encoding UTF8

$generatedRunDir = & (Join-Path $PSScriptRoot "generate_report.ps1") `
    -Mode $Mode `
    -RunId $RunId `
    -StartedAt $suiteStarted.ToUniversalTime().ToString("o") `
    -EndedAt $finalEnded.ToUniversalTime().ToString("o") `
    -ResultJsonPath $resultFile

& (Join-Path $PSScriptRoot "validate_report_schema.ps1") -RunDir $generatedRunDir | Out-Host
Remove-Item -LiteralPath $resultFile -Force

$failedCount = (@($cases | Where-Object { $_.status -eq "failed" })).Count
Write-Output "run_dir=$generatedRunDir"

if ($failedCount -gt 0) {
    exit 1
}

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
                id = "STAGE1"
                name = "Stage1 foundation"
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
        id = "L1-BS-001"
        name = "Layered skeleton compile check (cargo check)"
        command = { cargo check }
    },
    @{
        id = "L2-UI-001"
        name = "UI input mapping baseline"
        command = { cargo test --test stage1 ui_input_tests::l2_ui_001_ui_input_mapping_covers_main_entries_and_invalid_hotkey -- --exact }
    },
    @{
        id = "L2-PF-001"
        name = "Platform adapter smoke test"
        command = { cargo test --test stage1 platform_windows_tests::l2_pf_001_platform_adapter_smoke_with_fake_backends -- --exact }
    },
    @{
        id = "L2-PF-004"
        name = "Hotkey conflict diagnostics test"
        command = { cargo test --test stage1 platform_windows_tests::l2_pf_004_hotkey_conflict_returns_diagnostic_error -- --exact }
    },
    @{
        id = "L1-TS-002"
        name = "Stage1 test harness self-check"
        command = { cargo test --test stage1 l1_ts_002_stage1_test_harness_bootstraps_l1_l2_baseline -- --exact }
    }
)

if ($Case) {
    $caseDefinitions = @($caseDefinitions | Where-Object { $_.id -eq $Case -or $_.name -eq $Case })
    if ($caseDefinitions.Count -eq 0) {
        throw "Unknown case selector '$Case'. Supported ids: L1-BS-001, L2-UI-001, L2-PF-001, L2-PF-004, L1-TS-002."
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

$schemaCase = Invoke-Case -CaseId "L3-RP-001" -Name "Fast report generation + schema/run_id validation" -Command {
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

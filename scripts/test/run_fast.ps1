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
                id = "STAGE2"
                name = "Stage2 selection-annotation"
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
        id = "L1-DM-001"
        name = "Annotation model + undo/redo baseline"
        command = { cargo test --test stage2 l1_dm_001_annotation_model_and_undo_redo_baseline -- --exact }
    },
    @{
        id = "L2-UI-002"
        name = "Selection overlay and toolbar event flow"
        command = { cargo test --test stage2 l2_ui_002_selection_overlay_and_toolbar_event_flow -- --exact }
    },
    @{
        id = "L2-UI-003"
        name = "DPI hit test consistency (100/150)"
        command = { cargo test --test stage2 l2_ui_003_dpi_hit_test_consistent_between_100_and_150 -- --exact }
    },
    @{
        id = "L2-UI-005"
        name = "Main entry UI baseline consistency"
        command = { cargo test --test stage2 l2_ui_005_main_entries_match_v1_baseline -- --exact }
    },
    @{
        id = "L2-UI-006"
        name = "Toolbar control baseline consistency"
        command = { cargo test --test stage2 l2_ui_006_toolbar_controls_match_v1_baseline -- --exact }
    },
    @{
        id = "L2-UI-007"
        name = "UI label text consistency"
        command = { cargo test --test stage2 l2_ui_007_control_labels_match_baseline_text -- --exact }
    },
    @{
        id = "L1-AP-001"
        name = "Selection -> Annotating state transition"
        command = { cargo test --test stage2 l1_ap_001_selection_to_annotating_state_transition_stable -- --exact }
    },
    @{
        id = "L2-IF-001"
        name = "PNG encoding and dimension validation"
        command = { cargo test --test stage2 l2_if_001_png_encoding_writes_readable_png_with_expected_dimensions -- --exact }
    },
    @{
        id = "L2-PF-005"
        name = "WIC initialization failure path"
        command = { cargo test --test stage2 l2_pf_005_wic_initialize_failure_surfaces_platform_error -- --exact }
    },
    @{
        id = "L3-E2E-001"
        name = "Selection end-to-end (Selection -> Annotation -> PNG)"
        command = { cargo test --test stage2 l3_e2e_001_selection_annotation_png_end_to_end -- --exact }
    }
)

if ($Case) {
    $caseDefinitions = @($caseDefinitions | Where-Object { $_.id -eq $Case -or $_.name -eq $Case })
    if ($caseDefinitions.Count -eq 0) {
        throw "Unknown case selector '$Case'. Supported ids: L1-DM-001, L2-UI-002, L2-UI-003, L2-UI-005, L2-UI-006, L2-UI-007, L1-AP-001, L2-IF-001, L2-PF-005, L3-E2E-001."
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

param(
    [ValidateSet("fast", "full")]
    [string]$Mode = "fast",
    [ValidateSet("stage2", "stage3", "stage4", "stage5", "stage6")]
    [string]$Stage = "stage3",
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

function Get-CaseDefinitions {
    param(
        [ValidateSet("stage2", "stage3", "stage4", "stage5", "stage6")]
        [string]$StageName,
        [ValidateSet("fast", "full")]
        [string]$ExecutionMode
    )

    if ($StageName -eq "stage2") {
        return @(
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
    }

    if ($StageName -eq "stage3") {
        return @(
            @{
                id = "L1-AP-002"
                name = "Recording session state machine"
                command = { cargo test --test stage3 l1_ap_002_recording_session_state_machine -- --exact }
            },
            @{
                id = "L2-PF-002"
                name = "GDI capture stability"
                command = { cargo test --test stage3 l2_pf_002_gdi_capture_stable_frames -- --exact }
            },
            @{
                id = "L2-PF-003"
                name = "DXGI failure fallback to GDI"
                command = { cargo test --test stage3 l2_pf_003_dxgi_failure_fallback_to_gdi -- --exact }
            },
            @{
                id = "L2-IF-002"
                name = "MP4 encoding playable"
                command = { cargo test --test stage3 l2_if_002_mp4_encoding_playable -- --exact }
            },
            @{
                id = "L2-PF-006"
                name = "MF initialization failure path"
                command = { cargo test --test stage3 l2_pf_006_mf_initialize_failure_path -- --exact }
            },
            @{
                id = "L3-E2E-002"
                name = "Record end-to-end"
                command = { cargo test --test stage3 l3_e2e_002_record_end_to_end -- --exact }
            },
            @{
                id = "L3-E2E-004"
                name = "Multi-display recording validation"
                command = { cargo test --test stage3 l3_e2e_004_multi_display_recording_validation -- --exact }
            },
            @{
                id = "L2-UI-008"
                name = "Extension entry isolation"
                command = { cargo test --test stage3 l2_ui_008_extension_entry_isolation -- --exact }
            }
        )
    }

    if ($StageName -eq "stage4") {
        return @(
            @{
                id = "L1-AP-003"
                name = "GIF session state machine"
                command = { cargo test --test stage4 l1_ap_003_gif_session_state_machine -- --exact }
            },
            @{
                id = "L2-IF-003"
                name = "GIF structure and LZW validity"
                command = { cargo test --test stage4 l2_if_003_gif_structure_and_lzw_valid -- --exact }
            },
            @{
                id = "L2-IF-004"
                name = "GIF sampling and backpressure"
                command = { cargo test --test stage4 l2_if_004_gif_sampling_and_backpressure -- --exact }
            },
            @{
                id = "L2-UI-004"
                name = "GIF UI control flow"
                command = { cargo test --test stage4 l2_ui_004_gif_ui_control_flow -- --exact }
            },
            @{
                id = "L2-UI-008"
                name = "Extension entry isolation"
                command = { cargo test --test stage4 l2_ui_008_extension_entry_isolation -- --exact }
            },
            @{
                id = "L3-E2E-003"
                name = "GIF end-to-end"
                command = { cargo test --test stage4 l3_e2e_003_gif_end_to_end -- --exact }
            }
        )
    }

    if ($StageName -eq "stage5") {
        return @(
            @{
                id = "L4-ST-001"
                name = "MP4 30 min stability"
                command = { cargo test --test stage5 l4_st_001_mp4_30_min_stability -- --exact }
            },
            @{
                id = "L4-ST-002"
                name = "GIF 10 min stability"
                command = { cargo test --test stage5 l4_st_002_gif_10_min_stability -- --exact }
            },
            @{
                id = "L4-ST-003"
                name = "Resource monitor threshold validation"
                command = { cargo test --test stage5 l4_st_003_resource_monitor_thresholds -- --exact }
            },
            @{
                id = "L4-ST-004"
                name = "Crash recovery and temp cleanup"
                command = { cargo test --test stage5 l4_st_004_crash_recovery_flow -- --exact }
            }
        )
    }

    if ($StageName -eq "stage6") {
        return @(
            @{
                id = "L4-RL-001"
                name = "Release build validation"
                command = { cargo test --test stage6 l4_rl_001_release_build_validation -- --exact }
            },
            @{
                id = "L4-RL-002"
                name = "Compatibility matrix regression"
                command = { cargo test --test stage6 l4_rl_002_compatibility_matrix_regression -- --exact }
            },
            @{
                id = "L4-RL-003"
                name = "Rollback drill"
                command = { cargo test --test stage6 l4_rl_003_rollback_drill -- --exact }
            },
            @{
                id = "L4-RL-004"
                name = "Consecutive full summary"
                command = { cargo test --test stage6 l4_rl_004_consecutive_full_summary -- --exact }
            },
            @{
                id = "L4-RL-005"
                name = "Release signoff"
                command = { cargo test --test stage6 l4_rl_005_release_signoff -- --exact }
            }
        )
    }

    throw "Unsupported stage '$StageName'."
}

function Collect-Artifacts {
    param(
        [string]$ArtifactsDir
    )

    $artifacts = @()
    if (-not (Test-Path -LiteralPath $ArtifactsDir)) {
        return $artifacts
    }

    $files = @(Get-ChildItem -Path $ArtifactsDir -File -Recurse -ErrorAction SilentlyContinue)
    foreach ($file in $files) {
        $kind = switch ($file.Extension.ToLowerInvariant()) {
            ".png" { "png" }
            ".mp4" { "mp4" }
            ".gif" { "gif" }
            default { "file" }
        }
        $artifacts += [ordered]@{
            kind = $kind
            path = $file.FullName
            size_bytes = [int64]$file.Length
        }
    }

    return $artifacts
}

function New-ArtifactValidationCase {
    param(
        [ValidateSet("stage2", "stage3", "stage4", "stage5", "stage6")]
        [string]$StageName,
        [System.Collections.IEnumerable]$Artifacts
    )

    $started = Get-Date
    $artifactArray = @($Artifacts)
    $status = "passed"
    $message = "ok"

    if ($StageName -eq "stage2") {
        $pngCount = (@($artifactArray | Where-Object { $_.kind -eq "png" })).Count
        if ($pngCount -eq 0) {
            $status = "failed"
            $message = "missing png artifacts for stage2 gate"
        } else {
            $message = "png_artifacts=$pngCount"
        }
    } elseif ($StageName -eq "stage3") {
        $mp4Count = (@($artifactArray | Where-Object { $_.kind -eq "mp4" })).Count
        if ($mp4Count -eq 0) {
            $status = "failed"
            $message = "missing mp4 artifacts for stage3 gate"
        } else {
            $message = "mp4_artifacts=$mp4Count"
        }
    } elseif ($StageName -eq "stage4") {
        $gifCount = (@($artifactArray | Where-Object { $_.kind -eq "gif" })).Count
        if ($gifCount -eq 0) {
            $status = "failed"
            $message = "missing gif artifacts for stage4 gate"
        } else {
            $message = "gif_artifacts=$gifCount"
        }
    } elseif ($StageName -eq "stage5") {
        $stabilityCount = (@($artifactArray | Where-Object { $_.path -like "*\artifacts\stability\*" })).Count
        $gateCount = (@($artifactArray | Where-Object { $_.path -like "*\artifacts\gate\*" })).Count
        if ($stabilityCount -eq 0 -or $gateCount -eq 0) {
            $status = "failed"
            $message = "missing stage5 artifacts: stability=$stabilityCount; gate=$gateCount"
        } else {
            $message = "stability_artifacts=$stabilityCount; gate_artifacts=$gateCount"
        }
    } elseif ($StageName -eq "stage6") {
        $releaseCount = (@($artifactArray | Where-Object { $_.path -like "*\artifacts\release\*" })).Count
        $rollbackCount = (@($artifactArray | Where-Object { $_.path -like "*\artifacts\rollback\*" })).Count
        if ($releaseCount -eq 0 -or $rollbackCount -eq 0) {
            $status = "failed"
            $message = "missing stage6 artifacts: release=$releaseCount; rollback=$rollbackCount"
        } else {
            $message = "release_artifacts=$releaseCount; rollback_artifacts=$rollbackCount"
        }
    }

    $duration = [int](((Get-Date) - $started).TotalMilliseconds)
    return [ordered]@{
        id = "L3-RP-ART"
        name = "Stage artifact presence validation"
        status = $status
        duration_ms = $duration
        message = $message
    }
}

function New-Result {
    param(
        [ValidateSet("stage2", "stage3", "stage4", "stage5", "stage6")]
        [string]$StageName,
        [System.Collections.IEnumerable]$Cases,
        [System.Collections.IEnumerable]$Artifacts,
        [datetime]$StartedAt,
        [datetime]$EndedAt,
        $Stability = $null,
        [System.Collections.IEnumerable]$GateChecks = @()
    )

    $caseArray = @($Cases)
    $artifactArray = @($Artifacts)
    $passed = (@($caseArray | Where-Object { $_.status -eq "passed" })).Count
    $failed = (@($caseArray | Where-Object { $_.status -eq "failed" })).Count
    $skipped = (@($caseArray | Where-Object { $_.status -eq "skipped" })).Count
    $total = $caseArray.Count
    $gateResult = if ($failed -eq 0) { "PASS" } else { "FAIL" }

    $suiteName = switch ($StageName) {
        "stage2" { "Stage2 selection-annotation" }
        "stage3" { "Stage3 recording-mp4" }
        "stage4" { "Stage4 recording-gif" }
        "stage5" { "Stage5 stability-gate" }
        default { "Stage6 release-readiness" }
    }

    $result = [ordered]@{
        summary = [ordered]@{
            total = $total
            passed = $passed
            failed = $failed
            skipped = $skipped
            duration_seconds = [int](($EndedAt - $StartedAt).TotalSeconds)
        }
        suites = @(
            [ordered]@{
                id = $StageName.ToUpperInvariant()
                name = $suiteName
                total = $total
                passed = $passed
                failed = $failed
                skipped = $skipped
            }
        )
        cases = $caseArray
        artifacts = $artifactArray
        gate_result = $gateResult
    }

    if ($null -ne $Stability) {
        $result["stability"] = $Stability
    }
    if ((@($GateChecks)).Count -gt 0) {
        $result["gate_checks"] = @($GateChecks)
    }

    return $result
}

function Get-NumericValue {
    param(
        [hashtable]$Object,
        [string]$Key
    )

    if ($Object.ContainsKey($Key)) {
        $parsed = 0.0
        if ([double]::TryParse([string]$Object[$Key], [ref]$parsed)) {
            return $parsed
        }
    }
    return 0.0
}

function Get-StabilitySummary {
    param(
        [string]$ArtifactsDir
    )

    $stabilityDir = Join-Path $ArtifactsDir "stability"
    $summary = [ordered]@{
        report_count = 0
        samples = 0
        max_memory_mb = 0
        max_handle_count = 0
        max_queue_depth = 0
        total_dropped_frames = 0
        threshold_breaches = 0
    }

    if (-not (Test-Path -LiteralPath $stabilityDir)) {
        return $summary
    }

    $resourceFiles = @(Get-ChildItem -Path $stabilityDir -Recurse -File -Filter "*.resource.json" -ErrorAction SilentlyContinue)
    foreach ($file in $resourceFiles) {
        $raw = $null
        try {
            $raw = Get-Content -Raw -LiteralPath $file.FullName | ConvertFrom-Json -AsHashtable
        } catch {
            continue
        }

        $summary.report_count += 1
        $summary.samples += [int](Get-NumericValue -Object $raw -Key "sample_count")
        $summary.max_memory_mb = [Math]::Max($summary.max_memory_mb, [int](Get-NumericValue -Object $raw -Key "max_memory_mb"))
        $summary.max_handle_count = [Math]::Max($summary.max_handle_count, [int](Get-NumericValue -Object $raw -Key "max_handle_count"))
        $summary.max_queue_depth = [Math]::Max($summary.max_queue_depth, [int](Get-NumericValue -Object $raw -Key "max_queue_depth"))
        $summary.total_dropped_frames += [int](Get-NumericValue -Object $raw -Key "total_dropped_frames")
        if ($raw.ContainsKey("threshold_breaches") -and ($raw["threshold_breaches"] -is [System.Collections.IEnumerable])) {
            $summary.threshold_breaches += (@($raw["threshold_breaches"])).Count
        }
    }

    return $summary
}

function Invoke-GateBlockingSelfCheck {
    param(
        [string]$ArtifactsDir
    )

    $started = Get-Date
    $gateDir = Join-Path $ArtifactsDir "gate"
    $runDir = Join-Path $gateDir "l4-st-005-selfcheck"
    New-Item -ItemType Directory -Path $runDir -Force | Out-Null

    $reportJsonPath = Join-Path $runDir "report.json"
    $reportMdPath = Join-Path $runDir "report.md"
    $evidencePath = Join-Path $gateDir "l4-st-005-blocking.log"

    $invalidReport = [ordered]@{
        run_id = "gate-selfcheck-json"
        git_commit = "self-check"
        mode = "fast"
        machine = "self-check"
        started_at = (Get-Date).ToUniversalTime().ToString("o")
        ended_at = (Get-Date).ToUniversalTime().ToString("o")
        summary = [ordered]@{
            total = 1
            passed = 1
            failed = 0
            skipped = 0
            duration_seconds = 1
        }
        suites = @()
        cases = @()
        artifacts = @()
        gate_result = "PASS"
    }
    $invalidReport | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath $reportJsonPath -Encoding UTF8
    @(
        "# Gate Self Check",
        "",
        "- run_id: gate-selfcheck-md"
    ) | Set-Content -LiteralPath $reportMdPath -Encoding UTF8

    $status = "passed"
    $message = "validator blocked invalid report as expected"

    try {
        & (Join-Path $PSScriptRoot "validate_report_schema.ps1") -RunDir $runDir | Out-Null
        $status = "failed"
        $message = "validator accepted invalid report unexpectedly"
    } catch {
        $message = "blocked invalid report: $($_.Exception.Message)"
    }

    $duration = [int](((Get-Date) - $started).TotalMilliseconds)
    "status=$status; message=$message" | Set-Content -LiteralPath $evidencePath -Encoding UTF8

    $case = [ordered]@{
        id = "L4-ST-005"
        name = "Gate blocking effectiveness"
        status = $status
        duration_ms = $duration
        message = $message
    }

    $gateCheck = [ordered]@{
        rule_id = "stage5_gate_blocking"
        passed = ($status -eq "passed")
        message = $message
        evidence_path = $evidencePath
    }

    return [ordered]@{
        case = $case
        gate_check = $gateCheck
    }
}

if (-not $RunId) {
    $RunId = "{0}-{1}-{2}" -f $Stage, (Get-Date -Format "yyyyMMdd-HHmmss"), $Mode
}

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$reportsRoot = Join-Path $repoRoot "reports"
$runDir = Join-Path $reportsRoot $RunId
$artifactsDir = Join-Path $runDir "artifacts"
New-Item -ItemType Directory -Path $artifactsDir -Force | Out-Null

$originalRunId = $env:FIRESHOT_REPORT_RUN_ID
$originalArtifactsDir = $env:FIRESHOT_ARTIFACTS_DIR
$originalTestMode = $env:FIRESHOT_TEST_MODE
$env:FIRESHOT_REPORT_RUN_ID = $RunId
$env:FIRESHOT_ARTIFACTS_DIR = $artifactsDir
$env:FIRESHOT_TEST_MODE = $Mode

$suiteStarted = Get-Date
$cases = @()
$gateChecks = @()
$stabilitySummary = $null
if ($Stage -eq "stage5") {
    $gateChecks += [ordered]@{
        rule_id = "stage5_preflight"
        passed = $true
        message = "stage5 report envelope preflight"
        evidence_path = (Join-Path $runDir "report.json")
    }
} elseif ($Stage -eq "stage6") {
    $gateChecks += [ordered]@{
        rule_id = "stage6_preflight"
        passed = $true
        message = "stage6 report envelope preflight"
        evidence_path = (Join-Path $runDir "report.json")
    }
}

try {
    $caseDefinitions = Get-CaseDefinitions -StageName $Stage -ExecutionMode $Mode
    if ($Case) {
        $caseDefinitions = @($caseDefinitions | Where-Object { $_.id -eq $Case -or $_.name -eq $Case })
        if ($caseDefinitions.Count -eq 0) {
            $ids = (@((Get-CaseDefinitions -StageName $Stage -ExecutionMode $Mode) | ForEach-Object { $_.id })) -join ", "
            throw "Unknown case selector '$Case'. Supported ids for ${Stage}: $ids."
        }
    }

    foreach ($definition in $caseDefinitions) {
        $cases += Invoke-Case -CaseId $definition.id -Name $definition.name -Command $definition.command
    }

    $suiteEnded = Get-Date
    $artifacts = Collect-Artifacts -ArtifactsDir $artifactsDir
    if ($Stage -eq "stage5") {
        $stabilitySummary = Get-StabilitySummary -ArtifactsDir $artifactsDir
    }
    $intermediateResult = New-Result `
        -StageName $Stage `
        -Cases $cases `
        -Artifacts $artifacts `
        -StartedAt $suiteStarted `
        -EndedAt $suiteEnded `
        -Stability $stabilitySummary `
        -GateChecks $gateChecks
    $resultFile = New-TemporaryFile
    $intermediateResult | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath $resultFile -Encoding UTF8

    $generatedRunDir = & (Join-Path $PSScriptRoot "generate_report.ps1") `
        -Mode $Mode `
        -RunId $RunId `
        -StartedAt $suiteStarted.ToUniversalTime().ToString("o") `
        -EndedAt $suiteEnded.ToUniversalTime().ToString("o") `
        -ResultJsonPath $resultFile

    $schemaCase = Invoke-Case -CaseId "L3-RP-001" -Name "Report generation + schema/run_id validation" -Command {
        & (Join-Path $PSScriptRoot "validate_report_schema.ps1") -RunDir $generatedRunDir | Out-Host
    }
    $cases += $schemaCase
    $gateChecks += [ordered]@{
        rule_id = "report_schema_validation"
        passed = ($schemaCase.status -eq "passed")
        message = $schemaCase.message
        evidence_path = (Join-Path $generatedRunDir "report.json")
    }

    if ($Stage -eq "stage5") {
        $gateSelfCheck = Invoke-GateBlockingSelfCheck -ArtifactsDir $artifactsDir
        $cases += $gateSelfCheck.case
        $gateChecks += $gateSelfCheck.gate_check
    }

    $artifacts = Collect-Artifacts -ArtifactsDir $artifactsDir
    $artifactCase = New-ArtifactValidationCase -StageName $Stage -Artifacts $artifacts
    $cases += $artifactCase
    $gateChecks += [ordered]@{
        rule_id = "stage_artifact_presence"
        passed = ($artifactCase.status -eq "passed")
        message = $artifactCase.message
        evidence_path = (Join-Path $generatedRunDir "report.md")
    }
    if ($Stage -eq "stage5") {
        $stabilitySummary = Get-StabilitySummary -ArtifactsDir $artifactsDir
    }

    $finalEnded = Get-Date
    $finalResult = New-Result `
        -StageName $Stage `
        -Cases $cases `
        -Artifacts $artifacts `
        -StartedAt $suiteStarted `
        -EndedAt $finalEnded `
        -Stability $stabilitySummary `
        -GateChecks $gateChecks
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
}
finally {
    if ($null -eq $originalRunId) {
        Remove-Item Env:FIRESHOT_REPORT_RUN_ID -ErrorAction SilentlyContinue
    } else {
        $env:FIRESHOT_REPORT_RUN_ID = $originalRunId
    }

    if ($null -eq $originalArtifactsDir) {
        Remove-Item Env:FIRESHOT_ARTIFACTS_DIR -ErrorAction SilentlyContinue
    } else {
        $env:FIRESHOT_ARTIFACTS_DIR = $originalArtifactsDir
    }

    if ($null -eq $originalTestMode) {
        Remove-Item Env:FIRESHOT_TEST_MODE -ErrorAction SilentlyContinue
    } else {
        $env:FIRESHOT_TEST_MODE = $originalTestMode
    }
}

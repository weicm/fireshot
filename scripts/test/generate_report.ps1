param(
    [ValidateSet("fast", "full")]
    [string]$Mode = "fast",
    [string]$RunId,
    [string]$ResultJsonPath = "",
    [string]$StartedAt = "",
    [string]$EndedAt = ""
)

$ErrorActionPreference = "Stop"

if (-not $RunId) {
    $RunId = "{0}-{1}" -f (Get-Date -Format "yyyyMMdd-HHmmss"), $Mode
}
if (-not $StartedAt) {
    $StartedAt = (Get-Date).ToUniversalTime().ToString("o")
}
if (-not $EndedAt) {
    $EndedAt = (Get-Date).ToUniversalTime().ToString("o")
}

$result = @{
    summary = @{
        total = 0
        passed = 0
        failed = 0
        skipped = 0
        duration_seconds = 0
    }
    suites = @()
    cases = @()
    artifacts = @()
    gate_result = "PASS"
}

if ($ResultJsonPath -and (Test-Path -LiteralPath $ResultJsonPath)) {
    $loaded = Get-Content -Raw -LiteralPath $ResultJsonPath | ConvertFrom-Json -AsHashtable
    if ($loaded.ContainsKey("summary")) { $result.summary = $loaded.summary }
    if ($loaded.ContainsKey("suites")) { $result.suites = @($loaded.suites) }
    if ($loaded.ContainsKey("cases")) { $result.cases = @($loaded.cases) }
    if ($loaded.ContainsKey("artifacts")) { $result.artifacts = @($loaded.artifacts) }
    if ($loaded.ContainsKey("gate_result")) { $result.gate_result = $loaded.gate_result }
}

$gitCommit = "unknown"
try {
    $commit = (git rev-parse --short HEAD 2>$null).Trim()
    if ($commit) { $gitCommit = $commit }
} catch {}

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$reportsRoot = Join-Path $repoRoot "reports"
$runDir = Join-Path $reportsRoot $RunId
$logsDir = Join-Path $runDir "logs"
$artifactsDir = Join-Path $runDir "artifacts"
$latestDir = Join-Path $reportsRoot "latest"

New-Item -ItemType Directory -Path $logsDir -Force | Out-Null
New-Item -ItemType Directory -Path $artifactsDir -Force | Out-Null

$report = [ordered]@{
    run_id = $RunId
    git_commit = $gitCommit
    mode = $Mode
    machine = $env:COMPUTERNAME
    started_at = $StartedAt
    ended_at = $EndedAt
    summary = $result.summary
    suites = $result.suites
    cases = $result.cases
    artifacts = $result.artifacts
    gate_result = $result.gate_result
}

$reportJsonPath = Join-Path $runDir "report.json"
$reportMdPath = Join-Path $runDir "report.md"
$summaryLogPath = Join-Path $logsDir "summary.log"

$report | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath $reportJsonPath -Encoding UTF8

function Get-ArtifactMetadata {
    param(
        [string]$ArtifactPath,
        [string]$Kind
    )

    if (-not ($Kind -in @("mp4", "gif"))) {
        return ""
    }
    if (-not (Test-Path -LiteralPath $ArtifactPath)) {
        return ""
    }

    try {
        $bytes = [System.IO.File]::ReadAllBytes($ArtifactPath)
        $content = [System.Text.Encoding]::ASCII.GetString($bytes)
        $match = [regex]::Match($content, "FSHOT\s+([^\r\n]+)")
        if ($match.Success) {
            return $match.Groups[1].Value.Trim()
        }
    } catch {
        return ""
    }

    return ""
}

$caseLines = @()
if ($report.cases.Count -eq 0) {
    $caseLines += "_No cases executed._"
} else {
    $caseLines += "| test_case_id | name | status | duration_ms | message |"
    $caseLines += "|---|---|---|---:|---|"
    foreach ($case in $report.cases) {
        $caseMessage = [string]$case.message
        $caseMessage = $caseMessage -replace "`r?`n", "<br/>"
        $caseMessage = $caseMessage -replace '\|', '\|'
        $caseLines += "| {0} | {1} | {2} | {3} | {4} |" -f `
            $case.id, `
            $case.name, `
            $case.status, `
            $case.duration_ms, `
            $caseMessage
    }
}

$artifactLines = @()
if ($report.artifacts.Count -eq 0) {
    $artifactLines += "_No artifacts captured._"
} else {
    $artifactLines += "| kind | path | size_bytes | metadata |"
    $artifactLines += "|---|---|---:|---|"
    foreach ($artifact in $report.artifacts) {
        $artifactPath = [string]$artifact.path
        $artifactPath = $artifactPath -replace '\|', '\|'
        $artifactMetadata = Get-ArtifactMetadata -ArtifactPath $artifactPath -Kind ([string]$artifact.kind)
        $artifactMetadata = $artifactMetadata -replace '\|', '\|'
        $artifactLines += "| {0} | {1} | {2} | {3} |" -f `
            $artifact.kind, `
            $artifactPath, `
            $artifact.size_bytes, `
            $artifactMetadata
    }
}

$reportMd = @(
    "# Fireshot Test Report",
    "",
    "- run_id: $($report.run_id)",
    "- git_commit: $($report.git_commit)",
    "- mode: $($report.mode)",
    "- machine: $($report.machine)",
    "- started_at: $($report.started_at)",
    "- ended_at: $($report.ended_at)",
    "- gate_result: $($report.gate_result)",
    "",
    "## Summary",
    "",
    "- total: $($report.summary.total)",
    "- passed: $($report.summary.passed)",
    "- failed: $($report.summary.failed)",
    "- skipped: $($report.summary.skipped)",
    "- duration_seconds: $($report.summary.duration_seconds)",
    "",
    "## Cases",
    ""
) + $caseLines + @(
    "",
    "## Artifacts",
    ""
) + $artifactLines + @(
    "",
    "## Paths",
    "",
    "- report_json: $reportJsonPath",
    "- report_md: $reportMdPath",
    "- logs_dir: $logsDir",
    "- artifacts_dir: $artifactsDir"
)

$reportMd -join "`r`n" | Set-Content -LiteralPath $reportMdPath -Encoding UTF8

"run_id=$($report.run_id); gate_result=$($report.gate_result); mode=$($report.mode)" | `
    Set-Content -LiteralPath $summaryLogPath -Encoding UTF8

if (Test-Path -LiteralPath $latestDir) {
    Remove-Item -LiteralPath $latestDir -Recurse -Force -ErrorAction SilentlyContinue
}
Copy-Item -LiteralPath $runDir -Destination $latestDir -Recurse -Force

Write-Output $runDir

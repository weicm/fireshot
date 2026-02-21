param(
    [Parameter(Mandatory = $true)]
    [string]$RunDir
)

$ErrorActionPreference = "Stop"

function Assert-HasKey {
    param(
        [hashtable]$Object,
        [string]$Key
    )
    if (-not $Object.ContainsKey($Key)) {
        throw "Schema validation failed: missing key '$Key'."
    }
}

function Assert-NonEmptyString {
    param(
        [hashtable]$Object,
        [string]$Key
    )
    Assert-HasKey -Object $Object -Key $Key
    $value = [string]$Object[$Key]
    if ([string]::IsNullOrWhiteSpace($value)) {
        throw "Schema validation failed: '$Key' must be non-empty string."
    }
}

function Assert-Numeric {
    param(
        [hashtable]$Object,
        [string]$Key
    )
    Assert-HasKey -Object $Object -Key $Key
    $value = $Object[$Key]
    $parsed = 0.0
    if (-not [double]::TryParse([string]$value, [ref]$parsed)) {
        throw "Schema validation failed: '$Key' must be numeric."
    }
}

$reportJsonPath = Join-Path $RunDir "report.json"
$reportMdPath = Join-Path $RunDir "report.md"

if (-not (Test-Path -LiteralPath $reportJsonPath)) {
    throw "Schema validation failed: report.json missing at '$reportJsonPath'."
}
if (-not (Test-Path -LiteralPath $reportMdPath)) {
    throw "Schema validation failed: report.md missing at '$reportMdPath'."
}

$report = Get-Content -Raw -LiteralPath $reportJsonPath | ConvertFrom-Json -AsHashtable

foreach ($key in @(
    "run_id",
    "git_commit",
    "mode",
    "machine",
    "started_at",
    "ended_at",
    "summary",
    "suites",
    "cases",
    "artifacts",
    "gate_result"
)) {
    Assert-HasKey -Object $report -Key $key
}

foreach ($key in @("run_id", "git_commit", "mode", "machine", "started_at", "ended_at", "gate_result")) {
    Assert-NonEmptyString -Object $report -Key $key
}

if ($report["mode"] -notin @("fast", "full")) {
    throw "Schema validation failed: mode must be 'fast' or 'full'."
}
if ($report["gate_result"] -notin @("PASS", "FAIL", "WARN")) {
    throw "Schema validation failed: gate_result must be PASS/FAIL/WARN."
}

if (-not ($report["summary"] -is [hashtable])) {
    throw "Schema validation failed: summary must be an object."
}
$summary = $report["summary"]
foreach ($key in @("total", "passed", "failed", "skipped", "duration_seconds")) {
    Assert-Numeric -Object $summary -Key $key
}

if (-not ($report["suites"] -is [System.Collections.IEnumerable])) {
    throw "Schema validation failed: suites must be an array."
}
if (-not ($report["cases"] -is [System.Collections.IEnumerable])) {
    throw "Schema validation failed: cases must be an array."
}
if (-not ($report["artifacts"] -is [System.Collections.IEnumerable])) {
    throw "Schema validation failed: artifacts must be an array."
}

$mdContent = Get-Content -Raw -LiteralPath $reportMdPath
$runIdMatch = [regex]::Match($mdContent, "-\s*run_id:\s*([^\r\n]+)")
if (-not $runIdMatch.Success) {
    throw "Schema validation failed: run_id missing in report.md."
}
$runIdInMd = $runIdMatch.Groups[1].Value.Trim()
if ($runIdInMd -ne $report["run_id"]) {
    throw "Schema validation failed: run_id mismatch between report.md and report.json."
}

Write-Output "Schema validation passed: $reportJsonPath"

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

function Assert-Boolean {
    param(
        [hashtable]$Object,
        [string]$Key
    )
    Assert-HasKey -Object $Object -Key $Key
    $value = $Object[$Key]
    if (-not ($value -is [bool])) {
        throw "Schema validation failed: '$Key' must be boolean."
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

$stageSuiteId = ""
foreach ($suite in @($report["suites"])) {
    if (-not ($suite -is [hashtable])) {
        continue
    }
    if (-not $suite.ContainsKey("id")) {
        continue
    }

    $suiteId = ([string]$suite["id"]).ToUpperInvariant()
    if ($suiteId -in @("STAGE5", "STAGE6")) {
        $stageSuiteId = $suiteId
        break
    }
}

if ($stageSuiteId -eq "STAGE5") {
    Assert-HasKey -Object $report -Key "stability"
    if (-not ($report["stability"] -is [hashtable])) {
        throw "Schema validation failed: stability must be an object for stage5."
    }
    $stability = $report["stability"]
    foreach ($key in @(
        "report_count",
        "samples",
        "max_memory_mb",
        "max_handle_count",
        "max_queue_depth",
        "total_dropped_frames",
        "threshold_breaches"
    )) {
        Assert-Numeric -Object $stability -Key $key
    }

    Assert-HasKey -Object $report -Key "gate_checks"
    if (-not ($report["gate_checks"] -is [System.Collections.IEnumerable])) {
        throw "Schema validation failed: gate_checks must be an array for stage5."
    }

    $gateChecks = @($report["gate_checks"])
    if ($gateChecks.Count -eq 0) {
        throw "Schema validation failed: gate_checks must be non-empty for stage5."
    }
    foreach ($gateCheck in $gateChecks) {
        if (-not ($gateCheck -is [hashtable])) {
            throw "Schema validation failed: each gate_check must be an object."
        }
        foreach ($key in @("rule_id", "message", "evidence_path")) {
            Assert-NonEmptyString -Object $gateCheck -Key $key
        }
        Assert-Boolean -Object $gateCheck -Key "passed"
    }
}

if ($stageSuiteId -eq "STAGE6") {
    Assert-HasKey -Object $report -Key "gate_checks"
    if (-not ($report["gate_checks"] -is [System.Collections.IEnumerable])) {
        throw "Schema validation failed: gate_checks must be an array for stage6."
    }

    $gateChecks = @($report["gate_checks"])
    if ($gateChecks.Count -eq 0) {
        throw "Schema validation failed: gate_checks must be non-empty for stage6."
    }
    foreach ($gateCheck in $gateChecks) {
        if (-not ($gateCheck -is [hashtable])) {
            throw "Schema validation failed: each gate_check must be an object."
        }
        foreach ($key in @("rule_id", "message", "evidence_path")) {
            Assert-NonEmptyString -Object $gateCheck -Key $key
        }
        Assert-Boolean -Object $gateCheck -Key "passed"
    }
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

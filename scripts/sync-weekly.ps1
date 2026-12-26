param(
    [string]$SuiteDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$BinaryPath = "",
    [int]$StaleHours = 168,
    [switch]$Force
)

$ErrorActionPreference = "Continue"

if ([string]::IsNullOrWhiteSpace($BinaryPath)) {
    $cmd = Get-Command poteto-sync -ErrorAction SilentlyContinue
    if ($cmd) {
        $BinaryPath = $cmd.Source
    } else {
        $BinaryPath = Join-Path $SuiteDir "tools\poteto-sync\target\release\poteto-sync.exe"
    }
}

if (-not (Test-Path -LiteralPath $BinaryPath)) {
    throw "poteto-sync binary not found at $BinaryPath"
}

$targets = @(
    @{
        handle    = "poteto"
        corpus    = Join-Path $SuiteDir "corpus"
        latest_md = Join-Path $SuiteDir "skills\poteto-playbook\references\05-latest-tips.md"
        rel_ref   = "poteto-playbook\references\05-latest-tips.md"
    },
    @{
        handle    = "bcherny"
        corpus    = Join-Path $SuiteDir "corpus\bcherny"
        latest_md = Join-Path $SuiteDir "skills\poteto-playbook\references\07-bcherny-latest-tips.md"
        rel_ref   = "poteto-playbook\references\07-bcherny-latest-tips.md"
    }
)

$results = @()
foreach ($t in $targets) {
    $syncArgs = @(
        "sync",
        "--handle", $t.handle,
        "--corpus", $t.corpus,
        "--latest-md", $t.latest_md,
        "--ttl-hours", "6",
        "--stale-hours", "$StaleHours",
        "--json"
    )
    if ($Force) { $syncArgs += "--force" }
    $raw = & $BinaryPath @syncArgs 2>&1 | Out-String
    $exitCode = $LASTEXITCODE
    $parsed = $null
    try { $parsed = $raw | ConvertFrom-Json } catch {}
    $results += [ordered]@{
        handle    = $t.handle
        exit_code = $exitCode
        status    = if ($parsed) { $parsed.status } else { "error" }
        newly_hydrated = if ($parsed) { $parsed.newly_hydrated } else { 0 }
        total_records  = if ($parsed) { $parsed.total_records } else { $null }
        message   = if ($parsed) { $parsed.message } else { $raw.Trim() }
    }
}

# Propagate updated latest-tips feeds to installed host skill folders if present
$hostRoots = @(
    (Join-Path $env:USERPROFILE ".claude\skills"),
    (Join-Path $env:USERPROFILE ".codex\skills"),
    (Join-Path $env:USERPROFILE ".gemini\config\skills")
)
$propagated = @()
foreach ($h in $hostRoots) {
    $refDir = Join-Path $h "poteto-playbook\references"
    if (Test-Path -LiteralPath $refDir) {
        foreach ($t in $targets) {
            if (Test-Path -LiteralPath $t.latest_md) {
                $dst = Join-Path $h $t.rel_ref
                Copy-Item -LiteralPath $t.latest_md -Destination $dst -Force
                $propagated += $dst
            }
        }
    }
}

$logDir = Join-Path $SuiteDir ".local_sources"
if (-not (Test-Path -LiteralPath $logDir)) {
    New-Item -ItemType Directory -Path $logDir -Force | Out-Null
}
$summary = [ordered]@{
    ran_at_utc = (Get-Date).ToUniversalTime().ToString("o")
    binary     = $BinaryPath
    results    = $results
    propagated_count = $propagated.Count
}
$summaryJson = $summary | ConvertTo-Json -Depth 6
Set-Content -Path (Join-Path $logDir "weekly-sync-last.json") -Value $summaryJson -Encoding UTF8
Write-Output $summaryJson

param(
    [string]$SuiteDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$BinaryPath = (Join-Path (Resolve-Path (Join-Path $PSScriptRoot "..")).Path "tools\poteto-sync\target\release\poteto-sync.exe"),
    [string]$TaskName = "PotetoPlaybookDailySync",
    [string]$TriggerTime = "09:00"
)

if (-not (Test-Path $BinaryPath)) {
    throw "poteto-sync binary not found at $BinaryPath. Build it first with: cargo build --release"
}

$corpus = Join-Path $SuiteDir "corpus"
$latestMd = Join-Path $SuiteDir "skills\poteto-playbook\references\05-latest-tips.md"
$args = "sync --corpus `"$corpus`" --latest-md `"$latestMd`" --ttl-hours 6 --json"

$action = New-ScheduledTaskAction -Execute $BinaryPath -Argument $args
$trigger = New-ScheduledTaskTrigger -Daily -At $TriggerTime
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable

Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Settings $settings -Force | Out-Null
Write-Output "Registered scheduled task '$TaskName' daily at $TriggerTime -> $BinaryPath $args"

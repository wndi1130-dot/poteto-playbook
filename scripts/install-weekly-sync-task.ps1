param(
    [string]$SuiteDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$TaskName = "PotetoBorisWeeklySync",
    [System.DayOfWeek]$DayOfWeek = [System.DayOfWeek]::Sunday,
    [string]$TriggerTime = "09:00"
)

$syncScript = Join-Path $SuiteDir "scripts\sync-weekly.ps1"
if (-not (Test-Path -LiteralPath $syncScript)) {
    throw "Weekly sync script not found at $syncScript"
}

$args = "-NoProfile -ExecutionPolicy Bypass -File `"$syncScript`" -SuiteDir `"$SuiteDir`""
$action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument $args
$trigger = New-ScheduledTaskTrigger -Weekly -DaysOfWeek $DayOfWeek -At $TriggerTime
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable

Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Settings $settings -Force | Out-Null
Write-Output "Registered weekly scheduled task '$TaskName' every $DayOfWeek at $TriggerTime -> powershell.exe $args"

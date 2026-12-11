param([string]$Executable = "$env:LOCALAPPDATA\dictt\dictt.exe")

$ErrorActionPreference = 'Stop'
$logPath = Join-Path $env:LOCALAPPDATA 'by.ivan.dictt\logs\dictt.log'
if (-not (Test-Path -LiteralPath $Executable -PathType Leaf)) {
    throw "dictt executable not found: $Executable. Supply -Executable with its path."
}

Write-Host "Executable: $((Resolve-Path -LiteralPath $Executable).Path)"
Write-Host "Log: $logPath"
Write-Host 'Press and hold the configured hotkey, then try changing it in Settings.'
Write-Host 'Ctrl+C stops watching the log; dictt keeps running.'
$running = @(Get-Process dictt -ErrorAction SilentlyContinue)
if ($running.Count -eq 0) {
    Start-Process -FilePath $Executable -WindowStyle Hidden
} else {
    $running | ForEach-Object { Write-Host "Already running: PID $($_.Id), $($_.Path)" }
    Write-Host 'To test another build, quit the current instance from its tray menu first.'
}

$deadline = (Get-Date).AddSeconds(15)
while (-not (Test-Path -LiteralPath $logPath)) {
    if ((Get-Date) -ge $deadline) {
        throw 'dictt did not create its log within 15 seconds. Check whether the process is running.'
    }
    Start-Sleep -Milliseconds 250
}
Get-Content -LiteralPath $logPath -Encoding UTF8 -Tail 30 -Wait

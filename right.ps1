# Throwaway, for GitHub's hosted machine alone: its own account gets the right
# "Lock pages in memory", and a task with a new logon runs the lab with it.
param([string]$Command)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'only on a hosted machine' }
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$d = $env:RUNNER_TEMP
secedit /export /cfg "$d\old.inf" /areas USER_RIGHTS | Out-Null
$text = Get-Content "$d\old.inf"
if ($text -match '^SeLockMemoryPrivilege') {
  if (-not ($text -match "^SeLockMemoryPrivilege.*$sid")) { $text = $text -replace '^(SeLockMemoryPrivilege\s*=.*)$', ('$1,*' + $sid) }
} else {
  $text = $text -replace '^\[Privilege Rights\]$', "[Privilege Rights]`r`nSeLockMemoryPrivilege = *$sid"
}
$text | Set-Content -Encoding Unicode "$d\new.inf"
secedit /configure /db "$d\r.sdb" /cfg "$d\new.inf" /areas USER_RIGHTS
$py = (Get-Command python).Source
Remove-Item "$d\right.log", "$d\right.done" -ErrorAction SilentlyContinue
"@echo off`r`ncd /d $PWD`r`nset PYTHONUTF8=1`r`n`"$py`" -u $Command > `"$d\right.log`" 2>&1`r`necho %errorlevel% > `"$d\right.done`"`r`n" | Set-Content -Encoding Ascii "$d\right.cmd"
$action = New-ScheduledTaskAction -Execute "$d\right.cmd"
$who = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$env:USERNAME" -LogonType S4U -RunLevel Highest
$how = New-ScheduledTaskSettingsSet -Priority 4 -ExecutionTimeLimit (New-TimeSpan -Hours 2)
Register-ScheduledTask -TaskName pages -Action $action -Principal $who -Settings $how -Force | Out-Null
Start-ScheduledTask pages
$seen = 0
do {
  Start-Sleep 3
  $done = Test-Path "$d\right.done"
  $lines = @(Get-Content "$d\right.log" -ErrorAction SilentlyContinue)
  if ($lines.Count -gt $seen) { $lines[$seen..($lines.Count - 1)]; $seen = $lines.Count }
} until ($done)
exit [int](Get-Content "$d\right.done").Trim()

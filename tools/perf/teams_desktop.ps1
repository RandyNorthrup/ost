# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

# teams_desktop.ps1: Teams desktop (new Teams, MSTeams_8wekyb3d8bbwe) helper for the perf benchmark,
# run on the Windows test PC (testpc1). Driven from the laptop by teams_desktop.sh, which scp's this
# file to C:\Users\<user>\ost-perf\ and calls it over ssh (remote shell is PowerShell).
#
#   -Action status     Teams processes, the WebView2 debug env var, Teams/WebView2/Windows versions
#   -Action load       CPU % over 10 s (Get-Counter), free RAM, vmmemWSL CPU seconds delta
#   -Action cdp-on     set user env var WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<Port>
#   -Action cdp-off    remove it again
#   -Action stop       stop ms-teams (CloseMainWindow, then Stop-Process by pid) and wait until no
#                      ms-teams / Teams-owned msedgewebview2 is left
#   -Action launch     start Teams in the console session; writes the launch wall clock (epoch ms,
#                      taken right before the start call) to ost-perf\t0.txt and prints it
#   -Action sample     process counters summed over ms-teams + every msedgewebview2 whose parent
#                      chain leads to ms-teams: private working set MB, CPU % over -Seconds
#                      (100% = one core)
#   -Action size       installed size of the MSTeams package folder(s), MB
#
# GUI actions (launch, cdp-on/off: so explorer in the console session picks up the env change via
# WM_SETTINGCHANGE) run inside a temporary Interactive scheduled task for the logged-on user, as in
# the OST repo's .local/signin tool. Nothing is left registered afterwards.
param([string]$Action = 'status', [int]$Port = 9538, [int]$Seconds = 60)
$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:USERPROFILE 'ost-perf'
New-Item -ItemType Directory -Force $dir | Out-Null

function Invoke-Interactive([string]$scriptText, [int]$timeoutSec = 60) {
  $ps1 = Join-Path $dir ('task-' + [guid]::NewGuid().ToString('N').Substring(0, 8) + '.ps1')
  Set-Content -Path $ps1 -Value $scriptText -Encoding UTF8
  $name = 'OST perf ' + [IO.Path]::GetFileNameWithoutExtension($ps1)
  $act = New-ScheduledTaskAction -Execute 'conhost.exe' -Argument "--headless powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$ps1`""
  $pr = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$env:USERNAME" -LogonType Interactive
  Register-ScheduledTask -TaskName $name -Action $act -Principal $pr -Force | Out-Null
  try {
    Start-ScheduledTask -TaskName $name
    $end = (Get-Date).AddSeconds($timeoutSec)
    Start-Sleep -Milliseconds 300
    while ((Get-ScheduledTask -TaskName $name).State -eq 'Running' -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 200 }
  } finally {
    Unregister-ScheduledTask -TaskName $name -Confirm:$false
    Remove-Item $ps1 -Force -ErrorAction SilentlyContinue
  }
}

function Get-TeamsTree {
  $all = Get-CimInstance Win32_Process -Filter "Name='ms-teams.exe' OR Name='msedgewebview2.exe'"
  $teams = @($all | Where-Object Name -eq 'ms-teams.exe' | ForEach-Object ProcessId)
  $set = New-Object 'System.Collections.Generic.HashSet[int]'
  foreach ($t in $teams) { [void]$set.Add([int]$t) }
  do { $added = $false
    foreach ($p in $all) { if (-not $set.Contains([int]$p.ProcessId) -and $set.Contains([int]$p.ParentProcessId)) { [void]$set.Add([int]$p.ProcessId); $added = $true } }
  } while ($added)
  return @($set)
}

switch ($Action) {
  'status' {
    $tree = Get-TeamsTree
    "teams_tree_pids=" + ($tree -join ',')
    Get-Process -Id $tree -ErrorAction SilentlyContinue | Select-Object Id, ProcessName, SessionId, StartTime | Format-Table -AutoSize | Out-String -Width 200
    "env=" + [Environment]::GetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', 'User')
    "teams_version=" + (Get-AppxPackage MSTeams).Version
    $wv = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue
    "webview2_version=" + $wv.pv
    $os = Get-CimInstance Win32_OperatingSystem
    "windows=" + $os.Caption + ' ' + $os.Version + ' build ' + $os.BuildNumber + '.' + (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').UBR
    "listen=" + ((Get-NetTCPConnection -State Listen -LocalPort $Port -ErrorAction SilentlyContinue | ForEach-Object { "$($_.LocalAddress):$($_.LocalPort) pid $($_.OwningProcess)" }) -join '; ')
  }
  'load' {
    $w0 = (Get-Process vmmemWSL -ErrorAction SilentlyContinue | Measure-Object CPU -Sum).Sum
    $cpu = (Get-Counter '\Processor(_Total)\% Processor Time' -SampleInterval 1 -MaxSamples 10).CounterSamples | Measure-Object CookedValue -Average
    $w1 = (Get-Process vmmemWSL -ErrorAction SilentlyContinue | Measure-Object CPU -Sum).Sum
    $os = Get-CimInstance Win32_OperatingSystem
    'cpu_pct={0:N1} free_ram_mb={1} vmmemWSL_cpu_s_in_10s={2:N1}' -f $cpu.Average, [int]($os.FreePhysicalMemory / 1KB), ($w1 - $w0)
  }
  'cdp-on' {
    Invoke-Interactive "[Environment]::SetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', '--remote-debugging-port=$Port', 'User')"
    "env=" + [Environment]::GetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', 'User')
  }
  'cdp-off' {
    Invoke-Interactive "[Environment]::SetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', `$null, 'User')"
    "env=" + [Environment]::GetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', 'User')
  }
  'stop' {
    foreach ($p in @(Get-Process ms-teams -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    Start-Sleep 3
    foreach ($id in (Get-TeamsTree)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
    $end = (Get-Date).AddSeconds(30)
    while ((Get-TeamsTree).Count -gt 0 -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 300 }
    "stopped_at_ms=" + [DateTimeOffset]::Now.ToUnixTimeMilliseconds() + " left=" + ((Get-TeamsTree) -join ',')
  }
  'launch' {
    $t0file = Join-Path $dir 't0.txt'
    Remove-Item $t0file -ErrorAction SilentlyContinue
    Invoke-Interactive @"
`$t0 = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
Start-Process explorer.exe 'shell:AppsFolder\MSTeams_8wekyb3d8bbwe!MSTeams'
Set-Content -Path '$t0file' -Value `$t0
"@ 30
    "t0=" + (Get-Content $t0file)
  }
  'sample' {
    $tree = Get-TeamsTree
    if ($tree.Count -eq 0) { 'no teams'; break }
    # CPU per process: a process seen at both ends counts its difference, one
    # started during the window its whole time; one that exited is left out
    # (its CPU inside the window can't be told apart from before it).
    $c0 = @{}
    foreach ($p in (Get-Process -Id $tree -ErrorAction SilentlyContinue)) { $c0[$p.Id] = $p.TotalProcessorTime.TotalMilliseconds }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $Seconds
    $tree2 = Get-TeamsTree
    $procs = Get-Process -Id $tree2 -ErrorAction SilentlyContinue
    $cpu0 = 0; $cpu1 = 0
    foreach ($p in $procs) {
      $now = $p.TotalProcessorTime.TotalMilliseconds
      if ($c0.ContainsKey($p.Id)) { $cpu0 += $c0[$p.Id] }
      $cpu1 += $now
    }
    $el = $sw.Elapsed.TotalMilliseconds
    # private working set: Win32_PerfRawData_PerfProc_Process.WorkingSetPrivate (bytes)
    $ws = 0
    foreach ($p in (Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $tree2 -contains [int]$_.IDProcess })) { $ws += [double]$p.WorkingSetPrivate }
    # (and the private bytes, which Windows doesn't trim from an idle app's
    # working set under memory pressure)
    $priv = 0; $wsAll = 0
    foreach ($p in $procs) { $priv += [double]$p.PrivateMemorySize64; $wsAll += [double]$p.WorkingSet64 }
    # (ws_mb: the whole working set, shared pages included, as OST's RSS)
    'procs={0} private_ws_mb={1:N1} cpu_pct={2:N2} seconds={3:N1} private_mb={4:N1} ws_mb={5:N1}' -f $procs.Count, ($ws / 1MB), (100 * ($cpu1 - $cpu0) / $el), ($el / 1000), ($priv / 1MB), ($wsAll / 1MB)
  }
  'size' {
    $pk = Get-AppxPackage MSTeams
    $bytes = (Get-ChildItem -LiteralPath $pk.InstallLocation -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    'install_location={0} install_mb={1:N1}' -f $pk.InstallLocation, ($bytes / 1MB)
  }
}

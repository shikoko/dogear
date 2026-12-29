# Says what the processes of one Dogear do, as JSON: how much of a processor each used in the last two seconds, and whether
# its window still answers Windows. The first process of its pages also says which folder they keep their own things in.
param([Parameter(Mandatory)][string]$Binary)
$all = Get-CimInstance Win32_Process -Filter "Name='dogear.exe' OR Name='msedgewebview2.exe'"
$app = $all | Where-Object ExecutablePath -eq $Binary | Select-Object -First 1
$mine = @($app.ProcessId)
do { $before = $mine.Count; $mine = @($all | Where-Object { $mine -contains $_.ProcessId -or $mine -contains $_.ParentProcessId } | ForEach-Object ProcessId) } while ($mine.Count -gt $before)
$used = @{}
foreach ($id in $mine) { $used[$id] = (Get-Process -Id $id -ErrorAction SilentlyContinue).CPU }
Start-Sleep -Seconds 2
$said = foreach ($one in $all | Where-Object { $mine -contains $_.ProcessId }) {
  $now = Get-Process -Id $one.ProcessId -ErrorAction SilentlyContinue
  $kind = if ($one.CommandLine -match '--type=(\S+)') { $Matches[1] } elseif ($one.Name -eq 'dogear.exe') { 'Dogear' } else { 'browser' }
  $folder = if ($kind -eq 'browser' -and $one.CommandLine -match '--user-data-dir="?([^"]+?)"?(\s--|$)') { $Matches[1] }
  [pscustomobject]@{ id = $one.ProcessId; kind = $kind; busy = [math]::Round(($now.CPU - $used[$one.ProcessId]) / 2, 2); answers = $now.Responding; folder = $folder }
}
ConvertTo-Json -Compress @($said)

param([string]$LogPath)
$ErrorActionPreference = 'Stop'
$build = (Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\NOVA-BUILD.txt') -TotalCount 1)
if ($build -match '^NOVA ([a-f0-9]{40})$') { $commit = $Matches[1] } else { throw 'Invalid NOVA build identifier' }
$rows = @(Select-String -LiteralPath $LogPath -SimpleMatch -Pattern 'NOVA_BENCH_V1 ' | ForEach-Object {
    if ($_.Line -match 'NOVA_BENCH_V1 (\d+,\d+,\d+,\d+\.\d{3},(?:\d+\.\d{3})?(?:,\d+){9})(?:\s|$)') {
        "$commit,$($Matches[1])"
    }
})
if (!$rows.Count) {
    Write-Warning 'No full XeSS timing windows. Confirm XeSS FG is active and run for at least 5 seconds.'
    return
}
$file = Join-Path (Split-Path -Parent $LogPath) ('nova-bench-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff') + '.csv')
@(
    'commit,window,duration_us,intervals,host_present_fps,xess_sent_fps,p50_us,p95_us,p99_us,max_us,over_50ms,over_100ms,single_picture,unknown_status,fg_errors'
    $rows
) | Set-Content -LiteralPath $file -Encoding ASCII
Write-Host "Timing saved to $file"

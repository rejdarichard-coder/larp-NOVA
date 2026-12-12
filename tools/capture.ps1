# Called after exit, before another launch overwrites play.log.
param([string]$LogPath)
$ErrorActionPreference = 'Stop'
$rows = @(Select-String -LiteralPath $LogPath -SimpleMatch -Pattern @(
    'the card''s time by what ran (LARP_CARD_TIMES)',
    'the time submissions stood sent and not begun (LARP_CARD_TIMES)',
    'NOVA shader variant selected',
    'NOVA shader pair incomplete',
    'shader replacements: folder read'
) | ForEach-Object { $_.Line })
if (!($rows -match 'the card.s time by what ran')) {
    Write-Warning 'No GPU timing windows recorded. Keep the game running in the world for 60-90 seconds.'
    return
}
$folder = Split-Path -Parent $LogPath
$file = Join-Path $folder ('nova-gpu-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff') + '.txt')
$build = Join-Path $PSScriptRoot '..\NOVA-BUILD.txt'
@(
    Get-Content -LiteralPath $build
    "DoF batch=$env:LARP_DOF_BATCH GI fast=$env:LARP_GI_FAST"
    $rows
) | Set-Content -LiteralPath $file -Encoding UTF8
Write-Host "GPU timing saved to $file"

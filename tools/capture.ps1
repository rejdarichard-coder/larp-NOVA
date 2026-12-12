# Called after exit, before another launch overwrites play.log.
param([string]$LogPath)
$ErrorActionPreference = 'Stop'
$rows = @(Select-String -LiteralPath $LogPath -SimpleMatch -Pattern @(
    'the card''s time by what ran (LARP_CARD_TIMES)',
    'the time submissions stood sent and not begun (LARP_CARD_TIMES)',
    'NOVA shader variant selected',
    'NOVA Next read reuse totals',
    'NOVA DXR prebuild cache',
    'NOVA root signature reuse total',
    'NOVA XeFG host present intervals',
    'NOVA XeFG cumulative',
    'NOVA XeFG residency hint',
    'XeSS frame generation:',
    'NOVA native 16-bit device support',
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
    "Presentation batch=$env:LARP_NEXT_FG_BATCH direct=$env:LARP_NEXT_DIRECT_PRESENT UI=$env:LARP_NEXT_UI_LOAD"
    "Staged descriptor sweep=$env:LARP_NEXT_SWEEP retirement batch=$env:LARP_NEXT_RETIRE_BATCH"
    "XeFG region=$env:LARP_NEXT_FG_REGION residency=$env:LARP_NEXT_FG_RESIDENCY"
    "XeFG timing=$env:LARP_NEXT_XEFG_TIME history=$env:LARP_NEXT_XEFG_HISTORY"
    "List packing=$env:LARP_NEXT_PACK_LISTS root delta=$env:LARP_NEXT_ROOT_DELTA"
    "Root cache=$env:LARP_NEXT_ROOT_CACHE"
    "Lighting=$env:LARP_NEXT_LIGHTING makers=$env:LARP_NEXT_MAKERS"
    "Legacy product=$env:LARP_NEXT_LEGACY"
    "Direct cache handoff=$env:LARP_NEXT_CACHE_HANDOFF"
    "Packed data align=$env:LARP_NEXT_ALIGN permute=$env:LARP_NEXT_PERMUTE"
    "Vector extract=$env:LARP_NEXT_EXTRACT insert=$env:LARP_NEXT_INSERT"
    "Normalized buffers SNORM=$env:LARP_NEXT_SNORM UNORM=$env:LARP_NEXT_UNORM"
    "Texture runs=$env:LARP_NEXT_TEXTURE_RUNS"
    "DXR directory=$env:LARP_NEXT_RT_DIRECTORY scratch=$env:LARP_NEXT_RT_SCRATCH sizes=$env:LARP_NEXT_RT_SIZES"
    "Next roots=$env:LARP_NEXT_ROOTS reads=$env:LARP_NEXT_READS budget=$env:LARP_NEXT_BUDGET retire=$env:LARP_NEXT_RETIRE"
    "denoise=$env:LARP_NOVA_DENOISE triangle=$env:LARP_NOVA_TRIANGLE_RT half=$env:LARP_NOVA_FP16 arena=$env:LARP_NOVA_ARENA"
    "RNE=$env:LARP_NOVA_RNE copy=$env:LARP_NOVA_COPY_PLAN bins=$env:LARP_NOVA_SCRATCH_BINS trim=$env:LARP_NOVA_MIP_TRIM read=$env:LARP_NOVA_MIP_READ"
    $rows
) | Set-Content -LiteralPath $file -Encoding UTF8
Write-Host "GPU timing saved to $file"

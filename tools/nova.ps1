# Loaded after the AMD launcher's environment reset. Restart after each change.
$env:LARP_VIEW_HEAP = 'uncapped'
$env:LARP_AMD_WIDEN = '39f0e9aeb156a61c'
$env:LARP_DOF_COMPOSITE = '1'
$env:LARP_RADIANCE_GI = '1'
$env:LARP_TEX_AHEAD = '1'
$env:LARP_KEPT_MIPS_MB = '256'
$env:LARP_TEX_BLOCK_MB = '16'
$env:LARP_COMPACT_HALF = '1'
$env:LARP_REFLECTION_RCP = '1'
$env:LARP_SCRATCH_MID = '1'
$env:LARP_DOF_BATCH = '1'
$env:LARP_GI_FAST = '1'
$env:LARP_NOVA_DENOISE = '1'
$env:LARP_NOVA_TRIANGLE_RT = '1'
$env:LARP_NOVA_FP16 = '1'
$env:LARP_NOVA_ARENA = '1'
$env:LARP_NEXT_ROOTS = '1'
$env:LARP_NEXT_READS = '1'
$env:LARP_NEXT_BUDGET = '1'
$env:LARP_NEXT_RETIRE = '1'
$env:LARP_NEXT_XEFG_TIME = '1'
$env:LARP_NEXT_XEFG_HISTORY = '1'
$env:LARP_NOVA_RNE = '1'
$env:LARP_NOVA_COPY_PLAN = '1'
$env:LARP_NOVA_SCRATCH_BINS = '1'
$env:LARP_NOVA_MIP_TRIM = '1'
$env:LARP_NOVA_MIP_READ = '1'

# launch.ps1 clears LARP_* before this file runs. Only the diagnostic
# launcher sets NOVA_PROFILE for its own process tree.
if ($env:NOVA_PROFILE -eq '1') {
    $env:LARP_CARD_TIMES = '1'
}

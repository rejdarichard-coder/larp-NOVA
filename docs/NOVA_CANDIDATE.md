# NOVA Windows candidate

Extract into a fresh directory. BUILD.txt describes the AMD runtime base only.
NOVA-BUILD.txt identifies this modified build. NOVA-source.zip contains the
matching GPL source. Intel's runtime terms are in bin/xess.

Open launcher.cmd and point it at your files. Keep the existing console profile.
Verify 3840x2160, FSR Balanced, sharpening 0.2 and RT on in F10. Verify XeSS
2x in the log before measuring. Reapplying automatic presets may reset options.ini.

Use the benchmark protocol with 3433f44 and this build. Warm caches separately.
In bin/nova.ps1 set LARP_COMPACT_HALF to '0' for the previous conversion.
Compare dark gradients, highlights, reflections and moving silhouettes. Capture
native and displayed FPS separately, frame-time percentiles and VRAM.
Change only one option per restart. Restore GI, DoF, widening or texture-ahead
individually with '0', remove the retained mip cap with 'off', or restore the
old block size with '64'. Keep RT, Balanced and XeSS fixed.

The compiler change uses one hash-table lookup per candidate without changing
reuse scope, keys or store barriers. Measure cold translation separately.
The rounding experiment uses six integer operations after shift preparation
instead of eleven. This is an emitter count, not a GPU timing. Native conversion
remains deferred due to validator and rounding differences documented by
https://github.com/larpcity/larp/commit/c41a3b27ac .

## Additional A/B checks

- Set LARP_REFLECTION_RCP to '0' to restore host division. Check water,
  glass and moving highlights for block patterns. This adapts Dr.Jumbled's
  [reciprocal fix](https://github.com/larpcity/larp/commit/9b3d8db98)
  reviewed in smoothlarp. NOVA limits correction to reciprocals feeding ceil
  directly or through moves, joins and at most one multiply. It adds arithmetic
  in matching programs. There is no confirmed artifact at your render width.
- Set LARP_SCRATCH_MID to '0' to restore the previous 256 KiB to 4 MiB growth.
  This adapts vanya890's [scratch tier](https://github.com/larpcity/larp/commit/7605b3868)
  reviewed in gamingwithhomie/larp. A list that stops at 1 MiB instead of
  4 MiB requests 3 MiB less. Further growth can cost an extra allocation
  and 1 MiB more. Check long frames and memory in extended travel.
- The shader cache now shares one container parse and hash between the rules,
  learned workarounds and AMD descriptor widening. Both shader switches enter
  the host signature and have separate path revisions. Expect a cold first run.
  No translation manifest has been certified for this source revision.

The copy batching work reviewed in SousaTrashBin/larp (7d96eac33)
is already present here via e562f16. Keep AMD descriptor widening scoped
to the measured program. Fall3D2/Larp-Fall and larp-amd retain nonuniform
access for other divergent joins. No barrier or fence is removed.

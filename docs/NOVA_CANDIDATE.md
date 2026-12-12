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

# LARP-NOVA Runtime Benchmark Protocol

This protocol is for repeatable local A/B testing. It does not assume that either console profile or any optional graphics feature is faster.

## Before testing

Record the following for every run:

- LARP-NOVA commit SHA and release build date.
- Title build identifier shown by LARP at startup.
- Windows build, AMD Adrenalin driver version, and display refresh rate.
- Launch profile and the exact command/script used (Series S or Series X).
- Output resolution, in-game graphics settings, HDR state, and display mode.
- Upscaler/provider and version, render scale, sharpening, and frame-generation state.
- Any non-default LARP_* environment variables and F10 settings.
- Whether the shader/pipeline cache is cold or warm.

Keep the game scene, route, camera direction, weather/time, resolution, and all settings identical between comparisons.

## Capture procedure

1. Start from the same save/location and allow background loading and shader/pipeline compilation to settle.
2. Use the F9 performance overlay to record FPS/frame time, GPU busy, VRAM use/budget, upscaler state, frame generation, and pipeline progress.
3. Run the same 60–90 second route three times. Do not include menus, loading screens, or the initial shader compilation period in the steady-state sample.
4. Capture a frame-time trace if available; record average FPS, 1% low, and 0.1% low rather than relying on a single FPS reading.
5. Save the run log. Use larp.exe zip-logs to bundle logs for diagnosis when needed.
6. Repeat the sequence for the other console profile or one changed setting, changing only one variable at a time.

## Cold-cache and warm-cache runs

Treat cold-cache and warm-cache results as separate measurements. Do not delete shader/pipeline caches between every run: that measures compilation cost rather than steady-state performance. For a cold-cache comparison, document that the cache was cleared and allow the same first-run workload for each candidate.

## Comparison and acceptance

- Compare the median of the three runs; retain all individual results.
- Compare frame-time consistency and lows, not just average FPS.
- Check for visual regressions: temporal ghosting, disocclusion, shimmer, texture pop-in, missing geometry/effects, and HDR clipping.
- Check dedicated VRAM against the DXGI budget and note shared-memory growth, eviction, device removal, or crashes.
- Keep a change only when the improvement is repeatable and no material visual, stability, or compatibility regression appears.
- If results overlap within normal run-to-run variation, treat the change as inconclusive and keep the safer baseline.

## Results sheet

| Field | Run A | Run B | Run C |
|---|---:|---:|---:|
| Average FPS | | | |
| 1% low FPS | | | |
| 0.1% low FPS | | | |
| Average frame time (ms) | | | |
| GPU busy (%) | | | |
| Dedicated VRAM (GB) | | | |
| DXGI VRAM budget (GB) | | | |
| Shared GPU memory (GB) | | | |
| Pipeline work remaining | | | |
| Stutter / hitch notes | | | |
| Visual artifact notes | | | |

A comparison is valid only when the recorded scene, settings, cache state, and background workload are sufficiently matched.

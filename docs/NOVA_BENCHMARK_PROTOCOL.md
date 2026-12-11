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

## Descriptor heap layout A/B

The portable layout remains the reference configuration. The experimental wide layout is enabled with `LARP_VIEW_HEAP=uncapped` only in a build that contains both `shader-replace/` and its `shader-replace/uncapped/` variants.

For the comparison:

1. Keep the title scene, launch profile, resolution, graphics settings, upscaler, frame-generation provider, and all other options fixed.
2. Run the portable layout first. Record the host heap size and title-slot limit from the log, plus any warning that title slots read the null descriptor.
3. Run the wide layout with only `LARP_VIEW_HEAP` changed. Confirm the log reports a 2^21-slot heap and that replacement shaders report the uncapped layout. A missing wide shader must fall back to the translated shader; record any such fallback.
4. Compare the same scene across at least three runs for each layout. Inspect lighting, ray-traced shadows, reflections, geometry, texture detail, and any visual corruption. Check the frame-time distribution, GPU busy share, VRAM/budget, and long-session memory behavior.
5. Return to the portable layout if the wide heap probe fails, a wide replacement is missing unexpectedly, visual output regresses, or device instability appears.

Do not interpret a reduction in "title slots past the host limit" as a performance gain by itself. It is a descriptor-coverage/correctness result; FPS and visual fidelity must be assessed independently.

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

## Runtime bottleneck triage: RX 7800 XT

The first uncapped Series S session had a 2,097,152-view host heap and all 86 available uncapped shader replacements accepted. The old portable title-slot overrun warning was absent. Keep that layout fixed while testing other variables.

### Host RAM / pipeline working-set A/B

The current run queued 94,229 cached pipelines with `pipeline_hold=all`, while the previous-draw list contained 5,575 graphics pipelines. The pipeline source documents that a roughly 95,000-pipeline all-hold run retained about 11.7 GB of host resident memory in pipeline objects. Test `pipeline_hold=drawn` with `pipeline_wait=full` unchanged. This keeps previously drawn graphics pipelines and previously dispatched compute pipelines in the first lane, then builds the rest beside gameplay on two lower-priority background workers by default. Record process private resident memory, total system RAM use, remaining pipeline count, first-use hitches, and any visual/stability issue. The expected benefit is a smaller resident pipeline working set; the exact saving must be measured.

### GPU-cost A/B order

After the memory test is stable, keep the scene and all other settings constant and compare:

1. FSR Balanced versus FSR Performance. Capture the actual render resolution reported by the overlay and compare **title FPS**, not generated FPS.
2. Ray tracing on versus off. Keep the selected FSR mode fixed.
3. XeSS frame generation 2× versus off. This distinguishes the cost of generated-frame processing from the title's own render rate.

Do not change multiple settings in the same run. Keep a visual-quality note for each result.

### Telemetry interpretation

The F9 `GPU busy` value comes from host-queue idle accounting (`card_clock_line` in `crates/larp-gpu/src/host.rs`). It is useful for seeing whether submitted work leaves the host queues idle, but it is not a per-engine GPU utilization counter. Pair it with AMD Adrenalin telemetry for actual GPU utilization, clocks, power, and temperature. The log's per-frame `GPU` submission-wait value is a fence-wait measurement, not a direct whole-frame GPU timestamp. Do not label either metric as precise GPU execution time.

## RX 7800 XT run: FSR Performance / XeSS FG 2x / drawn hold

The run used `pipeline_hold=drawn`, `pipeline_wait=full`, `view_heap=uncapped`, and `compile_threads=max`. It retained 5,472 prior graphics pipelines and 1,498 prior dispatched compute pipelines; the 6,970 first-lane entries were made in about 10.4 s and 42,116 additional entries completed in the background in 38 s. No steady-state draws were reported dropped for missing pipelines.

The FSR menu change to Performance took effect at 21:32:00Z, with an FSR context render size of 1920x1088 for 3840x2160 output. Later steady-state logs show 27.5–29.5 title FPS (34–36 ms/frame); XeSS FG showed roughly 27–29 presents/s and 55–58 pictures/s. The F9 100% GPU value is host-queue occupancy, not hardware engine utilization. The Present path measured around 22–28 ms; XeLL's separate sleep wait was 0.0 ms/present.

Process private resident memory plateaued around 10.1–10.3 GB for the later minutes, compared with about 14.7 GB in the earlier all-pipeline run. No device removal or panic was recorded. Diagnostics reported stale CPU reads where title memory overlaps taken GPU-owned buffers at the frame immediately following the FSR mode change; later present intervals returned to roughly 34–37 ms median. Keep the mode-change hitch separate from steady-state measurements.

### Next A/B: isolate XeSS FG presentation overhead

Keep the scene, FSR Performance mode, ray tracing, `pipeline_hold=drawn`, and uncapped view heap fixed. Change only `xess_fg=2` to `xess_fg=off` for one relaunch. Compare title FPS and Present-call timings; do not count generated FPS when FG is off. Use AMD Adrenalin telemetry for hardware GPU utilization, clocks, and power. Restore 2x after the test unless results show a repeatable gain that justifies the trade-off.

## Present-path A/B: Intel XeSS vs plain swap chain vs AMD FSR

The current run has `xess_fg=2` and `fg_proxy=on`. In `host.rs`, `xefg::swap_chain` is attempted first; when it succeeds, `fsrfg::wrap` is skipped. Thus the active swap-chain proxy is Intel's, and the AMD proxy option does not take effect in this run.

The logs show about 27–29 XeSS presents/s and 55–58 images/s at 2x. In the steady-state window, the host's bracket around `Present` plus XeSS pre/post hooks is about 27–28 ms, while XeLL's separately measured sleep wait is 0.0 ms/present. Prior to active generation, plain presents were sub-millisecond. This correlation makes the XeSS proxy path a strong suspect for the ~29 title-FPS cadence, but is not yet a proven cause. The reported host submission wait is not a GPU timestamp; F9 queue occupancy is not hardware engine utilization.

### Run A: plain chain (next test)

Set `xess_fg=off` and `fg_proxy=off`; keep the title's F10 `frame_generation=off`. Leave all other options and graphics settings unchanged. Compare at the same scene after the mode change has settled. Capture title FPS, frame-time lows, Present-call time, and AMD Adrenalin telemetry.

### Run B: AMD FSR frame-generation proxy (separate follow-up)

Only after the plain-chain run, test `xess_fg=off`, `fg_proxy=on`, and explicitly select FSR frame generation in F10. This exercises AMD's proxy route; it is not the same as the plain-chain test. Never treat generated FPS as title render FPS.

## Fidelity-first performance capture (RX 7800 XT)

Keep the user's preferred feature set enabled during optimization: XeSS frame generation 2x and ray tracing stay on. Do not use disabling either as the default FPS experiment. Current preferred test scene uses Series S, uncapped descriptor heap, `pipeline_hold=drawn`, FSR 4.1.2 Performance, 3840x2160 output and a reported 1920x1088 render size. The prior Balanced run used about 2224x1248, which is the higher-quality target to recover.

The title texture-detail setting was one level down. The F9 capture showed approximately 11.3 GB dedicated VRAM against a 12.6 GB reported budget, so do not restore full streamed texture detail blindly; check the budget and shared-memory growth first.

### GPU shader timing

The runtime has built-in nonblocking per-pipeline/program GPU timestamp collection via `LARP_CARD_TIMES=1` (`crates/larp-gpu/src/cardzones.rs`). It summarizes GPU milliseconds per frame for the heaviest work on the graphics and compute queues and draw time by final-stage shader. The launcher clears inherited `LARP_*` variables, so a launcher `gpu_card_times=on|off` option is required to expose it reliably.

1. Keep XeSS 2x, RT on, FSR Performance, uncapped heap and drawn pipeline hold unchanged.
2. Enable card timings for one 60–90 second repeatable route. Capture logs and F9. Expect timestamp instrumentation overhead; do not use this run as an FPS benchmark.
3. Use the heaviest shader/program report to identify what to optimize. Map reported hash/stage to replacement source or translated pipeline.
4. Disable card timings and test one measured optimization at a time.
5. Once GPU cost has decreased, test FSR Balanced (or an evidence-based intermediate scale) and compare picture detail, title FPS, frame-time lows and VRAM budget. Restore full texture detail only with measured headroom.

F9's GPU-busy figure is host-queue occupancy, not hardware engine utilization. Add AMD Adrenalin GPU utilization, clock, power and temperature telemetry to each unprofiled benchmark.

## First shader-level GPU hotspot capture

The latest run used `gpu_card_times=on`, XeSS frame generation 2x, FSR Performance, ray tracing on, drawn pipeline hold, and the uncapped view heap. Settled 5-second windows show 28.2–29.5 rendered FPS (33.9–35.5 ms/frame); XeSS reports 28–29.5 title presents/s and 56–59 images/s. Process private resident memory plateaus around 10.2 GB.

In settled reports, timestamped graphics-queue work is around 28.2–29.2 ms/frame. The single heaviest shader is the draw group vertex `e732a8b4bea4c0dd` + pixel `456f02b52910aabc`, with the pixel shader taking 4.63–4.81 ms/frame. The next distinct items include compute `39f0e9aeb156a61c` (~1.68–1.70 ms/frame), compute `2dc364df5d3278b8` (~0.60 ms/frame), other ~0.5 ms programs, and ray-tracing structure builds (~0.52 ms/frame). The report also shows ~5.7–5.9 ms/frame between lists, mainly time a sent submission was not yet begun (~4.8–4.9 ms/frame). The host's separate 9.3–9.8 ms "on the GPU" field is a submission-thread wait measurement, not a GPU timestamp. Keep those meanings separate.

The Present call is still ~22–23 ms, but XeLL wait remains zero and XeSS is preferred for smoothness: do not switch frame generation. The shader hash is also the first 16 digits of the original container's BLAKE3, so dump just that shader using `shader_save_hashes=456f02b52910aabc` and inspect the `.cdxil` plus translated `.dxil` before altering HLSL or adding a replacement.

## Batch test: screen-probe activation + radiance-probe GI + fidelity profile

The build now has two independent screen-space GI optimizations: AMD descriptor-join widening for `39f0e9aeb156a61c` (enabled by `amd_widen=default`) and a full replacement for `2dc364df5d3278b8` (enabled by `radiance_gi=experimental`). The latter consolidates repeated reservoir, L2 SH and specular-probe work. It is not a pass skip. The user's earlier RX 7800 XT capture measured it at about 0.60 ms/frame; VODKA's separate upstream capture reports 0.278 ms average / 0.482 ms maximum, not a result to project onto this card.

The next test profile also raises FSR render scale from Performance (0.50 per side) to Balanced (0.58 per side) and applies 0.2 FSR sharpening. At 3840x2160, Balanced is approximately 2224x1248 after 16-pixel alignment versus 1920x1088 at Performance. This increases internal pixel work by roughly one third, trading some GPU headroom for better reconstruction detail. Keep RT on and XeSS 2x unchanged.

Test the combined milestone once the shader cache/pipelines settle. Inspect dark interiors, indirect-light bounce, lit/unlit transitions, vegetation/cloth, glossy reflections, DoF focus and edge stability. The launch options retain independent rollback switches: `radiance_gi=off`, `dof_composite=off`, and `amd_widen=off`. Since the image scale is also changed, the run tests the fidelity-first batch as a whole; use a later same-route card-timing capture to attribute per-shader cost changes. Do not claim net FPS improvement from unrelated scenes or generated FPS.

## AMD screen-probe descriptor widening A/B

The next target is compute program `39f0e9aeb156a61c` (`CS_ScreenProbes_ActivateRays`), profiled at about 1.68–1.70 ms/frame on the earlier RX 7800 XT capture. It is part of screen-space GI probe ray activation and must not be removed or skipped.

The AMD-only translator change widens per-lane branches around descriptor joins for this exact hash by default, avoiding the per-lane descriptor waterfall path. The upstream RX 7700 XT report measured 1.2 ms to 0.74 ms/frame (two runs each); it is a lead, not a promised result on the RX 7800 XT. Other hashes remain on the current AMD-safe path because widening has caused compiler crashes or excessive VGPR use elsewhere.

Use `amd_widen=default` for the one-shader experiment; `amd_widen=off` rolls it back. The checked-in translation manifest does not yet verify this translator revision, so the first launch after the update may rebuild the shader translation cache. Subsequent changes to the allowlist are keyed per program. Keep the DoF test, heap layout, XeSS, FSR, RT and pipeline options unchanged for the first A/B. Verify indirect lighting in dark interiors, transitions between lit/unlit regions, probe updates while moving, and image stability. Compare repeated same-route unprofiled captures; do not attribute a frame-rate change to this one shader unless the target's GPU timestamp also falls.

## Opt-in DoF composite replacement A/B

The hottest profiled pixel shader `456f02b52910aabc` is `PS_CompositeIndirectDrawBlend` (DoF bicubic B-spline composite), paired with vertex `e732a8b4bea4c0dd`. Its settled GPU timestamp was ~4.63–4.85 ms/frame.

An experimental HLSL port from `skuza-oss/vodka` commit `8c65543e1b02bdb7c3c84e28a6f285f5685c7121` adds early alpha-zero discards, a near-field CoC fast path, vectorized CBV loads and simplified B-spline offsets. It is GPL-3.0-or-later. Upstream VODKA is documented as NVIDIA-only; therefore LARP-NOVA exposes it only with `dof_composite=experimental`, with the default `off`. Both portable and uncapped descriptor-layout DXIL are compiled by the normal build pipeline. The loader gates it to this exact pixel hash only.

Test on the RX 7800 XT with XeSS 2x and RT still on, FSR Performance, uncapped heap and drawn pipeline hold. First establish visual correctness (focus transitions, near/far bokeh, transparent edges, moving camera). Then compare an unprofiled same-route run to the translated baseline. If artifacts occur, switch the option off. Do not attribute an FPS change to the shader without comparable repeated captures.


## Combined milestone batch: RX 7800 XT

The batch intentionally combines independent, hash-scoped GPU optimizations and host memory/streaming changes so the user can run one longer acceptance session:

- `amd_widen=default`: AMD descriptor-join widening only for screen-probe ray activation compute shader `39f0e9aeb156a61c`.
- `radiance_gi=experimental`: replacement for screen-space radiance-probe gather `2dc364df5d3278b8`. The dispatch remains active; only its implementation changes.
- `dof_composite=experimental`: retain the previously visually clean DoF composite replacement `456f02b52910aabc`.
- `tex_ahead=on`: prepare streamed mip host resources on a worker as soon as the mip change opens, before the later upload submission needs them.
- `kept_mips_mb=256`: cap reusable retained mip copies; use `off` to remove the cap.
- `tex_block_mb=16`: 16 MiB texture heaps; use 64 to compare with the previous allocator block size.
- F10 fidelity step: FSR Balanced, sharpening 0.2, output 3840x2160; retain XeSS 2x, RT on and game TAA.

### One-session acceptance route

1. Install the package once and let the translator/shader cache and pipeline warm-up finish. The AMD split-join source revision changes the translator key; a one-time translation rebuild is expected. Do not score the first compilation session.
2. Use the same route/area as the old profiler capture for 5–10 minutes, including a dark interior, a sunlit street, vegetation/cloth and a driving/streaming segment. Avoid changing settings during that route.
3. Inspect DoF focus transitions, bokeh, GI bounce and occlusion, reflections, edge stability, distant texture detail, texture pop-in and lighting transitions. Any shader interface mismatch must log a fallback to translated code rather than silently replacing a different program.
4. Compare rendered/title FPS and frame-time percentiles (not generated FPS alone), GPU time for the two GI hashes if a diagnostic capture is made, dedicated VRAM against DXGI budget, shared memory, and long frames during streaming. Use profiler off for the steady-state performance run; enable `gpu_card_times=on` only for one 60–90 second diagnostic segment, then turn it off.
5. Keep the batch only if the image remains clean, memory pressure/streaming improves, and repeatable same-route GPU/frame-time data does not show a material regression. The upstream RX 7700 XT results are only leads, not predicted RX 7800 XT gains.

If the total performance cost of Balanced is too high, the first visual-quality dial to compare later is FSR Performance with sharpening 0.2, keeping the shader and memory changes fixed. Do not lower texture-detail settings or disable ray tracing as part of this batch.

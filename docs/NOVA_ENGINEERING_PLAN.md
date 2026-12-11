# LARP-NOVA Engineering Plan

## Target hardware and validation target

- GPU: AMD Radeon RX 7800 XT, 16 GB VRAM
- CPU: AMD Ryzen 7 7800X3D
- System memory: 32 GB DDR5
- Driver / OS: user reports latest AMD Adrenalin driver and latest Windows release
- Current launch profile: Series S command script
- Comparison profile: Series X command script
- Primary goal: improve rendering fidelity, frame rate / frame pacing, and stability without regressing compatibility.

The game environment and its compatibility status must be validated independently. No claim of GTA 6 compatibility, benchmark improvement, or game-specific optimization is made by this source audit.

## Baseline-preservation rules

1. Keep `main` unchanged; development takes place on `dev/nova-gta6-baseline`.
2. Preserve the existing Series S and Series X launch paths until measured A/B testing demonstrates a safe replacement.
3. Do not increase render resolution, texture residency, ray-tracing workload, or frame-generation complexity by default without a measured VRAM / GPU-time budget.
4. Every performance change must have a reproducible before/after test and a rollback path.
5. Keep compatibility fixes separate from optional fidelity enhancements.

## Source audit: confirmed architecture

### Upscaling and sharpening

- `crates/larp-gpu/src/dlss.rs` intercepts the title's FidelityFX upscaler API and selects a host upscaler; the source documents an off switch via `LARP_UPSCALER=off`.
- `crates/larp-gpu/src/fsr.rs` adapts the title's FidelityFX calls to AMD's runtime and selects the newest supported FSR path (FSR 4 where supported, otherwise FSR 3.1).
- `crates/larp-gpu/src/sharpen.rs` provides a sharpening pass for DLSS output and uses FSR's own RCAS path for FSR. Sharpening is documented as off by default; the title's own upscaler path is not sharpened by this module.

Audit questions:
- Verify the actual selected upscaler, render scale, and sharpening strength at runtime on the target AMD system.
- Measure image stability, ghosting, disocclusion behavior, fine-detail retention, and GPU cost before changing defaults.
- Confirm whether any additional reconstruction path can be integrated without breaking the title's expected motion-vector / jitter / exposure semantics.

### GPU memory

- `crates/larp-gpu/src/cardmem.rs` maintains a whole-card budget and aims below the reported system budget. Its documentation warns that oversubscription can spill allocations into system memory and cause severe frame-time spikes or device removal.
- The module classifies resource pools and has distinct handling for resources considered required versus reclaimable.

Audit questions:
- Measure peak dedicated VRAM, budget headroom, shared-memory use, eviction frequency, and allocation stalls on the 16 GB RX 7800 XT.
- Review texture residency and upload pressure before raising any memory cap.
- Keep a safety margin; do not equate physical VRAM capacity with the process's currently available DXGI budget.

### Submission, queues, and synchronization

- `crates/larp-gpu/src/queue.rs` implements host command-queue behavior and synchronization.
- `crates/larp-gpu/src/submitzones.rs` exposes Tracy zones around submission stages, including planning, waits, execution, queue/join, present, and frame waits.

Audit questions:
- Capture Tracy traces and separate CPU submission time, synchronization waits, GPU execution time, and present pacing.
- Inspect waits and queue serialization for avoidable stalls before attempting concurrency changes.
- Avoid removing waits or changing fence semantics without proving resource lifetime and ordering correctness.

### Ray tracing

- `crates/larp-gpu/src/rt.rs` translates title ray-tracing acceleration-structure operations into host D3D12 work, including prebuild sizing and build/copy operations.

Audit questions:
- Establish ray-tracing workload cost and memory use on the target GPU.
- Check whether acceleration-structure build/update frequency, scratch allocation, or synchronization is a measurable bottleneck.
- Do not reduce ray-tracing quality or disable features as a default optimization.

## Initial work order

1. Establish reproducible Series S and Series X baselines with identical game scene, resolution, upscaler, frame-generation state, and driver settings.
2. Capture frame-time percentiles (average, 1% low, 0.1% low), GPU busy time, CPU frame time, VRAM budget/use, shared-memory use, and Tracy submission trace.
3. Audit upscaler selection, render-scale handling, sharpening, and frame-generation pacing.
4. Audit card-memory budgeting, upload paths, and eviction behavior.
5. Audit queue waits, barriers, resource lifetimes, and ray-tracing work.
6. Implement one isolated change at a time; build, run tests, and compare against the baseline before retaining it.

## Required test record

For each run, record:
- commit / branch and build profile
- launch script (Series S or Series X)
- game build identifier and exact test scene / route
- output resolution and render scale
- upscaler, sharpening, and frame-generation settings
- driver version and Windows build
- average FPS, 1% low, 0.1% low, frame-time graph
- GPU utilization / busy time, clocks, power, temperature
- dedicated VRAM use and DXGI budget; shared GPU memory
- crashes, device-removed reason, visual artifacts, and stutter observations

## Implementation progress

The following source changes are now on the development branch; they are not yet runtime-validated on the target PC:

- The breakable-glass AMD workaround is narrowed to RX 9000 device IDs. RX 7000 cards such as the RX 7800 XT retain the prepass by default.
- FSR descriptor-chain construction order was corrected, and pre-existing Rust warning failures in the Windows release build were fixed rather than disabling `-D warnings`.
- AMD pipeline worker overrides above the conservative default of 8 now produce a warning. Explicit overrides remain available.
- Frame-pacing logs now include presents-ahead and per-frame queue/clock accounting at info level.
- The descriptor heap now reports the exact number of title descriptors that fall past the portable host layout.
- Portable 1,000,000-slot and experimental 2^21-slot replacement-shader variants are generated. The wide variant is selected only after its host heap probe succeeds; missing variants fall back to translated shaders.
- Replacement-shader lookup now includes Cargo's `target/shader-replace` output and the release-package root.
- A repeatable runtime benchmark protocol documents cold/warm runs, frame generation versus base FPS, and A/B acceptance criteria.

The complete Windows x64 release build, descriptor-layout test, replacement-folder tests, payload packaging, and artifact upload all passed in [GitHub Actions run 48864403034](https://github.com/rejdarichard-coder/larp-NOVA/actions/runs/48864403034). The uploaded test payload includes both replacement-shader layouts. This verifies the build and packaging path only; no on-hardware performance gain or visual correctness of the uncapped layout is claimed yet.

## Current status

This remains a source-based engineering effort until the latest code passes Windows CI and is tested on the RX 7800 XT. Keep the portable descriptor layout as the default. The 2^21-slot layout is an opt-in experiment: verify that more title descriptors are represented and check lighting, ray-traced shadows, geometry, texture residency, memory use, device stability, and frame pacing before considering any default change.

## First RX 7800 XT runtime findings (2026-12-11)

The first user-run uncapped-layout session provides the first on-hardware validation for the descriptor work and identifies a separate RAM issue. These results are observational, not a controlled FPS comparison.

- The host selected the RX 7800 XT (16,176 MB reported by D3D12) and allocated the requested 2,097,152-view heap.
- The replacement folder reported 86 usable variants, all 86 with uncapped variants, and zero refused replacements. The former portable-layout warning about 1,245,184 title slots extending past the 606,782 title limit did not recur. This validates descriptor coverage for this run; it is not an FPS result.
- The screenshot showed about 24 base FPS / 47 generated presentations, FSR 4 Balanced at 3840×2160 output, XeSS frame generation 2×, and ray tracing enabled. Later runtime log lines were around 22–23 title FPS. Generated presentation rate must not be reported as the game's rendered FPS.
- The F9 GPU-busy field is derived from host-queue idle accounting in `host.rs`; it indicates the host queues had work through essentially the full frame, not per-engine hardware utilization. Use Adrenalin telemetry for GPU engine utilization, clocks, power, and temperature.
- The F9 display showed system RAM around 29.6/32 GB. The runtime's memory report showed roughly 14.7–15.0 GB of private resident process memory late in the run. These are separate operating-system/process measurements, not values to add together. The VRAM screenshot was approximately 12.1 GB used against a 13.3 GB reported budget, with the layer's target still above current use; do not lower texture residency or alter the card budget without evidence of budget overshoot.
- The startup log queued 94,229 previously cached pipelines under `pipeline_hold=all`; the previous-draw list contained 5,575 graphics pipelines. The source documents a prior run in which holding roughly 95,000 pipeline objects retained about 11.7 GB of host resident memory. This makes the all-pipeline hold the strongest actionable explanation for the present RAM pressure, rather than evidence of a general allocator leak.

### Immediate RAM experiment

Use `pipeline_hold=drawn`, preserving `pipeline_wait=full`, `view_heap=uncapped`, the current upscaler, ray tracing, and frame-generation settings. The source keeps the previously drawn graphics pipelines (at most 6,000) and previously dispatched compute pipelines in the first lane; the rest is built after the title is released by two lower-priority background workers by default. The user's recorded 5,575-entry drawn list is above the 200-entry minimum for this mode. A first-use hitch is possible when an unlisted pipeline is needed; `pipeline_wait=full` waits for it rather than skipping the draw. This is a profile-level RAM experiment, not a source-code optimization or a guaranteed 11.7 GB saving.

### Runtime GPU tuning order

After the RAM profile is measured, test one variable at a time in the same scene: (1) FSR Balanced versus Performance, (2) ray tracing on versus off, then (3) XeSS frame generation on versus off. Record title FPS separately from generated presentation FPS, frame-time lows, actual render resolution, DXGI budget/use, shared memory, and Adrenalin's hardware telemetry. No FPS gain is claimed until repeatable A/B runs support it.

## RX 7800 XT runtime run: FSR Performance + drawn pipeline hold (2026-12-11)

User-provided `play.log.err`, `play.log`, `system.log`, and F9 capture validate the first memory-policy A/B and provide the next frame-pacing question.

- Effective options: `pipeline_hold=drawn`, `pipeline_wait=full`, `view_heap=uncapped`, `compile_threads=max`, `xess_fg=2`; Series S. Host heap: 2,097,152 views. Replacement folder: 86 usable, 86 uncapped variants, zero refused. The previous portable title-slot overrun warning remains absent.
- Drawn cache: 5,472 prior graphics pipelines and 1,498 prior dispatched compute pipelines. The first lane made 6,970 pipelines in 10.397 s; the other 42,116 were completed in the background in 38 s using two workers. Steady-state reports showed no draws dropped for missing pipelines.
- Pipeline startup used 16 workers and emitted the existing AMD conservative-cap warning (recommended 8). The user has explicitly prioritized runtime performance over shader-compilation speed; do not change this during the current FPS A/B.
- FSR was changed from Balanced to Performance at 21:32:00Z; the new context reports a 0.5 scale and 1920x1088 render size for 3840x2160 output. Later steady-state reports from 21:32:29–21:33:15 show 27.5–29.5 title FPS (roughly 34–36 ms/frame), with per-frame preparation around 1.3–1.7 ms and host submission-wait measurements mostly 3.6–10.1 ms. XeSS FG reports about 27–29 native presents/s and 55–58 displayed pictures/s. The F9 snapshot showed 30/60 FPS.
- The F9 GPU 100% value is LARP's host-queue occupancy derived from card-clock idle accounting, not a per-engine hardware-utilization sample. Collect Adrenalin GPU utilization/clock/power telemetry before assigning the remaining limit to GPU shader throughput.
- The `Present` call measurement is about 22–28 ms in the latter part of the run; XeLL's own wait is reported as 0.0 ms/present. The time includes the Intel XeSS FG proxy swap chain path and needs an A/B with `xess_fg=off` to isolate its contribution. Do not infer a hard 30 FPS cap yet.
- Process private resident memory rose during initial loading, then plateaued around 10.1–10.3 GB from 21:27 to 21:33. The F9 capture showed about 10.0 GB process resident and 25.5/32 GB total system RAM use. Compared with the prior all-pipeline run's roughly 14.7 GB process resident / 29.6 GB total RAM, this is an observed reduction of about 4.5 GB process memory and 4.1 GB system use; it is not yet a controlled isolated benchmark.
- The session has no device-removed report, fatal error, or panic. A burst of diagnostics errors (window/CPU reads overlapping buffers currently owned by the GPU) is clustered at frame 11985 immediately after the FSR mode change. The diagnostics source describes these as stale title-memory reads, whose copied bytes can differ from the GPU's buffer contents; it also notes this can occur at an upscaler level change. Treat this as a correctness/stability issue to investigate, not as a crash or as proof of a persistent frame-time bottleneck. The 1%/0.1% lows in the screenshot were collected while this mode-change event was still inside the overlay's rolling window; later logs are materially steadier.

### Next isolated FPS test

Keep FSR Performance, ray tracing, the uncapped heap, and drawn pipeline hold unchanged. Temporarily set `xess_fg=off` for one relaunch. Compare title FPS, frame time, Present-call duration, and Adrenalin telemetry against the current 2× XeSS FG run. This determines whether the XeSS FG swap-chain/pacing path is materially contributing to the ~28–30 title-FPS result. Restore `xess_fg=2` after the test unless the data demonstrates a better option.

## XeSS swap-chain timing finding (2026-12-11)

A source/log correlation narrows the next FPS A/B:

- The current system report has `xess_fg=2` and `fg_proxy=on`. `xess_fg` is separately controlled by the launcher, not by the game's `frame_generation` setting (which was reported off at startup in the game settings file).
- `host.rs` calls `xefg::swap_chain` first. If Intel returns a proxy swap chain, the AMD `fsrfg::wrap` branch is skipped. Therefore `fg_proxy=on` is not the active swap-chain path in the current XeSS run.
- With XeSS active, the logs show about 27–29 XeSS presents/s and 55–58 pictures/s at 2x. The host's measured Present bracket rises to about 27–28 ms in the same steady-state window, while XeLL's separately measured sleep wait is 0.0 ms/present. Before generation's tagged-input path became active, plain present calls were below 1 ms.
- The host's logged `ms on the GPU` is the time the submission thread waited for its submitted work to finish; it is not a direct GPU timestamp. The F9 GPU 100% value is queue occupancy, not per-engine hardware utilization. Obtain AMD Adrenalin engine telemetry to identify actual GPU activity.

### Required clean A/B

For a plain swap-chain comparison, change only the two frame-generation proxy options in `options.ini`:
`xess_fg=off` and `fg_proxy=off`. Keep `frame_generation=off` in the title's F10 settings; it was off at the start of the previous run. Do not change FSR Performance, ray tracing, resolution, heap mode, pipeline hold, or compiler threads. Compare the title FPS, Present-call time, 1% lows, and Adrenalin GPU utilization/clocks/power against the current run.

After the no-generation run, test AMD FSR generation separately with `xess_fg=off`, `fg_proxy=on`, and FSR generation explicitly selected in F10. This is a different comparison: AMD's proxy chain is the active alternative, not an equivalent XeSS off state. Do not enable both proxy paths in one run.

## User-prioritized fidelity/performance target (2026-12-11)

The target is **not** to maximize an FPS counter by disabling features the user prefers. Keep Intel XeSS frame generation 2x enabled and ray tracing enabled. The user reports ray tracing costs only around 1–3 rendered frames and prefers XeSS's smoother presentation to AMD frame generation. Do not make XeSS-off, ray-tracing-off or FSR-frame-generation substitutions the default optimization path.

Current image-quality/performance compromise:
- FSR 4.1.2 Performance at 3840x2160 output, with an observed title render size of 1920x1088 (approximately 0.5 scale).
- The prior Balanced run rendered at about 2224x1248 (approximately 0.58 scale) but sustained fewer title frames in the sampled screenshots.
- Game texture detail was set one level below the title's choice in the previous run.
- The current F9 card-memory figures were about 11.3 GB used against a 12.6 GB reported budget, so raising streamed texture detail without memory telemetry could oversubscribe the budget.

The intended quality target is to improve the GPU execution cost enough to reclaim a higher internal FSR render scale (Balanced or an evidence-based intermediate scale), while preserving XeSS 2x, ray tracing, and stable texture residency. Restore the title's normal streamed texture detail only when the measured VRAM budget has adequate headroom. Do not tune render scale, texture streaming, ray tracing and frame generation in the same experiment.

### Shader-level GPU timing

The runtime already has nonblocking GPU timestamp accounting by pipeline/program under `LARP_CARD_TIMES=1` (`crates/larp-gpu/src/cardzones.rs`). It reports the heaviest graphics/compute work and draw time by pixel/last-stage shader after a short capture. This is more actionable than F9's host-queue occupancy, which is not a hardware GPU-engine utilization counter. Add a launcher-owned `gpu_card_times=on|off` option because the launcher clears inherited `LARP_*` variables. Use it only for a 60–90 second diagnostic run; its timestamp queries add overhead, so never compare its FPS with an unprofiled run.

Optimization order:
1. Profile the current preferred configuration (XeSS 2x, RT on, FSR Performance, uncapped heap, drawn pipeline hold) and identify the heaviest GPU shader/program groups.
2. Optimize the measured high-cost shader(s) or host pass(s), one change at a time, preserving visual correctness.
3. Re-run the same scene with profiler off; measure title FPS, frame-time lows, Adrenalin engine telemetry and DXGI budget.
4. Move FSR render scale upward toward Balanced and test higher texture detail only after the GPU optimizations hold.

## GPU shader profile findings and targeted dump (2026-12-11)

The first `gpu_card_times=on` capture successfully identified a stable graphics hotspot.

- In settled 5-second windows, the title runs about 28.2–29.5 rendered FPS, with 33.9–35.5 ms/frame. XeSS 2x is active at about 28–29.5 title presents/s and 56–59 displayed pictures/s. The worst earlier overlay lows include startup/transition time; settled present intervals are mostly mid-30 ms, with a single observed longer interval in one window.
- Graphics-queue timestamped work is about 28.2–29.2 ms per frame in settled windows. The compute queue is reported as 0 ms in these summaries (this is the logger's separate host compute queue, not proof no compute shaders run; compute shader programs are reported inside the measured graphics queue).
- The largest shader group is vertex `e732a8b4bea4c0dd` + pixel `456f02b52910aabc`, around 4.63–4.81 ms/frame, with the pixel program alone at the same amount in the last-stage ranking. Next distinct workloads include compute `39f0e9aeb156a61c` (~1.68–1.70 ms/frame), compute `2dc364df5d3278b8` (~0.60 ms/frame), several ~0.5 ms draw/compute groups, and the layer's ray-tracing structure builds (~0.52 ms/frame). The top pixel shader is therefore the first concrete shader optimization target; do not assume it is itself a ray-tracing cost.
- The timing report shows about 5.65–5.85 ms/frame of between-list gaps, mostly a submission sent but not begun (roughly 4.8–4.9 ms/frame). The separate frame summary says 1.2–1.3 ms/frame preparing, and 9.3–9.8 ms in the submission-thread GPU wait field; neither should be confused with the timestamped per-program GPU work.
- The host Present call remains around 22–23 ms in settled windows and XeLL's own wait is zero. Keep XeSS enabled; Present duration alone is not evidence to change the user's preferred frame generator.
- Process private resident memory plateaus around 10.2 GB. The F9 capture reports 11.5 GB VRAM use against a 12.4 GB system budget; retain conservative streamed texture detail until a quality/residency change is measured.
- The run selected the uncapped descriptor heap, loaded all 86 available uncapped replacements, and refused zero replacements. There is one pre-existing warning about a zero-count unordered buffer view left null; the rpcrt4 host-policy refusal and AMD 16-worker conservative-cap warning are unrelated to the dominant shader timing.

### Exact shader capture

The profiler hash is the first 16 hexadecimal digits of the BLAKE3 of the title's original shader container, the same hash used by `LARP_SHADER_SAVE`. `crates/larp-gpu/src/pipeline.rs` now allows `LARP_SHADER_SAVE_HASHES` to filter the existing `LARP_SHADER_SAVE` directory to selected hashes. For this session, capture only pixel shader `456f02b52910aabc` (and its translated DXIL) to avoid dumping every title shader. Then inspect the original container, translated bindings and instruction profile before writing any replacement.

## Screen-space radiance-probe GI sampling experiment (2026-12-11)

The earlier RX 7800 XT GPU timestamp capture measured compute shader `2dc364df5d3278b8` (screen-space radiance-probe GI sampling) at about 0.60 ms/frame. This pass contributes diffuse irradiance, bent-normal/occlusion filtering, sky fallback and octahedral specular-probe sampling; it is not safe to skip or remove.

NOVA now carries an opt-in HLSL implementation adapted from `skuza-oss/vodka` commit `8c65543e1b02bdb7c3c84e28a6f285f5685c7121` (GPL-3.0-or-later). It collapses duplicated probe-grid reservoir loops, L2 spherical-harmonic evaluation and specular-atlas sampling into shared loops, hoists invariant terms and consolidates descriptor/buffer loads. Upstream VODKA reports 0.278 ms average / 0.482 ms maximum over its own 18/24 capture windows; that is not an RX 7800 XT result or a promised reduction against NOVA's capture.

The replacement is gated to exact compute hash `2dc364df5d3278b8` by `LARP_RADIANCE_GI=1`, exposed as `radiance_gi=experimental`. It is off by default and independent of the existing DoF and AMD screen-probe widening gates. The normal DXC build emits both portable and uncapped descriptor variants; the loader checks the replacement's resource bindings and falls back to the translated shader if the interface does not match. Provenance and GPL terms are noted in the shader header.

## AMD screen-probe descriptor widening experiment (2026-12-11)

The next profiled target is compute shader `39f0e9aeb156a61c` (`CS_ScreenProbes_ActivateRays`), a screen-space GI/probe-ray activation pass. The user's earlier RX 7800 XT profile attributed about 1.68–1.70 ms/frame to this program. Do not omit the dispatch: downstream probe work depends on the selected rays.

A narrow AMD translator experiment ports the descriptor-join widening approach documented in `missionaryj/lisan-al-gaib` at commit `7e02c9be7cfff353379d834f52ba4df236e06a0b`. On the upstream RX 7700 XT, the same hash was reported at 1.2 ms/frame in the baseline and 0.74 ms/frame widened (two runs each); those numbers are not an RX 7800 XT prediction. The allowlist is exactly this one compute hash by default. Other shaders retain the existing AMD-safe non-uniform descriptor path because widening has caused AMD compiler faults and increased register use in other programs.

`LARP_AMD_WIDEN` accepts `default` (the one-hash allowlist), `off`, `all`, or explicit comma-separated 16-digit hashes. The translation cache stores this selection in a per-program key bit alongside the learned crash-list bit, so subsequent changes to the allowlist do not invalidate unrelated shaders. The translator's AMD split-join revision is bumped for correctness. Because the checked-in translation manifest does not yet verify this new source revision, the first build after installing it may rebuild the existing shader translation cache; that is a one-time translator update, separate from the per-program allowlist key. The launcher option is `amd_widen=default`; `amd_widen=off` is the immediate rollback. It is not added to the global translator-switch list.

Validation on the RX 7800 XT: keep the existing DoF replacement, uncapped descriptor heap, XeSS 2x, RT, FSR Performance and pipeline settings unchanged; verify screen-space GI in dark and lit areas, probe updates when moving, and image stability. Compare the same route with an unprofiled capture after one warm-up pass. Keep the change only if it loads without compiler/runtime issues and improves the measured target; do not infer a gain from the upstream RX 7700 XT results.

## DoF composite shader experiment (2026-12-11)

The profiled pixel program `456f02b52910aabc` is `PS_CompositeIndirectDrawBlend`, the depth-of-field bicubic B-spline composite, paired with `e732a8b4bea4c0dd` (`VS_TileGridDefaultPass`). The user supplied original Xbox DXIL container and translated host DXIL; both are preserved outside the repository for reference.

An opt-in HLSL implementation was ported from `skuza-oss/vodka` commit `8c65543e1b02bdb7c3c84e28a6f285f5685c7121` (GPL-3.0-or-later). It is deliberately not default because that upstream release documents NVIDIA-only testing; this LARP-NOVA test must validate on the user's RX 7800 XT. The shader adds:
- an early discard when the sampled CoC bias mathematically forces alpha to zero, skipping DoF buffer / depth loads, CoC math, bokeh taps, and a blend write;
- a near-field branch that derives alpha directly and avoids depth/physical-CoC work;
- discard of remaining alpha-zero pixels instead of a transparent blended write;
- vectorized constant-buffer loads and less redundant B-spline offset arithmetic.

`dof_composite=experimental` sets `LARP_DOF_COMPOSITE=1`; `shader_replace::apply` only permits this replacement for the exact pixel hash. The compiled portable and uncapped DXIL variants are both packaged, but the default is `off`. All other replacements and the existing translator remain unchanged.

Validation plan on RX 7800 XT:
1. Run the opt-in replacement with FSR Performance, XeSS 2x, RT on, uncapped heap, and drawn hold unchanged; check lighting, bokeh, edge transitions, transparent pixels and all scenes.
2. Capture an unprofiled run in the same route and compare title FPS, frametimes and DoF quality against the translated baseline. The profiler's ~4.6–4.85 ms shader cost is the target; do not claim a gain until hardware A/B proves it.
3. If any image artifact or crash appears, set `dof_composite=off` and relaunch. The shader is opt-in specifically because AMD behavior is not yet validated.


## Combined RX 7800 XT fidelity, GI and streaming batch (2026-12-11)

The next Windows milestone packages several independent changes together so the user can do one meaningful test session:

1. **Measured GPU work:** keep AMD descriptor-join widening scoped to compute shader `39f0e9aeb156a61c`; enable the opt-in radiance-probe GI replacement `2dc364df5d3278b8`; retain the cleanly tested DoF composite `456f02b52910aabc`. None of these passes is skipped.
2. **Image reconstruction:** move the FSR F10 mode from Performance to Balanced and set sharpening to 0.2 at the same 3840x2160 output. The prior Performance capture rendered at 1920x1088; Balanced is expected to render about 2224x1248 (roughly one-third more pixels), trading some GPU headroom for finer detail. Keep game TAA, XeSS 2x and ray tracing enabled.
3. **Streaming and VRAM:** create streamed mip host textures on a worker before the upload submission needs them (`LARP_TEX_AHEAD`, on by default); cap the retained mip cache at 256 MiB (`LARP_KEPT_MIPS_MB`, `off` disables the cap); and use 16 MiB pooled texture heaps instead of 64 MiB blocks (`LARP_TEX_BLOCK_MB`, supported range 4–256). The mip cache holds reusable copies; the cap does not change the source texture's mip quality, but revisiting areas can trigger more re-streaming. Ahead creation is paired with the cap to move resource creation away from the submitting thread.

The retained-mip cap and texture-heap block sizes are informed by an upstream RX 7700 XT trace, not an RX 7800 XT result. The upstream 256 MiB cap lowered average card use by about 0.75 GB in a 50-minute run, with a 0.9 ms longer median frame but fewer long frames. Upstream texture-ahead reduced the count of long frames in a short driving capture; the benefit on the user's title build and hardware must be measured. The 16 MiB heap block addresses free space stranded inside 64 MiB texture pools, not texture detail itself.

Keep the user's current uncapped view heap, drawn pipeline hold, full pipeline wait, 4K output, XeSS 2x and RT enabled. The options remain independently reversible: `amd_widen=off`, `radiance_gi=off`, `dof_composite=off`, `tex_ahead=off`, `kept_mips_mb=off`, and `tex_block_mb=64` (returns to the previous allocator block size). Do not change FSR mode, RT, XeSS or heap during the first run other than the stated Performance-to-Balanced fidelity step.

Native F16 was reviewed but is not included in this milestone: the upstream implementation depends on a host capability probe plus exact-half/rounding safeguards that are not present in this NOVA translator revision. Upstream bit-exact validation was on an RX 7700 XT, not this RX 7800 XT. Port it as a separate translator change after the combined batch is measured, rather than silently introducing an unverified change to every translated shader.


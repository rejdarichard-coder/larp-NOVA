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

## GPU work following 33c14b2

The RX 7800 XT screenshot shows 26 native and 51 displayed FPS at 39.1 ms
with RT, FSR Balanced (2224x1248 to 3840x2160) and XeSS 2x. It is one
observation. The 100% queue indicator does not identify a bottleneck.
The prior shader measurements used FSR Performance.

Two new switches in bin/nova.ps1 select compiled variants. Restart after
changing either. With both at '0' the previous replacement paths remain active.

- LARP_DOF_BATCH groups contiguous descriptor indices in the DoF composite.
  Compare near and far blur, transition edges and jitter in motion.
- LARP_GI_FAST stops the diffuse probe loop at the first unoccupied slot
  after a contribution. It preserves the no-contribution fallback. It also
  skips the second reflection atlas read at integral mip levels. Check
  water, glass, glossy surfaces and indoor lighting. Divergent branches
  may outweigh the saved reads, so compare frame times independently.

Use launcher.cmd for performance comparisons. For a separate diagnostic
run close the normal launcher, open profile.cmd, start the same profile,
drive for 60–90 seconds after warm-up and exit the game normally. Share
the newest logs/nova-gpu-*.txt. It contains selected timing and replacement
lines. The profiling switch lasts for that launcher's child processes only.
Close it and reopen launcher.cmd for unprofiled play. No files are sent
automatically. The next launch overwrites play.log as usual.

## Submission, streaming and half conversion after e59e1d6

Keep e59e1d6 in its own directory while testing. In bin/nova.ps1 set any
of the following to '0' and restart to compare individual changes.

| Switch | Work changed | What to compare |
| --- | --- | --- |
| LARP_NOVA_RNE | A single FP32 add rounds to the half grid, then integer arithmetic packs the result. Toward-zero conversion stays unchanged. | Warm shader caches separately. Check smooth gradients, highlights, transparencies, shadows and reflections. With this off, LARP_COMPACT_HALF still selects the previous integer variant. |
| LARP_NOVA_COPY_PLAN | Bypass sorting for ordered nonoverlapping uploads to one destination. Combine coverage and insertion for overlapping uploads. | Drive through dense areas and check missing geometry or texture corruption. Off restores sorting and separate interval operations. |
| LARP_NOVA_SCRATCH_BINS | Reuse command-list upload buffers by size, keeping the 128 MiB shared cap. | Compare CPU preparation and long frames with the former mixed list. |
| LARP_NOVA_MIP_TRIM | Recheck the frame under the mip lock, skipping later submission checks in that frame. | Monitor retained mip bytes and VRAM through repeated streaming. |
| LARP_NOVA_MIP_READ | Retain the immutable upload allocation while copying rows outside the shared store lock. | Check streaming stalls and textures on transitions. The GPU readback path is unchanged. |

The half conversion uses no native FP16 instructions and requires no new
device feature. The cache keys include its global switch and path revision.
The repository's existing source-hash fallback applies until the translation
manifest is regenerated with a verified corpus. A cold first run is expected.
No hardware speedup has been established.

Upstream GPL sources adapted for this build include larpcity/larp
[4ae1b2727](https://github.com/larpcity/larp/commit/4ae1b2727) by KelboLive
and ExzoTikStyle, [ee001067](https://github.com/larpcity/larp/commit/ee001067)
by gaoxin and xinxin, [af15a7e6a](https://github.com/larpcity/larp/commit/af15a7e6a)
and [15b2254a8](https://github.com/larpcity/larp/commit/15b2254a8) by Anon0ne,
and [13d9b4f15](https://github.com/larpcity/larp/commit/13d9b4f15) by o w s.

### Repeat the CPU checks

From the repository root with Rust 1.98.1 and e59e1d6 in local git history,
run `python tools/bench_copy_plan.py`. Each line gives baseline and candidate
median nanoseconds per plan over 13 alternating rounds. The benchmark checks
equal output first. All cases have 2,048 synthetic copies except small (8).
It excludes D3D execution, the driver, and frame generation. Small differences
can vary with host load. Run `cargo test --release --locked -p larp-shader
--lib exhaustive_half_rounding -- --ignored` to compare every f32 bit pattern
in the CPU models with flushing on and off. The Windows GPU test separately
checks the emitted shader on available SM 6.6 devices.

## Radeon shadow and streaming candidate

Compare to 435bf9d with the same save, camera, lighting and warm-up. Set any
one variable in bin/nova.ps1 to '0' and restart to isolate its effect.

* LARP_NOVA_DENOISE reuses the wave ballot from before divergent control
  flow in four local shadow shaders. Check moving shadows around street
  lights and fences for missing denoiser work or flicker. Adapted from
  Hoernchen's larpcity/larp 62785bee1.
* LARP_NOVA_TRIANGLE_RT specializes 38 inline query programs for the
  triangle-only acceleration structures built in rt.rs. Revisit the
  manifest before adding procedural geometry. Check reflective windows,
  leaves and silhouettes. See larpcity/larp 91bd9f752.
* LARP_NOVA_FP16 uses native half conversion on exactly representable
  normals for three volumetric sort-key shaders. OPTIONS4 must advertise
  native 16-bit operations. Both heap layouts must pass validation.
  Check water, fog and bright reflections. See larpcity/larp 905c80401
  and 321ac4f32 for payload handling and device support.
* LARP_NOVA_ARENA prepares one extra 32 MiB upload buffer after 8 MiB of
  use. Compare streaming spikes and system memory on the same drive.
  Inspired by iPixzl/larp ba78cbcb and skuza-oss/vodka a3afc7a9.

The shader build uses up to four DXC processes (skuza-oss/vodka f6e2b6cf5).
This affects compilation during packaging. It has no direct frame-rate benefit.
See NOVA-source.zip for source and GPL terms. No Radeon timing or image
quality result is established by the automated tests.

## NOVA Next 01 — AMD texture streaming

Branch dev/nova-next starts at 16f0bc7. The AMD adapter ID enables the
following independent experiments. Set all three to '0' in bin/nova.ps1
and restart for the previous streaming path. Compare the same profile
and warm route, including a second pass through the same blocks.

* LARP_NEXT_READS moves transient allocations outside the mip lock.
  A worker clears returned buffers before publication. Exact-size hits
  cover 64 KiB through 4 MiB. The ready cache holds at most 32 MiB of
  system RAM plus up to 20 MiB queued or being cleared. Compare deltas
  in "NOVA Next read reuse totals" alongside frame times and system RAM.
* LARP_NEXT_BUDGET limits inactive cached mips near the DXGI target.
  Series S uses a 128 MiB guard above the existing reserve and a 128 MiB
  cache ceiling under pressure. Series X starts earlier with a 256 MiB
  guard and a 96 MiB ceiling. Recovery requires 30 trim samples with
  256 MiB extra room. These are experimental thresholds. A lower manual
  ceiling still wins and 'off' bypasses the cap. Watch for extra reads
  on return trips. No live mip level or console memory setting changes.
* LARP_NEXT_RETIRE groups accounting by submission and frame. Both
  original completion conditions still apply. No GPU fence changes.

Research references (GitHub repository and commit)
* iceboerg00/larp-amd 42f4bfc7d — fixed cache ceiling and memory tradeoff
* larpcity/larp 623fb733f — separating lock and trim costs
* iPixzl/larp 13d9b4f15 — shortening upload lock lifetimes
* skuza-oss/vodka a3afc7a9e — transient read pooling. NOVA uses an
  independent exact-length, zero-before-reuse implementation.
* edwardteach247/ButterCream 6b5e360ac and neon-agi/tequila ae2e2cd8a
  were screened for pacing and unified-memory approaches. This build
  keeps queue timing and discrete Radeon memory semantics unchanged.

## NOVA Next 02 — XeSS frame generation and AMD bindings

Compare against 61cf1f6. Hold FSR Balanced, 4K, RT and XeSS 2x fixed.
All three options below can be reverted separately in bin/nova.ps1.

* LARP_NEXT_XEFG_TIME forwards the title's upscaler frame time in ms
  instead of zero. This follows the field units in Intel XeSS SDK
  3.0.2 xefg_swapchain.h and basic_sample_frame_generation. A positive
  finite interval up to 250 ms is accepted. Other values use zero.
* LARP_NEXT_XEFG_HISTORY requests a temporal reset on camera availability
  or dimension changes and long frame deltas over 250 ms. Existing title
  reset and re-enable signals always apply. Look for ghosting or extra
  single-picture presents during transitions and fast pans.
* LARP_NEXT_ROOTS places both graphics stages' constants ahead of root
  descriptors on AMD (larpcity/larp 4f8d39687). Pipeline blob names
  include serialized root signatures. Shader translation is unchanged.
  FSR dispatch also uses fixed storage for its seven slots, following
  larpcity/larp d5d83e63a, with the same state transitions.

Use profile.cmd for diagnostics. The 5-second p95 and p99 bins measure
intervals between completed host presents. They do not measure scanout,
GPU execution time or generated-picture pacing. The timed-tag count
checks whether the title supplied usable timing. Compare native FPS in
a separate normal run. The overlay clears stale generation multipliers
on single-picture presents. Intel still controls swap-chain pacing.

## NOVA Next 03 — Radeon DXR build and instance lookup

Compare with 516373b, using the same warm route and console profile.
Keep RT, 4K FSR Balanced and XeSS 2x active. In bin/nova.ps1 change
one of the following from '1' to '0' and restart to isolate it.

* LARP_NEXT_RT_DIRECTORY narrows the GPU binary search for each instance
  using 257 offsets appended to the existing upload (1,028 bytes).
  Small or skewed tables use full searches. The final full 64-bit match,
  missing-instance handling, masks, geometry and ray counts are unchanged.
  Look for missing reflected objects and incorrect shadows while moving.
* LARP_NEXT_RT_SCRATCH orders batches of 16 or more scratch addresses
  and searches for the strict successor. Duplicate addresses retain the
  original range semantics. No build order or fence changes.
* LARP_NEXT_RT_SIZES reuses nonzero DXR prebuild sizes for top levels
  and single triangle descriptions on the same device. The 4,096-entry
  cache uses exact keys and bypasses contention. Multiple geometries
  still go to the driver. Capture lines labelled NOVA DXR prebuild
  cache show hits and driver calls since the previous report.

Ordinary geometry is borrowed until a stand-in address must be patched.
Immutable GPU addresses are stored with their owning resources following
larpcity/larp da4376ef6. The directory shader is compiled at runtime and
falls back to the original shader if creation fails. The sizing cache
has no disk state. These changes do not alter the translator cache.
Hardware timings, image comparisons and stability remain unverified.

## NOVA Next 04 — exact legacy products

Compare with 8f416db. Set LARP_NEXT_LEGACY to '0' in bin/nova.ps1 to
restore the old lowering. The AMD path has its own translation revision
and environment key. Warm up each cache before measuring.

The public PortWatch VI community data (4lwayz/portwatch-vi, December 11)
suggested VGLALALA/ReVictory-RDNA3. Its commits 9a7d042ea and deccb2f51
target legacy multiplication. Its reported 7900 XTX results and the
tracker's cross-hardware scores cannot predict RX 7800 XT performance.

NOVA's independent proof keeps the legacy +0 rule even for -0 times
a positive constant. A normal nonzero literal cannot trigger its own
zero test. A known zero forces +0. A pair of unsigned conversions to
float cannot generate negative zero or infinity. Unknown operands keep
their guards. Literal subnormals are conservative under either FTZ mode.
Test moving highlights, materials, vegetation and dark gradients.
Check the normal run for new shader compilation spikes after warm-up.

## NOVA Next 05 — lighting translation and pipeline creation

Compare against d6fee80 with RT, XeSS 2x and 4K FSR Balanced unchanged.
Run the same night street twice before comparing. Check wet surfaces,
local shadows, moving vehicles and indirect light on walls for rectangular
patches. Compare cold pipeline compilation separately from warm travel.
This translator uses the source-digest fallback until a matching corpus
manifest is available. Expect cache misses on the first launch.

Three independent settings in bin/nova.ps1 accept '0' after restart.

* LARP_NEXT_LIGHTING enables nine AMD translation rules for 64-lane
  shader groups on 32-lane paths and four inactive-lane shared-memory
  rules. A shader already running directly on 64 lanes may see no change.
* LARP_NEXT_MAKERS traces scalar branch decisions to the instructions
  producing them when computing which lanes must execute together.
  Adapted from aptenstudio, larpcity/larp 3782be1c2 (GPL), including
  the by-hash tables and analysis tests. Both flags affect cache keys.
* LARP_NEXT_ROOT_CACHE shares identical serialized D3D12 root signatures
  on the AMD host device. At most 256 layouts of at most 4 KiB each are
  retained plus driver objects. Lock contention falls back to creation.
  The log line "NOVA root signature reuse total" counts hits.

Pipeline hashing now borrows the translated DXIL. Driver cache hits keep
the validated file allocation through pipeline creation. Disk format and
digest checks are unchanged. COM blob checks follow larpcity/larp
013de34b6. The translator cache distinguishes AMD even on programs
outside the widening list. No automatic cache deletion is needed.

## NOVA Next 06 — XeSS input transfers

Compare with 1b81894. Keep FSR Balanced, 4K output, RT and 2x XeSS.
Set either switch to '0' in bin/nova.ps1 and restart to isolate it.

* LARP_NEXT_FG_REGION copies only the tagged rectangle for oversized,
  single-sample, single-mip, single-slice textures of approved formats
  while Intel presents with render-resolution vectors. The backing
  allocation stays full size. Depth-stencil and unknown formats keep
  full copies. The cumulative byte counter describes logical payload
  excluded from copy commands, independent of physical memory traffic.
  Zero indicates no eligible copies. Check moving edges and fast pans.
* LARP_NEXT_FG_RESIDENCY asks Windows to prioritize just the committed
  depth and vector copies. Inspired by eyyun, larpcity/larp 6308c71d9.
  The hint can be ignored. Wine and unsupported devices keep defaults.
  Compare frame-time spikes during streaming and watch VRAM usage.

Input reuse now compares complete source descriptors, including samples,
mip counts and array dimensions. No change to the XeSS lifetime contract.

## NOVA Next 07 — command recording

Compare to 5afec70. Set either control to '0' in bin/nova.ps1 and restart.

* LARP_NEXT_PACK_LISTS aligns raw descriptor lists to four bytes within
  scratch chunks. Other allocations retain their 256-byte alignment.
  Adapted from ExzoTikStyle and Anon0ne, larpcity/larp 762f6076e (GPL).
* LARP_NEXT_ROOT_DELTA submits the first through last changed dwords
  in a single D3D12 root constant write. Unknown, invalidated or resized
  arguments receive a full write. Graphics and compute keep separate state.

Check texture selection, moving objects, menus and transitions between
interiors and exteriors. A reduction in command payload does not establish
an FPS gain. No shader translation changes are required by these switches.

## NOVA Next 08 — benchmark launcher and descriptor consistency

Use benchmark.cmd with XeSS 2x for a measurement run. It launches the
same game configuration without LARP_CARD_TIMES. After exit, look in
logs for nova-bench-*.csv. The normal launcher keeps this capture off.
Use profile.cmd separately for GPU work breakdowns.

Every complete window spans at least five seconds of host present
intervals. The partial final window is omitted. Load screens and pauses
remain in the data. Warm each build first and compare equivalent windows
of the same route, keeping 4K output, RT and FSR Balanced unchanged.

* host_present_fps counts intervals between completed application presents.
  xess_sent_fps uses the picture count reported by Intel, including generated
  pictures. A missing status leaves this field blank for the whole window.
  Neither reading measures physical monitor scanout.
* p50_us, p95_us, p99_us and max_us are host intervals in microseconds.
  Divide by 1000 for milliseconds. Percentiles use nearest rank.
* single_picture counts one-picture presents. unknown_status counts failed
  status queries and fg_errors counts negative interpolation results.

The list reuse checks follow ReVictory-RDNA3 cc28bd6b8 and 68017d430.
Incomplete record, word or placement arrays trigger a complete rebuild.
For a reproducible CPU-only example see nova_synthetic_mixed_payload in
nova_bind.rs. This measures logical bytes and dwords, excluding chunk
boundaries, driver overhead and GPU execution.

## Next 09 — Radeon packed shader values

* LARP_NEXT_EXTRACT specializes vector BFE for widths masked to five bits.
  Signed fields use two shifts for sign extension and return zero for
  width zero. Scalar extraction retains its full-width behavior.
* LARP_NEXT_INSERT emits three Boolean operations for dynamic BFI masks
  instead of four. Every selected bit comes from the first data input.

Set either switch to '0' in bin/nova.ps1 and restart to revert that path.
Both switches participate in translation keys. Warm each configuration
before timing. Windows tests run all three opcodes with dynamic operands
and both settings on and off. Check packed material values, shadows and
reflections against Next 08. Drivers can fold the old and new expressions
to identical machine code. Radeon performance remains unmeasured.

## Next 10 — DXIL serialization

Adapted direct little-endian byte output and the nested-block test from
[ilovetoscam's GPL-3.0 change](https://github.com/larpcity/larp/commit/f2cb0c1de7).
NOVA also streams symbol names, metadata, aggregate constants, calls and
pointer index operands directly into records. The writer reserves a starting
buffer based on instruction count and no longer copies a second full
bitstream on completion.

This changes compiler bookkeeping only. No shader semantics or renderer
settings change. Source-based cache invalidation remains active, so warm
each build separately. Use Next 09 to compare cold compilation runs.
Windows CI checks nested block lengths, tail padding and variable-length
record boundaries alongside shader execution tests.

## Next 11 — ray ranges, early waits and replacement lookup

The ray translator and seven replacement compute programs clamp negative
ray starts to positive zero before the range comparison and inline trace.
NaNs still fail the ordered comparison. The translator keeps the original
bits in diagnostic samples and builds ray operands on the stack. Check
reflections and occlusion in motion against Next 10, especially near walls.
These are correctness changes. The package does not change RT, resolution,
FSR, frame generation, population or traffic settings.

Early CPU fence waits now check only an already published D3D12 host.
Replacement shader identifiers use the same 16 lowercase hex digits and
stage in fixed storage, avoiding a string allocation per lookup. No file
format changes. Expect a cold shader cache because translator sources changed.
Use the full Next 10 package for comparison, keeping each build's shaders
with its executable.

Adapted from larpcity/larp under GPL-3.0, with changes for NOVA on 2026-12-12

* [ExzoTikStyle, translated ray starts](https://github.com/larpcity/larp/commit/67f33f49d)
* [montesbelosent-cloud, replacement shaders](https://github.com/larpcity/larp/commit/35746f066)
* [Logan, CPU fence waits](https://github.com/larpcity/larp/commit/88394f664)

## Next 12 — normalized buffer loads and texture copies

* LARP_NEXT_UNORM and LARP_NEXT_SNORM independently enable Radeon paths
  for unsigned and signed normalized buffer components. Adapted from
  [Vezlin1, larpcity/larp fd9ea6beb](https://github.com/larpcity/larp/commit/fd9ea6beb)
  under GPL-3.0 on 2026-12-12. One multiply and one multiply-add follow
  the integer conversion. The most negative signed code maps to -1.
  Both options are translation keys. Check vertex colours, material
  selection and gradients after separately warming each build.
* LARP_NEXT_TEXTURE_RUNS builds the copy pattern of one block and repeats
  it across wide rows. Partial final runs are clipped to the active bytes.
  Mip tails retain the existing address calculation. Contiguous linear
  planes use a single copy per slice, preserving the gap between slices.
  Both tile and detile have independent per-element address reference tests.

The launcher enables all three. Set any one to '0' in bin/nova.ps1 and
restart to restore that path individually. No reduction in render resolution,
crowd or traffic settings, texture detail or ray count is requested.
Hardware timing and image comparisons remain outstanding.

## Next 13 — Radeon presentation

The AMD launcher enables three independent options. Set any to '0' in
bin/nova.ps1 and restart to compare with the corresponding Next 12 path.

* LARP_NEXT_FG_BATCH takes a single layout snapshot of the full-size XeFG
  HUD-less picture. It includes all exact COPY_SOURCE transitions in the
  existing read and restore lists. A repeated source in the overlay list
  retains the old separate barriers. The lifetime and state Intel receives
  are unchanged.
* LARP_NEXT_DIRECT_PRESENT transitions the back buffer directly from its
  current state to PRESENT when no diagnostic panel needs an upload. A
  visible F9 panel still uses COPY_DEST. Test with F9 both on and off,
  including saving a frame.
* LARP_NEXT_UI_LOAD reads one source texel per matching SDR overlay pixel
  with Load at mip zero. It retains the premultiplied blend state. HDR,
  scaled planes, aspect viewports and unsupported resource shapes use the
  standard shader. If pipeline creation fails the standard shader is retried.
  Look for the direct texel loads line in the log and compare thin HUD text.

These changes do not remove the required back buffer copy, change the
upscaler or alter the lifetime of XeSS inputs. No Radeon result is assumed.

## Next 14 — staged descriptor cleanup

Inspired by the incremental cleanup in [larp-xmem 52c66d9ff](https://github.com/yobson1/larp-xmem/commit/52c66d9ff).
NOVA uses contiguous sections within every populated page. On consecutive
frames LARP_NEXT_SWEEP examines 1,024 of 4,096 slots per page, rotating
through all four sections in the original four-frame period. A missed
interval catches up at the next sweep, capped at a single full pass.
The last-use threshold and busy-entry checks remain in place.

LARP_NEXT_RETIRE_BATCH collects removed views until the entry locks are
released, retaining strong references until the existing retirement queue
assigns a common serial. The batch is limited to a single page. A later
serial may extend retention. It cannot shorten the required lifetime.

Both changes run only on Radeon. Set either option to '0' in bin/nova.ps1
and restart for independent rollback. Compare p95 and p99 on a warmed
traversal with frequent camera turns and watch descriptor pressure.
The slot counts describe scheduling work only. No hardware measurements
have been made.

## Next 15 — streaming cancellations and packed shader data

Adapted [Zeref's upload accounting fix](https://github.com/larpcity/larp/commit/aad142541)
under GPL-3.0 on 2026-12-12 for NOVA's preallocated upload arenas.
A cancelled read cannot reserve more staging space. If cancelled during
detiling, its reservation is returned only to the original queue generation.
A drain resets the counter and advances that generation. The 256 MiB
background budget stays unchanged.

* LARP_NEXT_ALIGN splits the high half of vector align operations into
  two legal shifts so that zero offset needs no compare and select.
* LARP_NEXT_PERMUTE combines literal byte moves sharing a source and shift.
  Identity moves reuse the source. Computed masks, sign fill and all-ones
  selectors retain the previous implementation.

Both translation options are AMD-only, enabled independently in bin/nova.ps1
and included in shader cache keys. Set either to '0' and restart to disable.
Warm each build separately. Compare the same traversal after fast travel,
checking texture detail, materials and long frames. Use Next 14 as baseline.
No performance or hardware stability result is assumed.

## Next 16 — shader cache handoff

With LARP_NEXT_CACHE_HANDOFF enabled, Radeon shader lookups feed the
build, wave mode, diagnostics, rules, per-program byte and container
directly to BLAKE3 in their existing order. A hit skips building a second
copy of the entire input. The disk entry is still decoded and checked.
On a miss the request retains its own freshly translated shader only
through the synchronous write and rename, then returns it directly. No
background queue or unbounded memory cache is added. Disk publication
errors still propagate. The on-disk format and key construction stay the
same. Source-based invalidation can still cause a cold first launch.

Set LARP_NEXT_CACHE_HANDOFF to '0' in bin/nova.ps1 and restart to restore
the flat input and read-back path. Compare cold start and repeat launches
separately. This is a compilation change with no assumed steady-state FPS
gain.

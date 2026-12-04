# foxhole

Experimental compatibility layer and shader translation runtime for Xbox Series (Scarlett / GDK) x64 executables on Direct3D 12. The aim is for it to run well on **both Windows and Linux**. It is developed, tuned and measured on **Linux under Proton** with an **NVIDIA GeForce RTX 5060 (8 GB)**, and that is where it is furthest along.

**A standalone repository.** foxhole was called `cool_fox` until 2026-12-04 and began as a fork of `DoubleGhosty/cool_fox`, which is no longer online. It is outside any fork network and developed on its own: there is no upstream to send changes to, and nothing here is released as a binary.

**Under Proton.** The prologue on the test machine took about 99 ms a frame with the original settings and takes 60–71 ms now. That came from work aimed at Proton and NVIDIA's Linux driver: launcher defaults measured one by one (`scripts/play-proton.sh`), a wineserver patch for the title's memory views, clamping indirect draw records in batches, and paths that avoid what is expensive under Wine (changes of page protection, queries of the address space). See [docs/linux.md](docs/linux.md).

**Under Windows.** The launchers and instructions further down are kept from the original project. They have not been run or measured since the split, so the figures on this page say nothing about Windows yet.

> **Legal notice:** This repository contains no copyrighted game code, keys, assets, or executables. It does not provide or link to any third-party software, and does not instruct or encourage bypassing console protections. Use only with software you are legally entitled to run. All original code here is licensed under **GPL-3.0-or-later** (see [LICENSE](LICENSE) and [docs/asset-policy.md](docs/asset-policy.md)).

---

## Where it stands (2026-12-04)

Test machine: Fedora, Xeon W-1390P (8 cores), 62 GB RAM, RTX 5060 8 GB, GE-Proton11-14 with the wineserver patch of [docs/linux.md](docs/linux.md). Series S profile at 1080p, ray tracing off.

| Scene | Frame time |
|---|---|
| Prologue, first rooms | 64–71 ms (73–93 ms with `VICTORY_FAST_CLAMPS=0`) |
| Prologue, the heavy cutscene (4,400–6,200 draws a frame) | 60–65 ms (78–85 ms with `VICTORY_FAST_CLAMPS=0`) |
| Cutscenes after the prologue (the release from prison, the opening of chapter 1), 1,000–1,800 draws a frame | 38–41 ms (35–36 ms with `VICTORY_RENDER_SCALE=0.5`) |
| The same cutscenes, 3,000–6,000 draws a frame | 53–64 ms |
| Driving (5,200–8,900 draws a frame) | 120–155 ms, measured with a per-record check running, which is about the speed with `VICTORY_FAST_CLAMPS=0`; not yet measured with the default |

- **The goal is a steady 30 fps.** It is not reached: the thread that prepares submissions and the card are each near 50 ms a frame in the prologue, in the cutscenes after it the card's per-pixel work is the limit in the lighter shots (a render scale of 0.5 instead of 2/3 takes 5 ms off them), and the driving scenes are heavier still. Gameplay in the open world has not been measured with the current defaults. The title caps itself at 30 fps (33.3 ms).
- **8 GB of card memory are full in the open world.** Textures then wait for memory: distant trees turn bright green until the camera is close. NVIDIA's driver can log allocation failures, and after a session that ran through them the next start gets no D3D12 device until a reboot.
- The keep-awake queue is off by default since 2026-12-04 (`VICTORY_CARD_AWAKE=0`): preparing a frame took 3–10 ms less without it, the frame 1–3 ms.
- From `dfmbrollins/victory-linux-nvidia`'s `linux` branch, merged 2026-12-04: holes in title memory remembered for a second, a fix to shader constant tables, and smaller CPU-side changes. Here they save 2–5 ms of preparing in light scenes and no card memory.
- `VICTORY_FAST_CLAMPS` is on by default since 2026-12-04 (`=0` turns it off): indirect draw records read in place are clamped in batches. It had been opt-in for a flicker of palms and trees reported in one cutscene on the original project's machine. Here `VICTORY_BATCH_VERIFY=1`, which reads every such record again before its draw and counts those that differ, found none in the prologue or in a 17-minute session through that cutscene, and the cutscene looked right with the batches alone.

## Quick start (Linux)

There is no prebuilt release: build from source.

1. What the PC needs, and how to build `victory.exe` with `cargo xwin`: [docs/linux.md](docs/linux.md).
2. Start it with your own dump of the title:

   ```sh
   VICTORY_GAME_DIR=~/Games/MyDump scripts/play-proton.sh
   ```

   The script sets the defaults measured on this machine; any `VICTORY_*` setting given in front of it wins. The first start translates the shaders and makes the pipelines, which takes a while.

> **Note:** Requires a GPU with **Shader Model 6.6 and Mesh Shaders** through vkd3d-proton (on NVIDIA: the proprietary driver).

Reports and questions: [issues](https://github.com/Hasusmogus/foxhole/issues).

---

*The sections below come from the original project's README. Issue numbers (#NNN) and links to `DoubleGhosty/cool_fox` in them refer to the original repository, which is no longer online; the Windows paths they describe are not tested here.*


## Measured Gains & Hardware Reports

- **4 GB VRAM Profile (`Play-VIctory-4GB.cmd`):** Series S profile with reduced card buffers. With `scripts\play.ps1 -SkipRayWork` the ray-tracing preparation passes are left out too, cutting GPU card time from **128 ms to 67 ms** on an **RTX 3050 4 GB** (#113).
- **On-Demand Mip Levels (`VICTORY_LEVELS_ON_DEMAND=1`):** Allocates card memory only for texture mip levels the title holds, saving **up to 3 GB of VRAM**.
- **Renderer Ports (`PORT_GUARD` + `PORT_JOURNAL`):** Enabled by default in all launchers, saving **2–5 ms per frame** on tested GPUs (and **15–61 ms** RT stalls removed with `VICTORY_PORT_RT=1`).
- **Community Fixes & Verified Runs:** Recent closed issues resolved blockers across **NVIDIA 32-lane** (#129), **16 GB VRAM / 32 GB RAM** (#115), **Wine / Proton** (#114, #116), and **DXIL shader lowering** (#106, #111).
- **Fixed this week:** wrong sky and colours on a second start from the same cache (#59), the AMD shader compiler crash on RX 9070 XT (#161), the game's 30 s watchdog at world entry (#80), ~4 GB of video memory lost on Linux NVIDIA (#140), device losses on AMD RDNA 2 (#139), and twice the outdoor frame rate on AMD with renderer port 1 off (#180).
- **Submit your results:** Running on a 4 GB, 8 GB, or 16 GB+ card? Share your FPS, frametime, and `logs\session-*.log` in an [issue](https://github.com/Hasusmogus/foxhole/issues).

---

## Key Features & Recent Improvements

- **Pareto Memory Residency & 32 GB RAM Support:** Adaptive GPU memory residency limits, preventing WDDM paging exhaustion (`0x8007000E`) on 16–32 GB systems.
- **Pipeline & Descriptor Stability:**
  - `VICTORY_PIPELINE_WAIT_MS=0` & `VICTORY_LIBRARY_STORE_LATER=1` in launchers to eliminate 500 ms frame stalls and 200 ms+ pipeline-library save hitches.
  - Panic-safe pipeline worker queue (`Pending::make_with`) so a failed translation never hangs waiting threads.
  - `submit_split` dynamic descriptor slot release (`list::tables_done`) and `alias_of` reference pinning (`Held` guard) to prevent slot exhaustion and use-after-free during async texture aliasing.
  - DirectStorage staging buffer cleanup and idle list/upload trimming (`VICTORY_LIST_IDLE_TRIM_S`).
  - Bindless heap root-signature flags (`CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED`, `SAMPLER_HEAP_DIRECTLY_INDEXED`) are now probed at startup and omitted on runtimes that reject them, fixing "Unsupported bit-flag set" errors on older D3D12 runtimes.
  - Offline batch shader translator (`victory shaders`) catches panics per-shader so a single void-value assert no longer kills the entire translation run.
- **Shader & Ray Tracing Fixes:**
  - Shader LOD slot fix (leaves unused LOD slots undefined in array texture coordinate queries to pass DXIL validation).
  - Wave32 cascade lowering, scoped submerged shader lowering, and dynamic view address buffer indexing (`SLOT_VIEW_ADDRESSES`) for ray-tracing BVH descriptors.
  - Voxel visibility wave64 mask provenance recovery and blendshape pre-dispatch initialization.
- **NVIDIA & Video Synchronization:** Synchronous flush for decoded video frame copies (`VICTORY_THIN=0`, `VICTORY_JOIN_PARTS=0` by default in launchers for NVIDIA compatibility) and constant ambient lighting (`VICTORY_AMBIENT=constant:0.8`).
- **Wine / Proton & DXIL Robustness:** Code-generated root signatures for `vkd3d-shader`, single-latch DXIL loop CFG normalization, and 256 MiB pipeline worker stack.
- **Custom Resolution, Scaling & Framerate:**
  - `VICTORY_OUTPUT=1920x1080` (or `2560x1440`) and `VICTORY_RENDER_SCALE=0.667..1.0`.
  - `VICTORY_FRAME_INTERVAL_MS=16.667` (60 FPS) or `8.333` (120 FPS) while keeping simulation timing at 1.00x.
- **Defaults changed recently:**
  - Hair strands are drawn by default (`VICTORY_HAIR=0` leaves them out).
  - Pipelines from earlier runs are made at their first use, not while the world loads; this fixed the banded sky and missing clouds of a second start (`VICTORY_EARLY_LIST=1`: as before).
  - On AMD cards of RDNA 2 and older the relay is off by default under Windows; it lost the device there (`VICTORY_RELAY=2` to turn it on).
  - Cards with large budgets keep idle textures until 2 GiB is left free, instead of 12 % of the budget (#177).
  - Every launcher holds the game's 30 s watchdog (`VICTORY_POKE`) so slow first frames don't end the run.
- **Renderer Ports (Performance):**
  - `VICTORY_PORT_GUARD=1` and `VICTORY_PORT_JOURNAL=1` now enabled by default in launchers: write-guard lock sharing and journal splitting save 2–5 ms per frame on all tested GPUs.
  - `VICTORY_PORT_CBV=1` (port 5) is on in `Play-VIctory-AMD.cmd` and opt-in elsewhere. `VICTORY_PORT_CONSTANTS=1` (port 1) is opt-in everywhere except `Play-VIctory-AMD.cmd` on CPUs of 16 threads or fewer, where it is on with its clamps batched (`VICTORY_PORT_CONSTANTS_ORDER_ALONE=0`): with clamps one by one it halves AMD frame rates outdoors (#180, #181, #171), and with port 1 off an 8-core CPU loses more on copies than the card gains (#180).
  - `VICTORY_LEVELS_ON_DEMAND=1` enabled by default: card memory allocated only for texture mip levels the title holds, saving up to 3 GB of VRAM.

---

## Build from Source

### Requirements
- Windows 10/11 x64
- CPU with AVX2 support
- Direct3D 12 GPU with Shader Model 6.6 and Mesh Shaders
- Rust toolchain (see `rust-toolchain.toml`) and MSVC C++ Build Tools (with Windows SDK)

### Build from Source

```powershell
git clone https://github.com/Hasusmogus/foxhole.git
cd foxhole
cargo build --release --locked -p victory
```

On Linux (including NixOS), victory is cross-built with `cargo xwin` and run under
Proton or Wine; see [docs/linux.md](docs/linux.md).

On **Windows 10**, build with the D3D12 Agility SDK instead. Windows 10's own D3D12 has
no shader model 6.6 bindless heaps, and root signatures then fail with `0x80070057`:

```powershell
cargo build --release --locked -p victory --features agility-sdk
powershell -ExecutionPolicy Bypass -File scripts\get-agility-sdk.ps1
```

The feature makes `victory.exe` ask for Microsoft's `D3D12Core.dll` 1.619.6 in `D3D12\`
beside it, and the script fetches it from NuGet and puts it there. Such a build needs the
DLL: without it D3D12 does not start (`0x887E0003`). The default build is unchanged
and does not need it. Not for Wine or Proton.

The GPU tests on Windows 10 need the same. Build the test programs, run the script once
more (it also fills `target\debug\deps\D3D12\`), then run the same tests:

```powershell
cargo test --locked -p victory-shader -p victory-gpu --features victory-shader/agility-sdk,victory-gpu/agility-sdk --no-run
powershell -ExecutionPolicy Bypass -File scripts\get-agility-sdk.ps1
cargo test --locked -p victory-shader -p victory-gpu --features victory-shader/agility-sdk,victory-gpu/agility-sdk
```

### Launch

```powershell
$env:VICTORY_GAME_DIR = 'D:\path\to\your\title'
.\Play-VIctory.cmd
```

A live input report from a USB or Bluetooth DualSense at launch selects PlayStation
button prompts and the controller diagram in Settings. A paired controller
that is switched off uses the original Xbox artwork. VIctory reads the
original package and stores its two UI files in the VIctory cache. Set
`VICTORY_DUALSENSE_PROMPTS=0` for Xbox artwork or `1` to force PlayStation artwork.

For cards with 16 GB or more, NVIDIA or AMD:

```powershell
.\Play-VIctory-16GB.cmd
```

For AMD Radeon GPUs (RX 7000+, 16 GB+ VRAM), with renderer ports 5, 6 and 7 on:

```powershell
.\Play-VIctory-AMD.cmd
```

For 4 GB VRAM GPUs or low-memory systems:

```powershell
.\Play-VIctory-4GB.cmd
```

| Launcher | Target | Renderer Ports | Notes |
|---|---|---|---|
| `Play-VIctory.cmd` | NVIDIA + AMD, 8 GB+ | 6, 7 on; 1, 5 opt-in | Safe default for all GPUs |
| `Play-VIctory-AMD.cmd` | AMD 16 GB+ | 5, 6, 7 on; 1 opt-in | Port 1 off since it halved outdoor fps on three AMD cards (#180) |
| `Play-VIctory-4GB.cmd` | 4 GB VRAM | 6, 7 on; 1, 5 off | Series S profile, reduced card buffers |
| `Play-VIctory-16GB.cmd` | NVIDIA or AMD, 16 GB+ | 6, 7 on; 1, 5 opt-in | Series X, native 4K output, 2 GB card buffers, async texture streaming; threads follow the CPU (was `Play-VIctory-RTX5070Ti.cmd`) |
| `scripts\play.ps1` | Diagnostics | 6, 7 on; `-Safe` disables | Full logging; `-RayTracing` for RT |

For an experimental performance comparison on Windows, run `.\Play-VIctory.cmd fast`.
This enables consecutive GPU page mappings, threaded list translation, joined submissions,
in-place constants, raw constant buffers and pipeline recording. It uses the scene-dependent
indirect lighting estimate (`VICTORY_AMBIENT=0.8`) in place of the default's constant fill.
It can tint paper or cloth purple; a useful comparison is the same object from the same angle.
To compare lighting without changing the other fast settings, set
`$env:VICTORY_AMBIENT = 'constant:0.8'` and rerun the same scene. The ordinary launcher and
`pareto-residency` keep their previous settings. Some titles or drivers can lose geometry
with the fast paths. Both commands default to Series X. To compare the same settings on
Series S, set `$env:VICTORY_CONSOLE = 'series-s'` in PowerShell; set it back to `series-x`
to return. Each `VICTORY_*` setting can still be overridden individually. In a rendering
report, include the console, launcher argument and any overrides.

### Diagnostics & Pre-warming

```powershell
copy victory.example.toml victory.toml      # set your local paths outside this repo
cargo build --locked --profile diag -p victory --features diagnostics
scripts\play.ps1 -Exe <path_to_executable>
```

`scripts\play.ps1 -Safe` disables newer experimental paths; `-RayTracing` enables ray-traced indirect lighting.

To pre-translate shaders or pre-warm cached pipelines ahead of time:

```powershell
target\diag\victory.exe shaders <archive_paths>
target\diag\victory.exe warm --used
```

`warm` has nothing to make until one run has written the pipelines down
(`scripts\play.ps1 -Exe <path> -Record`). Some switches are part of the shader
cache's key, so both commands should see the ones the runs do: run them as
`scripts\play.ps1 -Warm` and `scripts\play.ps1 -Shaders <archive_paths>`,
with the same `-Safe`, `-RayTracing` and `-More` as play.

Commands, debugging switches, and technical notes are documented in [docs/README-fxceless.md](docs/README-fxceless.md) and [docs/findings.md](docs/findings.md). Every `VICTORY_...` environment variable is also documented where it is read in the source.

---

## Performance Tuning (Renderer Ports)

Each renderer port eliminates a class of per-frame CPU work. "Default" is what the launchers set; each can be overridden before starting one.

| Port | Switch | What it does | Saving | Default |
|---|---|---|---|---|
| 1 | `VICTORY_PORT_CONSTANTS=1` | Title's 174 MB constants heap read in place by the card; no uploads or fills | ~6 ms on an RTX 5070 Ti; on AMD it halves the frame rate outdoors (#180) | Off, except the AMD launcher on ≤16 threads with batched clamps (8 GB NVIDIA: C++ exception #15; AMD: #180) |
| 5 | `VICTORY_PORT_CBV=1` | Constant buffers read as raw bytes; ~22,000 fills/frame eliminated | ~4.7 ms | On in `Play-VIctory-AMD.cmd`; off elsewhere (8 GB NVIDIA: dropped surfaces) |
| 6 | `VICTORY_PORT_GUARD=1` | Write-guard lock shared by faults and refreshes, one claim per 64 KiB block | ~2 ms | **On** |
| 7 | `VICTORY_PORT_JOURNAL=1` | Journal notes split into 64 parts with their own locks; heaps synced at submit | ~1–3 ms | **On** |
| RT | `VICTORY_PORT_RT=1` | Ray-tracing submission ordering optimized; fills forwarded from copies | Removes 15–61 ms stalls with RT on | Off |

Additional performance switches:
- `VICTORY_LEVELS_ON_DEMAND=1` — allocate card memory only for texture levels the title holds (saves up to 3 GB VRAM)
- `VICTORY_THIN=1` — record list calls instead of executing on title threads (AMD stable; NVIDIA: head skin may not draw)
- `VICTORY_JOIN_PARTS=8` — join submission parts across 8 threads
- `VICTORY_UPLOAD_AHEAD=1` — speculative texture uploads before the title asks
- `VICTORY_CARD_BUFFERS_MIN_KB=64` — minimum size for card-side buffer copies (lower = more buffers on card)
- `VICTORY_CARD_STEPS=2` — buffer fills on the GPU instead of stalling the CPU

---

## Architecture Highlights

- **Recorded Command Lists (`VICTORY_THIN`):** List calls are recorded on the title's threads and translated across worker threads.
- **Parallel Submission Prep (`VICTORY_ASYNC_SUBMIT`, `VICTORY_JOIN_PARTS`):** Frame preparation, AVX2 comparisons, descriptor records, and landings are parallelized and joined in submission order.
- **Write-Guard Relay (`VICTORY_RELAY`, `VICTORY_LAND`):** GPU-written buffers are read back by changed dwords on a dedicated relay thread.
- **On-Card Buffer Fills (`VICTORY_CARD_STEPS`):** Buffer fills depending on card-resident bytes execute on the GPU instead of stalling the CPU.
- **Dedicated Texture Copy Queue & Read-Back:** Textures upload on a dedicated copy queue; GPU-written textures read by the CPU are copied back cleanly.
- **Frame Record & Replay:** Per-pass timing and shader variant comparison via `VICTORY_RECORD` ([docs/replay.md](docs/replay.md)).

---

## Community & Portwatch

The [portwatch-vi.xyz](https://portwatch-vi.xyz/#top) tracker ranks compatibility layers by progress. As of November 2026, the leading open-source forks and their key techniques (most of these repositories have since gone offline; the names are kept as credit):

| Project | GPU Target | Techniques adopted here |
|---|---|---|
| Belobug | AMD | PORT_CBV, PORT_CONSTANTS, PORT_GUARD, PORT_JOURNAL, ambient lighting, pipeline workers |
| Kelvaroq | NVIDIA | Unified memory layer, async present, mesh via amplification, changed-page queries |
| DexNom | AMD | Ray tracing, sparse textures, parallel preludes, FSR 4.1.2 |
| fxceless/victory-fork | NVIDIA | Shader cleanup passes, levels on demand, lookup cache, async submit |
| avatarmanz | AMD | Multi-threaded recording, renderer ports, frame record & replay |

Techniques from these projects not yet in foxhole that are under investigation:
- **Unified memory layer** (Kelvaroq): serve GPU lookups from game memory with no copy, reducing per-frame copies from >100 MB to <8 MB.
- **Async present** (Kelvaroq): pipeline up to 2 frames ahead, decoupling CPU submission from GPU completion.
- **Descriptor-table patching** (Belobug): stores report the slots they write instead of scanning ~600,000 slots per frame.
- **Mesh draws via amplification stage** (Kelvaroq): eliminates the indirect-draw clamp pass.

---

## Credits & Upstream

This repository builds on the work of many contributors across the VIctory ecosystem, preserving commit history and attribution. Projects named without a link were no longer reachable on GitHub on 2026-12-04:

- **DoubleGhosty/cool_fox** and its contributors: the project this repository continues (its history up to 2026-12-01 is kept here).
- **[dfmbrollins/victory-linux-nvidia](https://github.com/dfmbrollins/victory-linux-nvidia)**: the Linux and NVIDIA work merged here on 2026-11-28, and the launcher settings `scripts/play-proton.sh` follows.
- **VIctory** by Marvisak and contributors: loader, HLE services, D3D12 backend, and shader recompiler.
- **fxceless/victory-fork**: base fork and upstream pull requests.
- **codec-d / CGBJ**: `cool_fox` runtime and pareto residency architecture.
- **avatarmanz/VIctory-7900XTX**: multi-threaded command list recording, framerate unlocking, and renderer ports.
- **DexNom/VIctory**: ray tracing fixes, cube gradients, sparse textures, and Wave64/DXIL passes.
- **Belobug/VIctory-Belobug-AMD**: ambient lighting, pipeline workers, and integer target blend protections.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**, **myokex/victory-amd**, **Geckomacabre**, and **cxy0072019-sketch**.
- **trustno1-coder/VIctory-NVIDIA** and its contributors: loader and shader fixes carried in #159, the relay, pipeline-library and allocation-failure fixes, exact float max/min/median rewrites and translator speed-ups, ported with their authors (2026-11-29).
- **[Dathinel/victory-4gb](https://github.com/Dathinel/victory-4gb)**: the 4 GB measurements on an RTX 3050 Laptop, `-SkipRayWork` and its list of ray-tracing preparation passes (#113), copy-wait diagnostics (#112), and fixes carried in #159.
- **XCL** (GPL-2.0-only) was studied as reference; no XCL code is included.

---

## License

GPL-3.0-or-later. See [LICENSE](LICENSE) and [docs/asset-policy.md](docs/asset-policy.md).

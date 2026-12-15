# INTEL-LARP (`vodka.exe` — Intel Arc Edition for Linux & Windows)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**INTEL-LARP** is an Intel Arc–optimized build based on **[VODKA v0.7.5](https://github.com/skuza-oss/vodka)** (`GPL-3.0-or-later`), combining VODKA's GPU/CPU/shader overhaul with dedicated **Intel Arc (Battlemage / Xe2)** fixes and Linux (**Mesa ANV / vkd3d-proton**) runtime integration — while preserving **1:1 Xbox Series S / Series X console visual fidelity**.

**This repository contains no game files, code, or assets.** You must provide your own copy of the game.

---

## What's Included

### Intel Arc & Linux (Mesa ANV / Proton) Enhancements
- **Automatic Intel GPU (`0x8086`) detection** in both the Rust GPU host (`crates/larp-gpu/src/host.rs`) and Linux launchers (`linux/common.sh`, `linux/run.sh`).
- **Auto-exposure histogram barrier (`LARP_EXPOSURE_WAIT`):** prevents compute overlap between `d511f57ab09c0a90` and `214cae4f6e1ef745` that causes blown-out white frames on Intel Arc under Mesa ANV and native Windows (`LARP_EXPOSURE_WAIT=0|1` overrideable).
- **Native Intel XeSS 2.x + XeFG (2×–4×) + XeLL:** automatic discovery of `xess/` (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`), automatic Wine `win11` registry setup for XeFG / FidelityFX FG, and automatic NVAPI Reflex pause while XeLL is active.
- **Mesa ANV & VRAM tuning:**
  - Sparse / tiled resources enabled on Intel Arc under Wine/Proton (not restricted by `LARP_WINE_NO_SPARSE`).
  - Triple-buffered swap chain (`3` backbuffers) on Wine Intel Arc (`LARP_SWAP_BUFFERS=2..=4` overrideable) to eliminate Wayland/vkd3d-proton present stalls.
  - Default `MESA_SHADER_CACHE_MAX_SIZE=12G`, `MESA_DISK_CACHE_SINGLE_FILE=1`, `PROTON_USE_WINED3D=0`, and `LARP_KEPT_MIPS_MB=512` on Intel GPUs.
- **Bit-exact replacement shader optimizations** (zero visual/lighting compromises):
  - All 386 `RayQuery` calls use `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES`.
  - Removed 12 write-only `groupshared` SLM arrays (45 dead writes).
  - Guarded `rt_counts.InterlockedAdd` behind `#ifdef LARP_DIAGNOSTICS` (zero-cost in release builds, tracked via `.diag-mode`).
  - Deduplicated 26 adjacent redundant `Committed/CandidateTriangleBarycentrics()` calls.

### Inherited from VODKA v0.7.5
- **Direct Root Signature bindings (`LARP_PROMOTE_BINDINGS`)** + 95 replacement shaders (including 4 `.cbvs` compute shaders).
- **Early-Z recovery (`LARP_EARLY_DEPTH_RECOVER`)**, `CardConstPool`, adjacent texture transition runs (`LARP_TRANSITION_RUNS`), and `LARP_COALESCE_LIST_BARRIERS`.
- **CPU & streaming overhaul for 8C/16T+ rigs:** `PriorityMode::Demand`, Dynamic LPT + 4-way Lighting/Phase 11 splits, lock-free `List::state` / `HostHeap` / `titleviews` seqlock, 3-level `PageBits` radix table, `fast-bcpack 0.2.0`, `x86-64-v3` (AVX2) + `codegen-units = 1`.
- **Rain particles fix**, immutable RT generations across in-flight fences, and `LARP_RT_FAST_TRACE`.

---

## Quick Start (Linux — Proton Experimental / GE-Proton 11-16+)

1. **Install the verified Microsoft `d3dcompiler_47.dll` once:**
   ```bash
   bash linux/setup.sh --install-compiler
   bash linux/setup.sh --check
   ```
2. **Place Intel XeSS / XeFG / XeLL DLLs** (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`) in `bin/xess/` (or `xess/` beside `vodka.exe`, or `~/.local/share/larp/xess/`).
3. **Run the game:**
   ```bash
   bash linux/run.sh /path/to/game_dir_or_game_scarlett_master.exe
   ```
   To reuse an existing LarpCity save/settings folder explicitly:
   ```bash
   LARP_LINUX_DATA="$HOME/.local/share/larp/data" bash linux/run.sh /path/to/game_dir
   ```
   > **Note (CachyOS):** Avoid `proton-cachyos-slr` (known pipeline-compilation stack overflow). `linux/run.sh` automatically selects **GE-Proton 11-16+** or **Proton Experimental**.

---

## Building from Source (Linux Cross-Build)

Requirements: Rust (`1.98.1` via `rust-toolchain.toml` with `x86_64-pc-windows-msvc` target), `cargo-xwin`, `clang-cl`, `lld-link`, `llvm-lib`, and Linux `dxc`.

```bash
bash linux/build.sh --check-deps
LARP_DXC_JOBS=12 bash linux/build.sh
# Outputs:
#   target/x86_64-pc-windows-msvc/release/vodka.exe
#   target/shader-replace/
```

---

## Credits & License

- **[VODKA](https://github.com/skuza-oss/vodka)** (`GPL-3.0-or-later`) by skuza-oss and contributors.
- **[LarpCity](https://github.com/larpcity/larp)** (`GPL-3.0-or-later`), **emil-011** (`#1156` Intel exposure barrier), **MaxiMaster3557** (`cnf-larp-arc-b580`), **MrEikka/jaxe** (`xefg`), **VIctory**, **Darner**, and **XCL**.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).

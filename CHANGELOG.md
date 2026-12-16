# Changelog

## ArcLight 1.0.1

- **Intel Arc Windows stability (`0xc0000005` / `0x887A0020`):** extended `LARP_COMPILER_GUARD` SEH protection to Intel IGC (`igc-default64.dll`, `igc64.dll`, `igc-xe2-64.dll`) and capped concurrent IGC workers on <= 16 GiB RAM systems to avoid physical memory exhaustion during preload.
- **Intel Arc Windows D3D12 parity:** enabled `tiles_after_copies` ordering on native Windows Intel and triple-buffered swapchain (`3` buffers) on all Intel Arc platforms.
- **Shader & CPU optimizations:** extended `wave_uniform_mode` and `LARP_HOST_FLOAT=1` fast-paths to Intel Arc, enabled `LARP_SUBRENDER_A2_FIRST=1` and `LARP_SUBRENDER_FAST_POP=1` by default, and tuned `LARP_KEPT_MIPS_MB` (`640` on Linux, `512` on Windows).

## ArcLight 1.0.0

- **Intel Arc (Battlemage / Alchemist) native support** on Linux (Mesa ANV / vkd3d-proton) and Windows.
- **Auto-exposure compute barrier (`LARP_EXPOSURE_WAIT`)** fixing blown-out white frames on Intel Arc.
- **Native Intel XeSS 2.x + XeFG (2x-4x) + XeLL** with automatic `xess/` discovery and Wine `win11` setup.
- **ArcLight Intel-Blue F10 Control Center** with categorized tabs (`Tela`, `Upscaler`, `Frame Gen`, `Graficos`, `Avancado`, `Controles`), live resolution selector, and full English / PT-BR localization.
- **Bit-exact replacement shader optimizations** (all `RayQuery` skip procedural primitives, dead write-only SLM removed, redundant barycentrics deduplicated).
- **Stability fix (`+0x5297ac1`):** redirected invalidated node-pool slot lookup to the title's static no-op sentinel, fixing random `0xc0000005` (`read 0x0`) crashes under heavy driving/streaming load.

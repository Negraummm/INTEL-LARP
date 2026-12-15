# Changelog

## ArcLight 1.0.0

- **Intel Arc (Battlemage / Alchemist) native support** on Linux (Mesa ANV / vkd3d-proton) and Windows.
- **Auto-exposure compute barrier (`LARP_EXPOSURE_WAIT`)** fixing blown-out white frames on Intel Arc.
- **Native Intel XeSS 2.x + XeFG (2x-4x) + XeLL** with automatic `xess/` discovery and Wine `win11` setup.
- **ArcLight Intel-Blue F10 Control Center** with categorized tabs (`Tela`, `Upscaler`, `Frame Gen`, `Graficos`, `Avancado`, `Controles`), live resolution selector, and full English / PT-BR localization.
- **Bit-exact replacement shader optimizations** (all `RayQuery` skip procedural primitives, dead write-only SLM removed, redundant barycentrics deduplicated).
- **Stability fix (`+0x5297ac1`):** redirected invalidated node-pool slot lookup to the title's static no-op sentinel, fixing random `0xc0000005` (`read 0x0`) crashes under heavy driving/streaming load.

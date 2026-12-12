# INTEL-LARP (`LarpCity v1.3.1 — Linux + Intel Arc`)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

Fork/build unificada de **[LarpCity](https://github.com/larpcity/larp)** combinando a base **`release/linux-v1.3.1`** (Proton / `vkd3d-proton`) com todos os patches de **`release/arc-v1.3.1`** (Intel Arc B-Series / Battlemage), além de **integração nativa com Intel XeSS 2.x, XeSS Frame Generation (XeFG) e Xe Low Latency (XeLL)** rodando diretamente no Linux (Mesa ANV / CachyOS).

> **Este repositório não contém arquivos, código ou assets do jogo.** Você precisa da sua própria cópia legal do título. Projeto sem afiliação ou endosso da desenvolvedora ou publicadora.

---

## Principais Recursos desta Build

- **Detecção automática de GPU Intel (`0x8086`) no Linux:**
  - `linux/common.sh`, `linux/run.sh` e `linux/setup.sh` reconhecem GPUs Intel Arc nativamente (`--gpu intel` / `LARP_LINUX_GPU=intel`), configurando cache de shaders Mesa isolado (`MESA_SHADER_CACHE_DIR`, `12G`), `VKD3D_FILTER_DEVICE_NAME=Intel`, `DXVK_FILTER_DEVICE_NAME=Intel` e `Version = win11` no prefixo Wine para FidelityFX Frame Generation.
- **Shaders e Workarounds Intel Arc (`release/arc-v1.3.1`) no Proton:**
  - Todos os 14 commits de correção Intel Arc portados para `linux-v1.3.1`, incluindo `LARP_COMMITTED_GUARD=1`, `LARP_LDS_WAVE_FENCE=1` (corrige tiles 8×8 de sombra em SIMD16 Xe2), `LARP_TABLE_ATOMICS`, `LARP_EXPOSURE_WAIT`, `LARP_MESH_REST`, `LARP_ALLOCATOR_PER_LIST`, `LARP_LIST_CUT`, `LARP_COMMAND_MEMORY` e `LARP_OWNED_SLAB`.
  - **220 shaders DXIL** compilados com `dxc` (incluindo variantes `intel/` e `intel/heap-2097152/`).
  - Recursos esparsos/tiled habilitados no Mesa ANV (`sparseBinding` / `sparseResidencyBuffer`) sem o bloqueio `LARP_WINE_NO_SPARSE` da NVIDIA.
- **Intel XeSS 2.x + XeFG + XeLL Nativos:**
  - **Upscaler (`F10 → Upscaler`):** `xess` (`libxess.dll`), `fsr` (`amd_fidelityfx_loader_dx12.dll`), `dlss`, `dittosr`, `off`.
  - **Frame Generator (`F10 → Frame generator`):** `xess` (XeFG via `libxess_fg.dll` + `libxell.dll`), `fsr` (2x), `mvfg` (até 6x), `dlss`, `ditto`.
  - Fallback automático: se o proxy swap chain do XeFG falhar no Proton, cai de forma segura para **FSR / MVFG** mantendo o XeSS Upscaler ativo.

---

## Pré-requisitos (Linux / CachyOS / Arch)

- **Driver Vulkan:** Mesa ANV atualizado (testado no **Mesa 26.3.2+** com **Intel Arc B580**).
- **Proton:** `Proton - Experimental` ou `GE-Proton 11-16+` via `umu-run` (`umu-launcher`) e `winetricks`.
- **DLLs de Upscaling/FG (não versionadas no Git):**
  - **Intel XeSS / XeFG / XeLL:** coloque `libxess.dll`, `libxess_fg.dll` e `libxell.dll` em `Larp/bin/xess/` ou `~/.local/share/larp/xess/` (ou aponte `LARP_XESS_PATH`).
  - **AMD FSR (fallback / FG):** `amd_fidelityfx_loader_dx12.dll`, `amd_fidelityfx_upscaler_dx12.dll`, `amd_fidelityfx_framegeneration_dx12.dll` em `Larp/bin/fsr/` (ou baixadas automaticamente pelo `linux/setup.sh`).

---

## Instalação e Uso Rápido

1. **Baixe o pacote pronto na aba [Releases](https://github.com/Negraummm/INTEL-LARP/releases)** e extraia a pasta `Larp/`.
2. **Prepare o prefixo Proton (uma única vez):**
   ```bash
   cd Larp/linux
   ./setup.sh
   ./setup.sh --check
   ```
3. **Inicie o jogo:**
   ```bash
   ./run.sh /caminho/para/game_scarlett_master.exe
   ```
   *(Para GPUs de 6–10 GB VRAM, adicione `--console series-s` após o caminho do `.exe`.)*

---

## Variáveis de Ambiente Úteis (`~/.config/larp/linux.env` ou CLI)

| Variável | Padrão (Intel Linux) | Descrição |
|---|---|---|
| `LARP_LINUX_GPU` | `auto` (`intel`) | Força `intel`, `amd` ou `nvidia` |
| `LARP_UPSCALER` | `xess` (fallback `fsr`) | Escolhe `xess`, `fsr`, `dlss`, `dittosr`, `off` |
| `LARP_FRAME_GENERATOR` | `xess` (auto) | Escolhe `xess` (XeFG), `fsr`, `mvfg`, `dlss`, `ditto` |
| `LARP_XEFG_SWAPCHAIN` | `1` | `0` desativa o swap chain proxy do XeFG e usa FSR/MVFG |
| `LARP_COMMITTED_GUARD` | `1` | Usa shaders `intel/` com guarda em `Committed*` de ray query |
| `LARP_LDS_WAVE_FENCE` | `1` | Barreira LDS para SIMD16 em Intel Xe2 (B580/B570) |
| `LARP_TABLE_ATOMICS` | `0` | `1` força atômicos tipados em tabelas de descritores |
| `LARP_WINE_NO_SPARSE` | `0` (Intel) | `1` força buffers inteiros sem sparse binding |
| `LARP_XESS_PATH` | `bin/xess` | Pasta contendo `libxess.dll`, `libxess_fg.dll`, `libxell.dll` |

---

## Compilando do Código-Fonte (Linux → Windows MSVC)

Requisitos no Arch / CachyOS: `rustup` (toolchain `1.98.1` + target `x86_64-pc-windows-msvc`), `cargo-xwin`, `clang`, `lld`, `directx-shader-compiler` (`dxc`).

```bash
./linux/build.sh
```

O binário sai em `target/x86_64-pc-windows-msvc/release/larp.exe` e os 220 shaders compilados em `target/shader-replace/`. Copie ambos para `Larp/bin/`.

---

## Créditos e Licença

- Baseado em **[LarpCity](https://github.com/larpcity/larp)**, **[VIctory](https://github.com/Marvisak/VIctory)** e **[Darner](https://github.com/tyr0nsur/Darner)**.
- Licenciado sob **GPL-3.0-or-later**. Veja [LICENSE](LICENSE).

# Intel Light 1.0.1 — Intel Arc Edition (Linux & Windows)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**Intel Light** é uma camada de compatibilidade otimizada para placas de vídeo **Intel Arc (Battlemage e Alchemist)** no **Linux (Mesa ANV / vkd3d-proton)** e **Windows**, mantendo fidelidade visual 1:1 com o Xbox Series S / Series X.

> **Este repositório não contém arquivos, código ou assets de jogos.** Você precisa fornecer sua própria cópia do jogo. Projeto sem afiliação ou endosso da desenvolvedora ou publicadora.

---

## Principais Recursos (v1.0.1)

- **Detecção nativa Intel Arc (`0x8086`):** configuração automática no host D3D12 (`crates/larp-gpu/src/host.rs`) e nos scripts de lançamento (`linux/common.sh`, `linux/run.sh`, `bin/launch.ps1`).
- **Correção de exposição e iluminação (`LARP_EXPOSURE_WAIT`):** barreira de compute que elimina quadros brancos e estouro de exposição na série Battlemage (B580) e Alchemist.
- **Intel XeSS 2.x / 3.0 + XeFG (2x–4x) + XeLL nativos:** descoberta automática de `bin/xess/` (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`), configuração automática de `win11` no prefixo Wine/Proton e pausa automática de NVAPI Reflex enquanto o XeLL está ativo.
- **Estabilidade no Windows (`igc-default64.dll` / `0x887A0020`):** proteção SEH (`LARP_COMPILER_GUARD`) estendida ao compilador Intel (`igc-default64.dll`, `igc64.dll`, `igc-xe2-64.dll`), limite de workers IGC em sistemas com `<= 16 GB` de RAM, `tiles_after_copies` ativo no Windows nativo e swapchain triplo em toda Intel Arc.
- **Painel F10 Intel Light (Azul Intel):** menu in-game categorizado em 6 abas (**Tela**, **Upscaler**, **Frame Gen**, **Graficos**, **Avancado**, **Controles**), com troca de resolução ao vivo e tradução completa para **Português (PT-BR)** e **Inglês (EN)**.
- **Otimizações de shaders e CPU:**
  - Otimizações de wave-uniformity (`wave_uniform_mode`) e fast-paths de float (`LARP_HOST_FLOAT=1`) habilitados para Intel Arc.
  - `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` em todas as chamadas `RayQuery`, remoção de arrays `groupshared` write-only e deduplicação de `Barycentrics`.
  - `LARP_SUBRENDER_A2_FIRST=1`, `LARP_SUBRENDER_FAST_POP=1`, `LARP_DSTORAGE_WORKERS=5`, `x86-64-v3` (AVX2) e `fast-bcpack`.
- **Tuning Mesa ANV & VRAM:** recursos esparsos (`sparse`) habilitados, `MESA_SHADER_CACHE_MAX_SIZE=12G`, `MESA_DISK_CACHE_SINGLE_FILE=1`, `PROTON_USE_WINED3D=0` e `LARP_KEPT_MIPS_MB=640` (Linux) / `512` (Windows).
- **Correção de estabilidade (`+0x5297ac1`):** redireciona slots invalidados do pool de nós sob streaming intenso para o sentinela estático, corrigindo crashes aleatórios (`0xc0000005`).

---

## Tutorial — Windows

1. **Baixe o pacote `ArcLight-1.0.1-windows-intel.zip`** na aba [**Releases**](https://github.com/Negraummm/INTEL-LARP/releases) e extraia em uma pasta dedicada (ex.: `C:\IntelLight\`).
2. **Adicione as DLLs do Intel XeSS / XeFG / XeLL** (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`) dentro de `bin\xess\`.
3. **Execute `configure.cmd`** uma vez e selecione a pasta do jogo (contendo `game_scarlett_master.exe`).
4. **Inicie o jogo:**
   - Use **`series-s.cmd`** (recomendado para placas de **8–12 GB de VRAM**, como Intel Arc B580 / A750 / A770).
   - Use **`series-x.cmd`** para placas com **16 GB+ de VRAM**.
5. **Aguarde a compilação inicial de shaders** na primeira execução chegar a 100%.
6. Pressione **`F10`** dentro do jogo para abrir o Painel **Intel Light**, ajustar resolução, idioma (`pt-br` / `en`), **XeSS** e **XeFG (2x–4x)**.

*(Opcional: edite `options.ini` para ajustar `frame_rate` (`30`, `40`, `60`) e `stream_budget`.)*

---

## Tutorial — Linux (CachyOS / Arch / SteamOS — Mesa ANV + Proton)

### Pré-requisitos
- Driver Mesa ANV atualizado (Vulkan 1.3+ / 1.4).
- **Proton Experimental** ou **GE-Proton 11-16+** (o `linux/run.sh` seleciona automaticamente; evite `proton-cachyos-slr` de outubro por falha conhecida na compilação de pipelines).
- `umu-launcher` (`umu-run`), `curl`, `cabextract`, `sha256sum`.

### Passo a passo
1. **Baixe o pacote `ArcLight-1.0.1-linux-intel.zip`** na aba [**Releases**](https://github.com/Negraummm/INTEL-LARP/releases) e extraia (ex.: `~/Downloads/IntelLight/`).
2. **Adicione as DLLs do Intel XeSS / XeFG / XeLL** (`libxess.dll`, `libxess_fg.dll`, `libxell.dll`) em `bin/xess/` (ou `~/.local/share/larp/xess/`).
3. **Instale o compilador `d3dcompiler_47.dll` verificado (apenas na primeira vez):**
   ```bash
   bash linux/setup.sh --install-compiler
   bash linux/setup.sh --check
   ```
4. **Inicie o jogo:**
   ```bash
   bash linux/run.sh /caminho/para/pasta_do_jogo_ou_game_scarlett_master.exe
   ```
   Para reutilizar uma pasta de saves/configurações existente:
   ```bash
   LARP_LINUX_DATA="$HOME/.local/share/larp/data" bash linux/run.sh /caminho/para/pasta_do_jogo
   ```
5. **Atalho na Área de Trabalho (KDE / GNOME):** crie um arquivo `.desktop` com:
   ```ini
   Exec=/home/SEU_USUARIO/Downloads/IntelLight/linux/run.sh /caminho/para/game_scarlett_master.exe
   Path=/home/SEU_USUARIO/Downloads/IntelLight/linux
   ```
6. Pressione **`F10`** in-game para abrir o Painel **Intel Light** e configurar resolução, idioma (`pt-br` / `en`), **XeSS** e **XeFG**.

---

## Compilando a partir do código-fonte (Linux Cross-Build)

Requisitos: Rust (`rust-toolchain.toml` com target `x86_64-pc-windows-msvc`), `cargo-xwin`, `clang-cl`, `lld-link`, `llvm-lib` e `dxc` para Linux.

```bash
bash linux/build.sh --check-deps
LARP_DXC_JOBS=12 bash linux/build.sh
# Artefatos gerados:
#   target/x86_64-pc-windows-msvc/release/arclight.exe
#   target/shader-replace/
```

---

## Créditos e Licença

### Base do Projeto e Contribuidores
- **Intel Light 1.0.1** — mantido por **[Negraummm](https://github.com/Negraummm/INTEL-LARP)**.
- **[LarpCity](https://github.com/larpcity/larp)** (`GPL-3.0-or-later`) e toda a comunidade de contribuidores que tornaram a camada base possível.
- **[VIctory](https://github.com/Marvisak/VIctory)** por Marvisak e contribuidores (`GPL-3.0-or-later`).
- **[Darner](https://github.com/tyr0nsur/Darner)** e contribuidores (`GPL-3.0-or-later`).
- **[XCL](https://github.com/ivall/xcl)** por ivall e contribuidores (`GPL-2.0-only`) como referência comportamental.
- Contribuições específicas para Intel Arc & XeSS/XeFG: **emil-011** (`#1156` barreira de exposição Intel), **MaxiMaster3557** (`cnf-larp-arc-b580`), **MrEikka / jaxe** (`xefg`), **Sergey Aksenov (`@SergeAx`)** (`fast-bcpack`).

### Licença
Distribuído sob a licença **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. Consulte o arquivo [LICENSE](LICENSE) para mais detalhes.

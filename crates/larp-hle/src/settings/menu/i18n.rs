//! Full PT-BR / EN localization table for the F10 overlay menu.
//! All strings are pure printable ASCII (0x20..=0x7E) to match `overlay/font.rs`.

use larp_game::settings::When;

pub(super) fn pt() -> bool {
    crate::settings::is_pt_br()
}

pub(super) fn tr(en: &'static str, pt_br: &'static str) -> &'static str {
    if pt() { pt_br } else { en }
}

pub(super) fn value_text(raw: String) -> String {
    if !pt() {
        return raw;
    }
    if raw == "Game default" {
        return "Padrao do jogo".to_owned();
    }
    if raw == "Game Default (TAAU)" {
        return "Padrao do jogo (TAAU)".to_owned();
    }
    if raw == "title" {
        return "jogo".to_owned();
    }
    if let Some(rest) = raw.strip_prefix("default (") {
        return format!("padrao ({rest}");
    }
    if let Some(rest) = raw.strip_prefix("title (") {
        return format!("jogo ({rest}");
    }
    if let Some(deg) = raw.strip_suffix(" deg") {
        return format!("{deg} graus");
    }
    raw
}

pub(super) fn status_text(raw: String) -> String {
    if !pt() || raw.is_empty() {
        return raw;
    }
    if let Some(rest) = raw.strip_suffix(" answers.") {
        return format!("{rest} ativo.");
    }
    if raw == "now: borderless fullscreen" {
        return "ativo: tela cheia sem bordas".to_owned();
    }
    if raw == "now: windowed" {
        return "ativo: modo janela".to_owned();
    }
    if let Some(rest) = raw.strip_prefix("Active: ") {
        return format!("Ativo: {rest}");
    }
    if let Some(rest) = raw.strip_prefix("Paused ") {
        return format!("Pausado {rest}");
    }
    if raw.starts_with("Rain Fix unavailable.") {
        return "Correcao de chuva indisponivel nesta build.".to_owned();
    }
    raw
}

pub(super) fn when_desc(when: When, fallback: String) -> String {
    if !pt() {
        return fallback;
    }
    match when {
        When::Now => "Aplica imediatamente.".to_owned(),
        When::Reset => "Aplica agora: o jogo recria os recursos graficos.".to_owned(),
        When::Start(_) => "Aplica no proximo inicio do jogo (salvo em settings.ini).".to_owned(),
    }
}

pub(super) fn label(key: &str, fallback: &'static str) -> &'static str {
    if !pt() {
        return fallback;
    }
    match key {
        // Picture page (37 options)
        "resolution" => "Resolucao",
        "language" => "Idioma",
        "display_mode" => "Modo de janela",
        "hdr" => "HDR10",
        "frame_rate" => "Limite de FPS",
        "upscaler" => "Upscaler",
        "upscaler_mode" => "Modo do upscaler",
        "upscaler_sharpening" => "Nitidez do upscaler",
        "upscaler_sharpener" => "Filtro de nitidez",
        "ray_reconstruction" => "Ray Reconstruction",
        "neural_rendering" => "Neural Rendering (DLSS 5)",
        "neural_rendering_scale" => "Resolucao Neural Rendering",
        "frame_generation" => "Geracao de quadros",
        "frame_generator" => "Gerador de quadros",
        "reflex" => "NVIDIA Reflex",
        "frame_warp" => "Reflex 2 Frame Warp",
        "frame_warp_reach" => "Alcance Frame Warp",
        "texture_detail" => "Detalhe de texturas",
        "depth_of_field" => "Profundidade de campo",
        "first_person" => "Camera 1a pessoa",
        "first_person_fov" => "FOV 1a pessoa",
        "vignette" => "Vinheta",
        "aim_vignette" => "Vinheta de mira/veloc.",
        "dark_edges" => "Bordas escuras",
        "heat_haze" => "Distorcao de calor",
        "draw_scale" => "Escala de distancia",
        "crowd_density" => "Densidade de NPCs",
        "traffic_density" => "Densidade de trafego",
        "scaling_mode" => "Escala de render (jogo)",
        "taa" => "Anti-aliasing temporal",
        "motion_blur" => "Desfoque de movimento",
        "motion_blur_limit" => "Limite de motion blur",
        "motion_blur_scale" => "Forca de motion blur",
        "gamma" => "Gama",
        "sync_interval" => "Sincronizacao vertical",
        "rain_fix" => "Correcao de chuva (F10)",
        "panel_scale" => "Tamanho do overlay F9",
        // Untested / Advanced page (81 options)
        "desired_fps" => "FPS desejado",
        "directional_shadow_quality" => "Qualidade sombra solar",
        "global_illumination_quality" => "Iluminacao global (GI)",
        "graphics_quality_preset" => "Preset grafico do jogo",
        "lighting_quality" => "Qualidade da iluminacao",
        "local_shadow_quality" => "Qualidade sombras locais",
        "mirror_quality" => "Qualidade de espelhos",
        "particle_quality" => "Qualidade de particulas",
        "reflection_quality" => "Qualidade de reflexos",
        "subsurface_scatter_quality" => "Espalhamento subsuperf.",
        "tessellation" => "Tesselacao",
        "texture_quality" => "Qualidade de texturas",
        "volumetrics_quality" => "Qualidade volumetrica",
        "water_quality" => "Qualidade da agua",
        "async_compute_enabled" => "Compute assincrono",
        "alpha_transmission" => "Luz em superf. finas",
        "bvh_quality" => "Qualidade estrutura RT",
        "damage_models_enabled" => "Modelos de dano",
        "decal_quality" => "Qualidade de decalques",
        "decoration_resolution_shift" => "Desloc. text. decoracao",
        "deepsurface_quality" => "Qualidade superf. prof.",
        "directional_screen_space_shadow_quality" => "Sombras sol tela (SSS)",
        "fur_display_quality" => "Qualidade de pelos",
        "grass_lod" => "Distancia detalhe grama",
        "hair_gpu_memory_budget" => "Memoria GPU de cabelo",
        "hair_simulation_quality" => "Simulacao de cabelo",
        "lod_scale" => "Distancia de objetos",
        "tex_lod_scale_global" => "Dist. texturas global",
        "tex_lod_scale_mat_high" => "Dist. text. mat. alto",
        "tex_lod_scale_mat_med" => "Dist. text. mat. medio",
        "tex_lod_scale_mat_low" => "Dist. text. mat. baixo",
        "tex_lod_scale_buildings" => "Dist. text. predios",
        "tex_lod_scale_objects" => "Dist. text. objetos",
        "tex_lod_scale_hd" => "Dist. text. modelos HD",
        "tex_lod_scale_orphan_hd" => "Dist. text. HD isolados",
        "tex_lod_scale_lod" => "Dist. text. distantes",
        "tex_lod_scale_slod1" => "Dist. text. longe 1",
        "tex_lod_scale_slod2" => "Dist. text. longe 2",
        "tex_lod_scale_slod3" => "Dist. text. longe 3",
        "tex_lod_scale_slod4" => "Dist. text. longe 4",
        "small_cull_threshold" => "Corte objetos pequenos",
        "max_tex_upgrades_per_frame" => "Upgrades text./quadro",
        "texture_streaming_quality" => "Streaming de texturas",
        "lens_flares_screen_res_div_exponent" => "Resolucao lens flares",
        "ped_max_texture_quality" => "Limite text. pedestres",
        "ped_prop_max_texture_quality" => "Limite text. acess. NPC",
        "pom_quality" => "Qualidade POM",
        "rt_directional_shadows" => "Sombras sol Ray Tracing",
        "rt_local_shadows" => "Sombras locais RT",
        "rt_lod_light_shadows" => "Sombras luzes dist. RT",
        "rt_dynamic_shadows" => "Sombras dinamicas RT",
        "shadow_alpha_shadow_quality" => "Sombras transpar. qual.",
        "shadow_alpha_tinted_shadows" => "Sombras transp. color.",
        "shadow_grass_shadows" => "Sombras da grama",
        "shadow_long_shadows" => "Sombras longas",
        "shadow_particle_shadows" => "Sombras de particulas",
        "shadow_soft_shadows" => "Sombras suaves",
        "sharpen_intensity" => "Forca nitidez (avanc.)",
        "ssro_sample_count" => "Amostras SSRO tela",
        "transfer_queues_enabled" => "Filas de transferencia",
        "tree_quality" => "Qualidade de arvores",
        "tree_tessellation_enabled" => "Tesselacao de arvores",
        "imposter_quality" => "Qualidade de imposters",
        "vehicle_lod_bias" => "Vies detalhe veiculos",
        "vehicle_max_texture_quality" => "Limite text. veiculos",
        "vehicle_hd_count" => "Veiculos em alta def.",
        "volumetrics_lighting_quality" => "Iluminacao volumetrica",
        "volumetrics_raymarch_resolution_unclamped" => "Volumetricos res. total",
        "water_lighting_quality" => "Iluminacao da agua",
        "water_reflection_res_x" => "Largura reflexo agua",
        "water_reflection_res_y" => "Altura reflexo agua",
        "water_reflection_ssr" => "Reflexo SSR na agua",
        "water_simulation_quality" => "Simulacao da agua",
        "water_surface_wave_sim_quality" => "Simulacao ondas agua",
        "water_tessellation_quality" => "Tesselacao da agua",
        "weapon_max_texture_quality" => "Limite text. armas",
        "world_height_shadow_quality" => "Sombras mapa altura",
        "map_msaa" => "MSAA do mapa",
        "vrs_enabled" => "Shading taxa variavel",
        "timecycle_quality" => "Qualidade clima/horario",
        "manual_mip_bias" => "Vies manual de mipmap",
        _ => fallback,
    }
}

pub(super) fn about(key: &str, fallback: &'static str) -> &'static str {
    if !pt() {
        return fallback;
    }
    match key {
        // Picture page
        "resolution" => "Resolucao de saida do jogo (janela e back buffers). Aplica no proximo inicio e salva em settings.ini.",
        "language" => "Idioma deste menu F10: Ingles (en) ou Portugues Brasil (pt-br). Muda imediatamente.",
        "display_mode" => "Borderless: tela cheia sem bordas com Alt+Tab instantaneo. Windowed: modo janela com borda.",
        "hdr" => "Saida HDR10 (BT.2020 PQ). Requer HDR ativo no monitor; volta para SDR se indisponivel.",
        "frame_rate" => "Limite de FPS alvo do jogo e passo minimo do relogio interno.",
        "upscaler" => "Upscaler de imagem: XeSS (recomendado na Intel Arc), FSR, DLSS ou padrao do jogo.",
        "upscaler_mode" => "Qualidade do upscaler: quality, balanced, performance ou ultra_performance.",
        "upscaler_sharpening" => "Intensidade da nitidez apos o upscaler (0.0 a 1.0).",
        "upscaler_sharpener" => "Filtro de nitidez usado com o upscaler (rcas ou cas).",
        "ray_reconstruction" => "NVIDIA DLSS Ray Reconstruction (exclusivo placas NVIDIA RTX).",
        "neural_rendering" => "DLSS 5 Neural Rendering experimental (exclusivo placas NVIDIA RTX).",
        "neural_rendering_scale" => "Escala de resolucao do Neural Rendering (exclusivo NVIDIA RTX).",
        "frame_generation" => "Multiplicador de geracao de quadros (XeSS suporta 2x no Proton/Wine).",
        "frame_generator" => "Motor de geracao de quadros: XeSS (recomendado Intel Arc), FSR ou DLSS.",
        "reflex" => "NVIDIA Reflex baixa latencia (pausado automaticamente quando XeLL/XeFG esta ativo).",
        "frame_warp" => "NVIDIA Reflex 2 Frame Warp experimental (exclusivo placas NVIDIA RTX).",
        "frame_warp_reach" => "Alcance maximo em graus do Reflex 2 Frame Warp (exclusivo NVIDIA RTX).",
        "texture_detail" => "Nivel de detalhe de texturas em VRAM (full recomendado na Arc B580 12 GB).",
        "depth_of_field" => "Experimental. Off: remove o desfoque de profundidade de campo.",
        "first_person" => "Alterna camera em primeira pessoa (atalho F7).",
        "first_person_fov" => "Campo de visao horizontal (FOV) em primeira pessoa a 16:9.",
        "vignette" => "Experimental. Off: remove o escurecimento nos cantos da tela.",
        "aim_vignette" => "Experimental. Off: remove a vinheta ao mirar ou correr rapido.",
        "dark_edges" => "Experimental. Off: remove o gradiente escuro nas bordas da tela.",
        "heat_haze" => "Experimental. Off: desliga distorcao de calor mantendo ceu e atmosfera.",
        "draw_scale" => "Escala distancia de desenho de objetos e grama ao vivo para aliviar a CPU.",
        "crowd_density" => "Escala densidade de pedestres ao vivo (0% a 150%) para aliviar a CPU.",
        "traffic_density" => "Escala densidade de veiculos ao vivo (0% a 150%) para aliviar a CPU.",
        "scaling_mode" => "Escala interna de render do jogo (ignorada enquanto XeSS/FSR/DLSS esta ativo).",
        "taa" => "Anti-aliasing temporal nativo do jogo (0 desliga, >0 liga).",
        "motion_blur" => "Desfoque de movimento nativo do jogo.",
        "motion_blur_limit" => "Limite maximo do comprimento do desfoque de movimento (padrao: 16).",
        "motion_blur_scale" => "Intensidade do desfoque de movimento (padrao: 1).",
        "gamma" => "Gama da imagem (padrao do jogo: 15, equivalente a 2.4).",
        "sync_interval" => "Intervalo de VSync do jogo (so limita FPS quando o limite de FPS e 0).",
        "rain_fix" => "Padrao segue o launcher. On/Off sobrescreve imediatamente (missoes mantem clima proprio).",
        "panel_scale" => "Redimensiona o painel de desempenho F9 e seu texto na tela.",
        // Untested / Advanced page
        "desired_fps" => "Taxa de quadros desejada pelo escalonamento dinamico do jogo.",
        "directional_shadow_quality" => "Qualidade das sombras direcionais do sol.",
        "global_illumination_quality" => "Qualidade da iluminacao global (RTGI). Alterar afeta fidelidade 1:1.",
        "graphics_quality_preset" => "Preset geral de qualidade grafica do console.",
        "lighting_quality" => "Qualidade geral de iluminacao da cena.",
        "local_shadow_quality" => "Qualidade das sombras de luzes locais.",
        "mirror_quality" => "Qualidade de reflexos em espelhos.",
        "particle_quality" => "Qualidade de efeitos de particulas.",
        "reflection_quality" => "Qualidade dos reflexos (salvo para o proximo inicio).",
        "subsurface_scatter_quality" => "Qualidade do espalhamento subsuperficial (pele/folhagem).",
        "tessellation" => "Nivel de tesselacao geometrica.",
        "texture_quality" => "Qualidade de texturas (mantenha padrao para fidelidade 1:1).",
        "volumetrics_quality" => "Qualidade de neblina e iluminacao volumetrica.",
        "water_quality" => "Qualidade geral da agua.",
        "async_compute_enabled" => "Habilita uso de filas de compute assincrono pelo jogo.",
        "alpha_transmission" => "Transmissao de luz atraves de superficies finas/translucidas.",
        "bvh_quality" => "Qualidade da geometria na estrutura BVH de Ray Tracing.",
        "damage_models_enabled" => "Habilita deformacao e modelos de dano.",
        "decal_quality" => "Qualidade de decalques no cenario e veiculos.",
        "decoration_resolution_shift" => "Reducao de resolucao de texturas decorativas.",
        "deepsurface_quality" => "Qualidade de deformacao de superficies profundas (areia/lama).",
        "directional_screen_space_shadow_quality" => "Qualidade de sombras solares em espaco de tela.",
        "fur_display_quality" => "Qualidade de exibicao de pelos e penugem.",
        "grass_lod" => "Escala de distancia de detalhe da grama.",
        "hair_gpu_memory_budget" => "Orcamento de memoria GPU reservado para cabelos.",
        "hair_simulation_quality" => "Qualidade da simulacao fisica de cabelos.",
        "lod_scale" => "Escala de distancia de detalhe de objetos.",
        "tex_lod_scale_global" => "Escala global de distancia de detalhe de texturas.",
        "tex_lod_scale_mat_high" => "Escala de distancia de texturas para materiais altos.",
        "tex_lod_scale_mat_med" => "Escala de distancia de texturas para materiais medios.",
        "tex_lod_scale_mat_low" => "Escala de distancia de texturas para materiais baixos.",
        "tex_lod_scale_buildings" => "Escala de distancia de texturas para predios.",
        "tex_lod_scale_objects" => "Escala de distancia de texturas para objetos.",
        "tex_lod_scale_hd" => "Escala de distancia de texturas para modelos HD.",
        "tex_lod_scale_orphan_hd" => "Escala de distancia de texturas para modelos HD isolados.",
        "tex_lod_scale_lod" => "Escala de distancia de texturas para modelos distantes.",
        "tex_lod_scale_slod1" => "Escala de distancia de texturas distantes nivel 1.",
        "tex_lod_scale_slod2" => "Escala de distancia de texturas distantes nivel 2.",
        "tex_lod_scale_slod3" => "Escala de distancia de texturas distantes nivel 3.",
        "tex_lod_scale_slod4" => "Escala de distancia de texturas distantes nivel 4.",
        "small_cull_threshold" => "Tamanho minimo abaixo do qual objetos pequenos sao ocultados.",
        "max_tex_upgrades_per_frame" => "Maximo de upgrades de detalhe de textura por quadro.",
        "texture_streaming_quality" => "Qualidade do sistema de streaming de texturas.",
        "lens_flares_screen_res_div_exponent" => "Divisor de resolucao dos reflexos de lente (lens flares).",
        "ped_max_texture_quality" => "Qualidade maxima de texturas para pedestres.",
        "ped_prop_max_texture_quality" => "Qualidade maxima de texturas para acessorios de pedestres.",
        "pom_quality" => "Qualidade do Parallax Occlusion Mapping (relevo de superficies).",
        "rt_directional_shadows" => "Sombras solares por Ray Tracing.",
        "rt_local_shadows" => "Sombras de luzes locais por Ray Tracing.",
        "rt_lod_light_shadows" => "Sombras de luzes distantes por Ray Tracing.",
        "rt_dynamic_shadows" => "Sombras de objetos dinamicos por Ray Tracing.",
        "shadow_alpha_shadow_quality" => "Qualidade de sombras de superficies semitransparentes.",
        "shadow_alpha_tinted_shadows" => "Sombras coloridas em superficies semitransparentes.",
        "shadow_grass_shadows" => "Qualidade das sombras projetadas pela grama.",
        "shadow_long_shadows" => "Habilita sombras longas no cenario.",
        "shadow_particle_shadows" => "Habilita sombras projetadas por particulas.",
        "shadow_soft_shadows" => "Qualidade das sombras suaves.",
        "sharpen_intensity" => "Segunda forca de nitidez (avancado).",
        "ssro_sample_count" => "Numero de amostras de oclusao e reflexo em espaco de tela (SSRO).",
        "transfer_queues_enabled" => "Permite ao jogo usar filas dedicadas de transferencia.",
        "tree_quality" => "Qualidade visual das arvores.",
        "tree_tessellation_enabled" => "Habilita tesselacao geometrica nas arvores.",
        "imposter_quality" => "Qualidade de imposters (modelos distantes simplificados).",
        "vehicle_lod_bias" => "Vies de nivel de detalhe de veiculos.",
        "vehicle_max_texture_quality" => "Qualidade maxima de texturas de veiculos.",
        "vehicle_hd_count" => "Quantidade simultanea de veiculos em alto detalhe.",
        "volumetrics_lighting_quality" => "Qualidade da iluminacao nos efeitos volumetricos.",
        "volumetrics_raymarch_resolution_unclamped" => "Ray marching volumetrico sem limite de resolucao.",
        "water_lighting_quality" => "Qualidade da iluminacao na agua.",
        "water_reflection_res_x" => "Largura da textura de reflexo da agua.",
        "water_reflection_res_y" => "Altura da textura de reflexo da agua.",
        "water_reflection_ssr" => "Reflexos em espaco de tela (SSR) na superficie da agua.",
        "water_simulation_quality" => "Qualidade da simulacao fisica da agua.",
        "water_surface_wave_sim_quality" => "Qualidade da simulacao de ondas na superficie da agua.",
        "water_tessellation_quality" => "Qualidade da tesselacao da agua.",
        "weapon_max_texture_quality" => "Qualidade maxima de texturas de armas.",
        "world_height_shadow_quality" => "Qualidade de sombras de mapa de altura do mundo.",
        "map_msaa" => "Antisserrilhamento MSAA do mapa.",
        "vrs_enabled" => "Habilita Variable-Rate Shading (VRS).",
        "timecycle_quality" => "Qualidade dos efeitos de ciclo de dia/noite e clima.",
        "manual_mip_bias" => "Vies manual de mipmap (<0 mais nitido, >0 mais suave).",
        _ => fallback,
    }
}

pub(super) fn bind_label(key: &str, fallback: &'static str) -> &'static str {
    if !pt() {
        return fallback;
    }
    match key {
        "MoveUp" => "Frente / Acelerar",
        "MoveDown" => "Tras / Frear",
        "MoveLeft" => "Esquerda",
        "MoveRight" => "Direita",
        "Sprint" => "Corrida auto (opcional)",
        "RT" => "Atirar / Gatilho Dir (RT)",
        "LT" => "Mirar / Gatilho Esq (LT)",
        "A" => "Correr / Confirmar (A)",
        "B" => "Recarregar / Voltar (B)",
        "X" => "Pular / Corpo a corpo (X)",
        "Y" => "Entrar / Sair veiculo (Y)",
        "LB" => "Roda de armas (LB)",
        "RB" => "Cobertura / Tiro carro (RB)",
        "LS" => "Agachar / Trem pouso (LS)",
        "RS" => "Olhar para tras (RS)",
        "Focus" => "Foco / Especial (LS+RS)",
        "Menu" => "Pausa / Menu (Start)",
        "View" => "Mapa / Camera (View)",
        "DpadUp" => "D-Pad Cima (Celular)",
        "DpadDown" => "D-Pad Baixo (Nav. rapida)",
        "DpadLeft" => "D-Pad Esquerda",
        "DpadRight" => "D-Pad Direita / Interagir",
        "Horn" => "Buzina",
        "Handbrake" => "Freio de mao (A)",
        "AircraftYawLeft" => "Aviao guinada Esq (X)",
        "AircraftYawRight" => "Aviao guinada Dir (B)",
        "AircraftPitchForward" => "Aviao inclinar frente",
        "AircraftPitchBack" => "Aviao inclinar tras",
        "AircraftGear" => "Trem de pouso (LS)",
        "Headlights" => "Farol do veiculo",
        "QuickThrow" => "Arremesso rapido / Detonar",
        "SwitchShoulder" => "Trocar ombro (mirando)",
        "Dive" => "Mergulhar nadando",
        "VehicleAim" => "Mirar do veiculo",
        "RightStickMouse" => "Mouse -> Analogico Dir",
        "LookUp" => "Analogico Dir Cima",
        "LookDown" => "Analogico Dir Baixo",
        "LookLeft" => "Analogico Dir Esquerda",
        "LookRight" => "Analogico Dir Direita",
        _ => fallback,
    }
}

pub(super) fn bind_about(key: &str, fallback: &'static str) -> &'static str {
    if !pt() {
        return fallback;
    }
    match key {
        "MoveUp" => "Anda para frente a pe e acelera veiculos com Direcao no teclado ligada.",
        "MoveDown" => "Anda para tras a pe e freia/da re em veiculos.",
        "MoveLeft" => "Move para a esquerda / vira o veiculo para a esquerda.",
        "MoveRight" => "Move para a direita / vira o veiculo para a direita.",
        "Sprint" => "Tecla opcional dedicada de corrida automatica.",
        "RT" => "Disparo / acelerador no gatilho direito.",
        "LT" => "Mira / freio no gatilho esquerdo.",
        "A" => "Botao A do Xbox: correr, nadar rapido e confirmar nos menus.",
        "B" => "Botao B do Xbox: recarregar arma e cancelar/voltar.",
        "X" => "Botao X do Xbox: pular, escalar, corpo a corpo e trocar arma no carro.",
        "Y" => "Botao Y do Xbox: entrar ou sair de veiculos.",
        "LB" => "Botao LB do Xbox: abrir roda de armas e equipamentos.",
        "RB" => "Botao RB do Xbox: cobertura e disparo de veiculo.",
        "LS" => "Agachar a pe (Shift/Ctrl inclinam na moto/carro).",
        "RS" => "Clique do analogico direito: olhar para tras.",
        "Focus" => "Pressiona LS + RS simultaneamente (habilidade especial).",
        "Menu" => "Abre o menu de pausa do jogo.",
        "View" => "Abre o mapa; F7 alterna camera em primeira pessoa.",
        "DpadUp" => "D-Pad Cima / abre o celular.",
        "DpadDown" => "Segure para navegacao rapida; Espaco alterna cameras.",
        "DpadLeft" => "D-Pad Esquerda / menu de veiculo.",
        "DpadRight" => "D-Pad Direita / interacao de contexto.",
        "Horn" => "Toca a buzina enquanto dirige.",
        "Handbrake" => "Freio de mao em veiculos terrestres (barcos mantem pulo no Espaco).",
        "AircraftYawLeft" => "Guinada a esquerda em aeronaves.",
        "AircraftYawRight" => "Guinada a direita em aeronaves.",
        "AircraftPitchForward" => "Abaixa o nariz da aeronave.",
        "AircraftPitchBack" => "Levanta o nariz da aeronave.",
        "AircraftGear" => "Recolhe ou baixa o trem de pouso da aeronave.",
        "Headlights" => "Liga ou desliga os farois do carro.",
        "QuickThrow" => "Arremesso rapido mirando e detonacao de explosivos.",
        "SwitchShoulder" => "Alterna o ombro da camera enquanto mira a pe.",
        "Dive" => "Mergulha debaixo d'agua enquanto nada.",
        "VehicleAim" => "Mira nativa de carro/barco sem frear ou abrir a roda de armas.",
        "RightStickMouse" => "Segure para usar o mouse como analogico direito 360 (minigames).",
        "LookUp" => "Analogico direito para cima no teclado (minigames).",
        "LookDown" => "Analogico direito para baixo no teclado (minigames).",
        "LookLeft" => "Analogico direito para esquerda no teclado (minigames).",
        "LookRight" => "Analogico direito para direita no teclado (minigames).",
        _ => fallback,
    }
}

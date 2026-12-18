# Engine

Simulador de motores em 3D, em Rust, com [raylib](https://www.raylib.com/) e um ECS ([hecs](https://github.com/Ralith/hecs)).
Os motores são montados peça por peça a partir de especificações, e cada peça é um modelo de voxel desenhado com
sombreamento em faixas e contorno, no estilo de quadrinhos.

## Motores

O catálogo tem cinco famílias, todas configuráveis pela interface:

| Família | Padrão | Print |
|---|---|---|
| Inline (`line`) | 4 cilindros | ![inline](docs/images/line.png) |
| V (`v`) | V8 | ![v](docs/images/v.png) |
| VR (`vr`) | VR6 | ![vr](docs/images/vr.png) |
| W (`w`) | W12 (2 × VR6) | ![w](docs/images/w.png) |
| Rotativo (`rotary`) | 2 rotores (Wankel) | ![rotary](docs/images/rotary.png) |

Com turbo e supercharger (o turbo recebe os gases de escape; o supercharger é movido por correia no virabrequim):

| Inline 4 com turbo | V8 com turbo e supercharger |
|---|---|
| ![inline turbo](docs/images/line_turbo.png) | ![v8 twincharged](docs/images/v_twincharged.png) |

Os números de FPS que aparecem nos prints vêm de uma máquina sem placa de vídeo (renderização por software) e não
dizem nada sobre o desempenho do projeto.

## Como rodar

Precisa de Rust (edição 2024, ver `Cargo.toml`).

```sh
cargo run --release                # inline de 4 cilindros
cargo run --release -- v 8         # família e número de cilindros (ou de rotores)
cargo run --release -- rotary 3
```

A linha de comando é `[line|v|vr|w|rotary] [cilindros ou rotores]`; o que não valer cai no padrão.

## Controles

| Tecla | Ação |
|---|---|
| ↑ / ↓ | rotação (RPM) |
| espaço | pausa |
| arrastar com o botão esquerdo | orbita a câmera |
| roda do mouse | zoom |
| w / s | acelerador |
| r | volta a câmera |
| t / p | escolhe o motor e o parâmetro |
| ← / → | muda o valor do parâmetro escolhido |
| esc | sai |

Os mesmos controles aparecem no painel `CONTROLS` da tela.

## O que tem

- **Configurador:** cilindros, diâmetro, curso, biela, taxa de compressão, boost do turbo e do supercharger (e raio,
  excentricidade e largura no rotativo). A ordem de ignição e o intervalo entre explosões são calculados.
- **ECU:** cilindrada, torque, potência, BMEP, pressão no coletor, consumo de ar e de combustível, mistura, temperatura
  do ar de carga e curvas de torque e potência. O modelo está em `src/ecu/`.
- **Dados em TOML:** `data/engines`, `data/rotors` e `data/ecu/tune.toml`. Cada número tem uma entrada em `[provenance]`
  dizendo se veio de uma fonte (`source:`), se é escolha do modelo (`model:`) ou se veio de memória (`memory:`), e um
  teste exige essa entrada.
- **Modelos de voxel:** `assets/models/*.vox`, gerados por `tools/make_models.py` (Python 3) e desenhados com malha de
  faces juntas e instanciamento por tipo de peça.

## Limites

Os valores da ECU são escolhas do modelo, **não** foram calibrados contra motores reais. Não há mapa de compressor,
wastegate, atraso do turbo, nem embreagem ou desvio do supercharger. Os tubos são segmentos retos com cantos
chanfrados. Veja `docs/arquitetura.md` e `docs/levantamento-motores.md` para os detalhes e as fontes.

## Testes

```sh
cargo test
cargo clippy --all-targets
```

## Documentação

- [`docs/arquitetura.md`](docs/arquitetura.md): como o projeto está organizado.
- [`docs/levantamento-motores.md`](docs/levantamento-motores.md): levantamento dos motores.

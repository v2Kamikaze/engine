# Arquitetura

Simulador de motores em Rust com ECS (`hecs`) e `raylib`. A ideia central é uma **esteira de
montagem**: cada motor é uma entidade independente, montada em estações com as peças que só ele usa.
O resto do programa (ECS, vistas, interface) não sabe qual motor foi montado.

## Mapa das pastas

```text
src/
  main.rs            janela, laço principal e teclas (usa a biblioteca `engine`)
  lib.rs             declara os módulos; é a API pública da biblioteca
  library.rs         linhas de montagem já construídas (cache por configuração)
  ecu/               tudo o que a central do carro calcula; sem raylib nem hecs
    cycle.rs           Cycle e Stroke: tempo do ciclo a partir da fase (4 tempos e rotativo)
    firing/            ignição: o que cada motor declara e o que resulta (ver "Ignição")
      spec.rs            FiringSpec: ordem publicada ou virabrequim, e o cálculo do plano
      plan.rs            FiringPlan: fases, ordem, intervalos, divisão de moente
      basis.rs           Basis: de onde vem a declaração (fonte ou modelo)
      geometry.rs        FiringGeometry: eixos e moentes que o cálculo precisa
    ignition.rs        quando a vela faísca (começo da expansão, janela de 40°)
    revs.rs            RPM: marcha lenta, corte na linha vermelha, RPM da animação
  ecs/               núcleo ECS, sem conhecer tipos de motor
    components.rs      dados puros: Frame, CrankPin, Cylinder, CamLobe, Valve, Engine, PartOf...
    systems/           kinematics (giro, biela, fase, comandos, válvulas) e o gás:
      gas.rs             regras comuns do gás (estados, limite, entrada) e o trait ChamberSpace
      piston_gas.rs      o gás do cilindro (uma implementação de ChamberSpace)
      rotary_gas.rs      o gás da câmara do rotativo (a outra)
      rng.rs             gerador pseudoaleatório
  data/              leitura dos arquivos de dados (engines.rs, rotors.rs)
  parts/             peças que mais de um motor usa (Spec + spawn)
    geometry.rs        Geometry (builder): diâmetro, curso, biela, folga
    block.rs crank.rs cylinder.rs piston.rs
    head/              head_part.rs (trait), valvetrain.rs (mecanismo comum), direct_2v.rs
  assembly/          a esteira
    line.rs            AssemblyLine e o builder (seções, estações, ignição)
    station.rs         trait Station e Product (o que cada estação precisa e entrega)
    stations/          virabrequim, cilindros, bloco, pistões, cabeçotes
    context.rs         BuildContext: o que as estações compartilham durante a montagem
    slot.rs            CylinderSlot: a "planta" de um cilindro (moente, bancada, ângulo)
    design.rs          EngineDesign, ParamSpec, Params, EngineConfig
    registry.rs        Registry: os tipos de motor disponíveis
    engine.rs          despawn_engine
  engines/           um motor por pasta
    catalog.rs         registry(): a lista de motores
    common.rs          trait Reciprocating e o que os motores de pistão compartilham
    <motor>_engine/    design.rs (tipo, contagens, ignição, EngineDesign), builder.rs (a função
                       com a função de montagem) e tests.rs; vr_engine/ ainda tem shared_head.rs
    tests.rs           testes de todo motor e toda contagem válida
  ui/                interface 2D sobre a simulação, sem regra de motor
    widgets.rs hud.rs configurator.rs
  view/              só desenha: palette.rs, gauge.rs (medidor de RPM), combustion.rs e iso/ (3D com peças de voxel):
                     assets.rs (carrega os .vox e o shader), painter.rs (peça ao longo de um
                     cilindro, de um eixo ou entre dois pontos), scene.rs (componentes -> peças),
                     camera.rs (orbital), matrix.rs,
                     voxel_mesh.rs (lê o .vox e junta as faces dos voxels numa malha só)
assets/
  models/            .vox: cylinder, half_tube, cube, piston, lobe (gerados por tools/make_models.py)
  shaders/           lit.vs e lit.fs: luz direcional simples sobre a cor do voxel
tools/               make_models.py, voxel.py: escrevem os .vox (podem ser trocados por modelos
                     feitos à mão no MagicaVoxel, com o mesmo nome)
examples/            model_viewer.rs: confere um .vox
```

## A esteira

```text
EngineDesign ──build(Params)──▶ AssemblyLine ──assemble(world)──▶ entidade Engine
(um por tipo de motor)          (estações em ordem)                + peças com PartOf
```

* **`EngineDesign`** é um tipo de motor. Declara os parâmetros (`ParamSpec`: chave, rótulo,
  faixa, passo, padrão) e monta a linha a partir dos valores (`Params`). Cada motor tem também um
  uma função de montagem simples, por exemplo `w_engine(12, Geometry::default())`, que devolve a
  `AssemblyLine`.
* **`AssemblyLine`** tem duas seções: a **parte de baixo** (virabrequim, cilindros, bloco,
  pistões) e a **parte de cima** (cabeçotes, válvulas, comandos), nessa ordem, porque a de cima
  se apoia na de baixo.
* **`Station`**: cada estação cria um tipo de peça e declara o que precisa já estar montado
  (`needs`) e o que passa a entregar (`provides`), em termos de `Product`. A ordem é validada ao
  **construir** a linha (`BuildError::MissingProduct`), não ao rodar.
* A **ignição** é calculada uma vez, ao construir a linha, a partir da `FiringSpec` que o motor
  declara; as estações consomem o plano (fases dos moentes e voltas do ciclo).
* **`assemble`** cria a entidade `Engine` e roda as estações. Toda peça criada recebe
  `PartOf(motor)`. Vários motores convivem no mesmo `World` e `despawn_engine` remove um sem tocar
  nos outros (peças e partículas de gás incluídas). Se uma estação falha, o que já foi montado é
  removido.
* **`Registry`** reúne os `EngineDesign`. A interface o percorre sem conhecer nenhum motor.

### Peças de cada motor

Uma peça exclusiva de um motor mora no módulo dele e entra na esteira pela estação:

| Motor | Cabeçote | Virabrequim | Ignição |
|---|---|---|---|
| em linha | `Direct2ValveHead` (parts) | uma manivela por cilindro | ordem publicada |
| V | `Direct2ValveHead` (parts) | moentes compartilhados, bancadas deslocadas | virabrequim declarado |
| VR | `SharedVrHead` (`vr_engine`) | uma manivela por cilindro | ordem |
| W | `SharedVrHead`, um por bloco | moentes divididos | ordem do modelo |

O W não usa o cabeçote do em linha, e o em linha não usa o do VR. Um motor com mecanismo
diferente (rotativo) não usaria `CrankshaftStation` nem pistões: teria as próprias estações.

## Como acrescentar um motor

1. Crie `engines/<nome>_engine/mod.rs` com uma `struct` que implementa `EngineDesign` (id,
   rótulo, descrição, `params()` e `build`) e uma função de montagem.
2. No `build`, monte a linha: `AssemblyLine::builder(nome).slots(..).firing(..)` e as estações das
   duas seções. Use as estações existentes com as peças do seu motor, ou crie estações novas em
   `assembly/stations/` ou no próprio módulo do motor (implementando `Station`).
3. Peças exclusivas ficam no módulo do motor (como `shared_head.rs`); as comuns vão para `parts/`.
4. Registre em `engines::registry()`. A interface mostra o botão e os controles dos parâmetros
   sozinha.

Outros pontos de extensão: novo ciclo (2 tempos, Atkinson) é uma variante em `ecu/cycle.rs::Cycle`;
nova peça compartilhada vai em `parts/`. Os testes de `engines/mod.rs` passam a cobrir o motor novo
automaticamente (ignição, simulação e tempo de montagem).

## Ignição

Não há solucionador genérico: a ignição é do motor (e do cabeçote), então cada motor a **declara**
(`FiringSpec`) e `ecu/firing/` só calcula o que resulta. Num 4 tempos o ciclo tem 720°, e cada cilindro
tem uma fase (o ângulo do moente) e uma volta do ciclo (0 ou 1, que o comando decide).

* `FiringSpec::Order`: a ordem de ignição publicada, com disparos uniformes. As fases dos moentes
  saem da ordem. Se cilindros do mesmo moente exigem fases diferentes, o moente fica **dividido**
  (W8 e W12) e o plano informa o tamanho.
* `FiringSpec::Crank`: o virabrequim dado (fase de cada moente e volta de cada cilindro). Os
  intervalos saem dele e podem ser irregulares.

Cada declaração leva um `Basis`: `Reference` quando a ordem ou os intervalos resultantes coincidem
com uma fonte consultada, e `Model` quando é escolha do modelo. A interface mostra qual.

| Motor | Declaração | Base |
|---|---|---|
| em linha 1, 2, 3, 4, 5, 6 | ordem 1, 1-2 (uniforme), 1-2-3, 1-3-4-2, 1-2-4-5-3, 1-5-3-6-2-4 | `Reference` (Wikipedia, "Firing order") |
| V2 a 90° | um moente; 270°/450° | `Reference` ("V-twin") |
| V6 a 90° | três moentes a 120°; 90°/150° | `Reference` ("Firing order") |
| V8 a 90° | cross-plane; 90° no total, 180-90-180-270° por bancada | `Reference` nos intervalos ("Crossplane"); as fases dos moentes são do modelo |
| VR6 | ordem 1-5-3-6-2-4, 120° | `Reference`, mas a numeração dos cilindros é nossa (a fonte não diz) |
| VR5 | ordem 1-2-4-5-3 | `Model` |
| W8, W12, W16 | ordens uniformes, moente dividido onde precisa | `Model` (as fontes só dizem que os moentes são divididos ou deslocados) |

Os testes de cada motor conferem esses intervalos. Para o V2, o V6 e o V8 há poucas soluções de
voltas do ciclo que cumprem os intervalos (2, 2 e 8), e uma delas está em `data/engines/v.toml`.

## Dados dos motores

Os números de ignição e os ângulos ficam em `data/engines/*.toml` (em linha, V, VR e W) e os do rotor
em `data/rotors/*.toml`, embutidos no binário com `include_str!`; `src/data/` os lê (`serde` + `toml`).
Cada entrada de ignição traz `basis` e `source`, e os testes de `src/data/tests.rs` exigem que a fonte
diga `model:` exatamente quando `basis = "model"`, que as contagens do arquivo sejam as do motor e que
cada número do rotor tenha origem em `docs/origem-dos-dados.md`. Para um motor ou contagem novos, acrescente a entrada no TOML
(com a fonte) e a contagem em `CYLINDERS`.

## Gás

`ecs/systems/gas.rs` tem as regras que valem para qualquer câmara (a mistura fresca queima na
expansão, o queimado vira "gasto" no escape, as sobras somem na admissão, limite por câmara e entrada
por pulsos). O que depende da forma da câmara é um `ChamberSpace`: `PistonSpace` (cilindro) e
`RotarySpace` (rotor). Um tipo novo de câmara implementa o trait e entra em `gas::step`.
Testes: `engines/gas_tests.rs` (limites, ausência de mistura fresca na expansão, esvaziamento no
escape) e os de `gas.rs` (regras).

## Som removido

O som sintetizado (módulo `audio/`: pulsos de disparo seguindo o plano de ignição e o RPM real, em
8 bits) existiu nos commits `fc913c7` e `60bff68`; foi removido por enquanto e dá para recuperá-lo dali.
No WSL ele precisava do pacote `libpulse0`.

## ECU: medidas e cilindrada

`ecu/specs.rs` calcula, só das medidas do motor, a cilindrada (`π/4 · diâmetro² · curso · cilindros`;
no rotativo `3√3 · R · e · b` por rotor, mais as convenções 2x e 3x), o volume da câmara que dá a
relação de compressão, o volume do cilindro em cada ângulo do virabrequim (biela-manivela), a razão
biela/raio da manivela e a velocidade média do pistão (`2 · curso · rpm`). Diâmetro, curso, comprimento
da biela e relação de compressão são parâmetros de todo motor de pistão; raio R, excentricidade e,
largura e compressão são parâmetros do rotativo. A linha de montagem leva o `Specs` (`line.specs()`)
e o painel SPECS da interface o mostra. A biela não entra na cilindrada, só na razão e na cinemática.

Conferência: os testes comparam a fórmula com contas independentes (à mão, e a área real da câmara do
rotativo ao longo do giro), e confirmam que toda combinação permitida de R e e mantém o rotor dentro da
carcaça. A relação de compressão é um valor do modelo (não muda o desenho: a folga visual do cabeçote
é fixa). Ainda não há torque, potência, pressão no coletor nem mistura: precisam de dados empíricos.

## ECU: torque e potência

`ecu::performance` calcula, de RPM e borboleta (`w`/`s`), o ponto de operação: pressão do coletor
(MAP), vazão de ar e de combustível, mistura (lambda), pressões médias e torque/potência. O caminho:

1. MAP: da borboleta fechada (cai com o RPM, porque o ar vem de uma passagem fixa) à toda aberta.
2. Ar por ciclo `m = ρ·VE·V`, com `ρ = MAP/(R·T)` e `V` a cilindrada (no rotativo, a geométrica, 1 combustão por volta).
3. Combustível `m/(14,7·λ)`; trabalho `W = η·m_comb·PCI`, com `η = fator·(1 − CR^(1−γ))`.
4. `BMEP = IMEP − PMEP − FMEP`; `torque = BMEP·V/(2π·voltas por ciclo)` (4π no pistão, 2π no rotativo); `P = torque·ω`.

Só os passos 2, 3 e 4 são identidades; **eficiência volumétrica, fator de rendimento, atrito, lambda
e MAP são escolhas do modelo** (`data/ecu/tune.toml`; a origem de cada número, `source:`,
`model:` ou `memory:`, está em `docs/origem-dos-dados.md` e é exigida por teste). Nenhum foi calibrado contra a curva de um motor real.
**Turbo** (parâmetro `boost`, 0,0 a 2,0 bar, em todos os motores; 0 = aspirado): com a borboleta
aberta, o coletor sobe de `wot` até `atmosfera + pressão` entre `spool_start` e `spool_full` RPM. O ar
sai do compressor aquecido (`T2 = T1·(1 + (PR^((γ−1)/γ) − 1)/η_c)`), o intercooler devolve parte, e
isso entra na densidade. O escape ganha contrapressão (`PMEP`), e a detonação tira rendimento
`knock_slope·CR·(PR−1)`: mais compressão com a mesma pressão rende menos. O compressor não rouba potência do eixo.
O turbo também aparece: `assets/models/turbo.vox` (compressor, cubo e turbina, gerado em `tools/make_models.py`)
e `turbo_wheel.vox` (a roda do compressor, que gira mais rápido quanto mais pressão); a estação
`TurbochargerStation` é acrescentada pela própria linha quando `boost > 0`, e a vista (`view/iso/turbo.rs`)
o põe ao lado do motor. A câmera agora enquadra o motor na área livre entre os painéis (`Layout::engine_fit`).

**Supercharger** (parâmetro `supercharger`, 0,0 a 1,0 bar, em todos os motores): compressor movido pelo
virabrequim por correia. Fica em série depois do turbo (`PR_total = PR_turbo · PR_sc`), sopra desde a
marcha lenta (sem atraso), e o que ele gasta sai do eixo: `m·cp·T·(PR^((γ−1)/γ) − 1)/(η_s·η_transmissão)`,
descontado da BMEP (`blower drag` no painel). Com a borboleta fechando, o ar volta por um desvio e o
supercharger deixa de comprimir. Não passa pelo escape, então não cria contrapressão (e, com o coletor
acima da atmosfera, o bombeamento fica a favor). No 3D (`view/iso/supercharger.rs`): polia no nariz do
virabrequim, correia até a polia dele e o corpo (`supercharger.vox`, `supercharger_pulley.vox`); o corpo
a correia é a única ligação mecânica com o motor.

**Tubulação** (`view/iso/plumbing.rs`): o escape sai das pontas dos coletores de escape (cobre; no rotativo, dos canais de
escape de cada rotor) para a **entrada da turbina**, que é movida por esses gases, e dela segue o escapamento. O ar
entra pelo filtro na boca do compressor, vai ao supercharger (se houver) e dali ao intercooler e às pontas dos
coletores de admissão. O supercharger só recebe ar. Os tubos sobem, **passam por cima do cabeçote** e descem no destino (o escape num nível, o ar um pouco mais alto), em
ângulo reto, com os cantos chanfrados e flanges. O ar do turbo desce na entrada (em cima) do supercharger, que sai pelo
lado do motor e sobe ao intercooler, um bloco plano sobre o motor (como um top-mount); do intercooler o ar desce às
pontas do coletor de admissão. A turbina e o compressor recebem e entregam por cima.

O painel PERFORMANCE mostra os números e as curvas de torque e potência, com o RPM de agora marcado.

## Interface responsiva

A janela pode ser redimensionada (mínimo 900x700, `ui::MIN_WINDOW`). `ui/layout.rs` calcula a posição de
cada painel a cada quadro a partir do tamanho da janela (`Layout::new`): configurador na coluna da
esquerda com a altura toda, controles em cima à direita, título no meio (o nome encolhe até caber),
RPM e medidor embaixo à direita, linha do tempo embaixo no meio, e o motor centrado no que sobra.
Configurador, HUD, câmera e o teste de "mouse sobre a interface" usam o mesmo `Layout`, sem constantes
de posição. Os testes conferem que, em vários tamanhos, nenhum painel se sobrepõe nem sai da janela.

## Desempenho da vista 3D

O carregador de `.vox` do raylib gera 2 triângulos para cada face exposta de cada voxel. `voxel_mesh.rs`
junta as faces vizinhas do mesmo plano e da mesma cor (*greedy meshing*): os 7 modelos passaram de
22224 para 4492 triângulos (de 832 para 84 no cilindro, de 9488 para 1616 no rotor). Os testes conferem
que a malha cobre exatamente as faces expostas, com a mesma cor, de frente para fora, e que a contagem
de faces do leitor bate com o que o raylib gerava. Medido em release: sem GPU (`llvmpipe`) o desenho do
inline 4 foi de 12,9 para 2,9 ms e o do W16 de 46 para 9,5 ms (59 FPS nos dois); com a GPU (`D3D12`),
0,8 e 2,6 ms. No WSL a GPU só é usada com `GALLIUM_DRIVER=d3d12`.

## Parâmetros

Todo motor alternativo declara `cylinders`, `bore` (diâmetro) e `stroke` (curso); o resto do
mecanismo vem de `Geometry::standard()`. O configurador desenha um controle para cada parâmetro que
o motor declara. Os cilindros só aceitam as contagens de motores que existiram nas fontes
consultadas (`Domain::Values`); diâmetro e curso são faixas (`Domain::Range`).

| Motor | Cilindros | Ângulo |
|---|---|---|
| em linha | 1, 2, 3, 4, 5, 6 | — |
| V | 2, 6, 8 | 90° |
| VR | 5, 6 | 15° entre colunas |
| W | 8, 12, 16 | 72° entre blocos (90° no W16) |

Diâmetro de 64 a 86 mm e curso de 60 a 90 mm, de 2 em 2 (limites escolhidos para os blocos
caberem no espaçamento entre moentes da vista isométrica).

Ficaram de fora, por enquanto, motores reais sem dados suficientes nas fontes consultadas: em linha
de 8 cilindros, V4, V10, V12, VR com outras contagens e flat/boxer.

⚠️ O que é só do modelo: as fases dos moentes do V8, as ordens do VR5 e dos W, a divisão de moente
dos W, o cabeçote do VR6 (só a versão de 24 válvulas, de comandos compartilhados, está modelada) e a
numeração dos cilindros dos motores em V.

## Interface

* Tudo numa tela só: o motor roda ao fundo e **muda na hora** conforme o configurador.
* **Configurador** (painel à esquerda): botões de tipo (um por `EngineDesign` do registro), um
  controle `-`/`+` por parâmetro, a ordem de ignição, o ritmo, o moente dividido e, embaixo, a
  linha do tempo dos 720°. Teclas: `T` tipo, `P` parâmetro, esquerda/direita valor.
* **RPM** (`ecu/revs.rs`): o medidor e o HUD mostram o RPM real (marcha lenta 800 a linha vermelha 7000, escolha do modelo); a cena gira num RPM comprimido (200 a 1200), com o fator mostrado no HUD.
* **HUD**: título, controles, legenda das válvulas e RPM. Clicar nos painéis não gira a câmera.
* Linha de comando opcional: `cargo run -- [line|v|vr|w|rotary] [cilindros ou rotores]`.
* Os textos são só ASCII porque a fonte padrão do raylib não tem acentos.

## Importações

`mod.rs` não tem implementação: só documenta, declara os arquivos (`mod x;`) e reexporta o que é público
(`pub use x::Nome;`). O código mora em arquivos com nome do que fazem.

Cada módulo reexporta o que os outros usam (`pub use` no `mod.rs`), então importa-se como em JS:
`use crate::parts::{Geometry, Direct2ValveHead}` em vez de seguir os arquivos. Cada arquivo tem um
único `use crate::{...}` agrupado. O prefixo `crate::` é obrigatório dentro de um mesmo crate;
`main.rs` usa a biblioteca como `engine::...`.

## Verificação

`cargo test` roda: o solucionador, a regra e a planta de cada motor, e para **todo motor e toda
contagem válida** a montagem, a ignição (um cilindro por vez), uma simulação que mede o ângulo real
de cada disparo, o tempo de montagem, a independência entre motores no mesmo mundo e a validação da
ordem das estações.

## Motor rotativo (Wankel)

Não é um motor de pistão com outra planta: não tem cilindros, pistões, bielas nem cabeçotes, então
usa as próprias estações e componentes (`engines/rotary_engine`).

* **Estações:** `EccentricShaftStation` (o eixo) e `RotorsStation` (um `WankelRotor` por rotor e uma
  `Chamber` por face). `AssemblyLine::units("rotor", n)` troca "cylinders" por "rotors" no título.
* **Geometria** (`ecs/wankel.rs`, `RotorShape`): o centro do rotor anda num círculo de raio `e` em
  volta do eixo e o rotor gira 1/3 do eixo; os apexes ficam na carcaça `R·e^{iu} + e·e^{3iu}`.
  Os números (`R = 105`, `e = 15`, largura 80, a flecha das faces, portas, velas e engrenagens) estão
  em `data/rotors/mazda_13b.toml`; a origem de cada um (`source:`, `model:` ou `memory:`) está em
  `docs/origem-dos-dados.md`, e um teste exige uma origem para cada número. Um teste confere que o rotor nunca atravessa a
  carcaça (folga mínima medida: 1,77 mm).
* **Ciclo:** `Cycle::Rotary` dura 1080° de eixo (uma volta do rotor), com 4 tempos de 270°. Cada
  rotor dispara uma vez por volta do eixo; as excêntricas ficam a `360° / rotores`. O disparo cai
  quando o meio da face passa pelo estreitamento da carcaça (teste `chamber_fires_at_the_waist`).
* **Catálogo:** 2 rotores (13B: medidas e disparo conferidos) e 3 (20B: de memória, não conferi a
  fonte nesta sessão). A defasagem uniforme entre rotores é escolha do modelo (`Basis::Model`).
* **Visual:** só 3D (`view/iso/rotary.rs`, modelos `rotor.vox` e `housing.vox`; a vista 2D foi
  removida, ver o fim deste documento). As câmaras são escuras como o interior de um cilindro, e quem
  mostra o tempo do ciclo é o gás (só o clarão da ignição pinta a câmara; cores em
  `view/combustion.rs`). O fundo da câmara é uma placa no lado do rotor oposto à câmera, para o gás
  aparecer na frente dela de qualquer ângulo. Detalhes: rebaixo de combustão em cada face, vedações
  dos apexes, engrenagem fixa da carcaça (raio 30, 20 dentes) e duas velas por rotor (de memória; não
  conferi a fonte). Portas de admissão e escape (a -45° e -135° na carcaça, em `shape.ports`), vela (+90°), clarão da
  ignição (40° de eixo depois do disparo) e gás (`RotaryGas`, em coordenadas da câmara: `s` de apex a
  apex e `t` da carcaça à face). A posição das portas é escolha do modelo, não de fonte.

## Vista 2D removida

A vista 2D em pixel art (`view/flat.rs` e `view/rotary.rs`) existiu até o commit `14a75b3`; a paleta, o
medidor de RPM e as cores da combustão que a 3D usava foram separados em `palette.rs`, `gauge.rs` e
`combustion.rs`. A interface (configurador e HUD) continua 2D, desenhada por cima da cena.

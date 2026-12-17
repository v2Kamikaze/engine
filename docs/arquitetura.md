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
  ecs/               núcleo ECS, sem conhecer tipos de motor
    components.rs      dados puros: Frame, CrankPin, Cylinder, CamLobe, Valve, Engine, PartOf...
    cycle.rs           ciclo (4 tempos por enquanto)
    systems/           kinematics (giro, biela, fase, comandos, válvulas) e particles (gás)
  parts/             peças que mais de um motor usa (Spec + spawn)
    geometry.rs        Geometry (builder): diâmetro, curso, biela, folga
    block.rs crank.rs cylinder.rs piston.rs
    head/              HeadPart (trait), Valvetrain (mecanismo comum), Direct2ValveHead
  firing/            regra de ignição
    mod.rs             FiringRule (política de um motor) e FiringPlan (resultado)
    solver.rs          solucionador genérico: eixos + moentes + regra -> plano
  assembly/          a esteira
    line.rs            AssemblyLine e o builder (seções, estações, ignição)
    station.rs         trait Station e Product (o que cada estação precisa e entrega)
    stations/          virabrequim, cilindros, bloco, pistões, cabeçotes
    context.rs         BuildContext: o que as estações compartilham durante a montagem
    slot.rs            CylinderSlot: a "planta" de um cilindro (moente, bancada, ângulo)
    design.rs          EngineDesign, ParamSpec, Params, EngineConfig
    registry.rs        Registry: os tipos de motor disponíveis
    engine.rs          despawn_engine
  engines/           um motor por pasta: parâmetros, builder, planta, ignição, peças próprias
    common.rs          parâmetros e geometria que os alternativos compartilham
    line_engine/       em linha (com 1 cilindro é o monocilíndrico)
    v_engine/          V
    vr_engine/         VR, com o cabeçote compartilhado (shared_head.rs)
    w_engine/          W = dois blocos VR (reaproveita a planta e o cabeçote do VR)
    mod.rs             registry() e os testes de todo motor e toda contagem válida
  ui/                interface 2D sobre a simulação, sem regra de motor
    widgets.rs hud.rs configurator.rs
  view/              só desenha: flat.rs (2D) e iso/ (isométrica)
```

## A esteira

```text
EngineDesign ──build(Params)──▶ AssemblyLine ──assemble(world)──▶ entidade Engine
(um por tipo de motor)          (estações em ordem)                + peças com PartOf
```

* **`EngineDesign`** é um tipo de motor. Declara os parâmetros (`ParamSpec`: chave, rótulo,
  faixa, passo, padrão) e monta a linha a partir dos valores (`Params`). Cada motor tem também um
  *builder* tipado, por exemplo `WEngineBuilder::new().cylinders(12).geometry(g).build()`.
* **`AssemblyLine`** tem duas seções: a **parte de baixo** (virabrequim, cilindros, bloco,
  pistões) e a **parte de cima** (cabeçotes, válvulas, comandos), nessa ordem, porque a de cima
  se apoia na de baixo.
* **`Station`**: cada estação cria um tipo de peça e declara o que precisa já estar montado
  (`needs`) e o que passa a entregar (`provides`), em termos de `Product`. A ordem é validada ao
  **construir** a linha (`BuildError::MissingProduct`), não ao rodar.
* A **ignição** é calculada uma vez, ao construir a linha, com a `FiringRule` do motor; as
  estações consomem o plano (fases dos moentes e voltas do ciclo).
* **`assemble`** cria a entidade `Engine` e roda as estações. Toda peça criada recebe
  `PartOf(motor)`. Vários motores convivem no mesmo `World` e `despawn_engine` remove um sem tocar
  nos outros (peças e partículas de gás incluídas). Se uma estação falha, o que já foi montado é
  removido.
* **`Registry`** reúne os `EngineDesign`. A interface o percorre sem conhecer nenhum motor.

### Peças de cada motor

Uma peça exclusiva de um motor mora no módulo dele e entra na esteira pela estação:

| Motor | Cabeçote | Virabrequim | Ignição |
|---|---|---|---|
| em linha | `Direct2ValveHead` (parts) | uma manivela por cilindro | `OWN_PINS` |
| V | `Direct2ValveHead` (parts) | moentes compartilhados, bancadas deslocadas | `SHARED_PINS` |
| VR | `SharedVrHead` (`vr_engine`) | uma manivela por cilindro | `OWN_PINS` |
| W | `SharedVrHead`, um por bloco | moentes compartilhados | `SHARED_PINS` |

O W não usa o cabeçote do em linha, e o em linha não usa o do VR. Um motor com mecanismo
diferente (rotativo) não usaria `CrankshaftStation` nem pistões: teria as próprias estações.

## Como acrescentar um motor

1. Crie `engines/<nome>_engine/mod.rs` com uma `struct` que implementa `EngineDesign` (id,
   rótulo, descrição, `params()` e `build`) e um builder tipado.
2. No `build`, monte a linha: `AssemblyLine::builder(nome).slots(..).firing(..)` e as estações das
   duas seções. Use as estações existentes com as peças do seu motor, ou crie estações novas em
   `assembly/stations/` ou no próprio módulo do motor (implementando `Station`).
3. Peças exclusivas ficam no módulo do motor (como `shared_head.rs`); as comuns vão para `parts/`.
4. Registre em `engines::registry()`. A interface mostra o botão e os controles dos parâmetros
   sozinha.

Outros pontos de extensão: novo ciclo (2 tempos, Atkinson) é uma variante em `ecs/cycle.rs::Cycle`;
nova peça compartilhada vai em `parts/`. Os testes de `engines/mod.rs` passam a cobrir o motor novo
automaticamente (ignição, simulação e tempo de montagem).

## Ignição

Num 4 tempos o ciclo tem 720° e, no disparo uniforme, os disparos ficam `720° / N` um do outro,
**um cilindro por vez**. O que a geometria deixa livre: a fase de cada moente e a volta do ciclo
(0° ou 360°) de cada cilindro. O `solver` procura essas duas coisas; a `FiringRule` do motor
define até onde ele pode ir (`OWN_PINS`: sem dividir moente; `SHARED_PINS`: aceita dividir até 30°).

### Moente dividido

Quando os cilindros que dividem um moente não conseguem disparar nos instantes uniformes, o
solucionador atribui a cada cilindro um instante e a fase que ele exige; o moente fica "dividido"
(a diferença de ângulo aparece na tela como `split crankpin up to N deg`). Se nem assim fecha
(V2 a 90°, V4 de 2 moentes), o motor fica **irregular**, como existem motores reais. É escolha de
modelagem: não foi verificado como os motores reais resolvem o virabrequim.

## Parâmetros

Todo motor alternativo declara `cylinders`, `bore` (diâmetro) e `stroke` (curso); o resto do
mecanismo vem de `Geometry::standard()`. O configurador desenha um controle para cada parâmetro que
o motor declara.

| Motor | Cilindros | Regra |
|---|---|---|
| em linha | 1 a 8 | um moente por cilindro |
| V | 2 a 12, pares | cada moente recebe um cilindro de cada bancada |
| VR | 2 a 8 | um bloco, duas colunas alternadas |
| W | 4 a 16, pares | dois blocos VR iguais (n/2 cada) |

Diâmetro de 64 a 86 mm e curso de 60 a 90 mm, de 2 em 2 (limites escolhidos para os blocos
caberem no espaçamento entre moentes da vista isométrica).

⚠️ Os limites são do **modelo**. Das fontes consultadas só aparecem W8, W12 e W16 (dois VR4, VR6,
VR8) e o VR6; as outras contagens são extrapolação e não foi verificado se existem em produção. A
ordem de ignição calculada também não foi comparada com a de motores reais.

## Interface

* Tudo numa tela só: o motor roda ao fundo e **muda na hora** conforme o configurador.
* **Configurador** (painel à esquerda): botões de tipo (um por `EngineDesign` do registro), um
  controle `-`/`+` por parâmetro, a ordem de ignição, o ritmo, o moente dividido e, embaixo, a
  linha do tempo dos 720°. Teclas: `T` tipo, `P` parâmetro, esquerda/direita valor.
* **HUD**: título, controles, legenda das válvulas e RPM. Clicar nos painéis não gira a câmera.
* Linha de comando opcional: `cargo run -- [line|v|vr|w] [cilindros] [2d]`.
* Os textos são só ASCII porque a fonte padrão do raylib não tem acentos.

## Importações

Cada módulo reexporta o que os outros usam (`pub use` no `mod.rs`), então importa-se como em JS:
`use crate::parts::{Geometry, Direct2ValveHead}` em vez de seguir os arquivos. Cada arquivo tem um
único `use crate::{...}` agrupado. O prefixo `crate::` é obrigatório dentro de um mesmo crate;
`main.rs` usa a biblioteca como `engine::...`.

## Verificação

`cargo test` roda: o solucionador, a regra e a planta de cada motor, e para **todo motor e toda
contagem válida** a montagem, a ignição (um cilindro por vez), uma simulação que mede o ângulo real
de cada disparo, o tempo de montagem, a independência entre motores no mesmo mundo e a validação da
ordem das estações.

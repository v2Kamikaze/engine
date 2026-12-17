# Arquitetura

Simulador de motores em Rust com ECS (`hecs`) e `raylib`. A ideia central: **cada contexto de
motor (em linha, V, VR, W...) carrega a sua própria geometria e a sua própria regra de ignição**;
o resto do programa não sabe qual contexto montou o motor.

## Mapa das pastas

```text
src/
  main.rs            janela, laço principal, teclas; liga o configurador ao motor na tela
  library.rs         motores já montados com a ignição calculada (cache por configuração)
  assembly.rs        EngineSpec + spawn: transforma uma especificação em entidades no World
  ecs/               núcleo, sem conhecer tipos de motor
    components.rs      dados puros (Frame, CrankPin, Cylinder, CamLobe, Valve, Particle...)
    cycle.rs           ciclo (4 tempos por enquanto): período, fase, instante da ignição
    systems/           kinematics (giro, biela, fase, comandos, válvulas) e particles (gás)
  parts/             peças genéricas: block, crank, cylinder, head, piston (Spec + spawn)
    standard.rs        medidas e peças padrão compartilhadas por todos os contextos
  firing/            regra de ignição
    mod.rs             FiringRule (política de um contexto) e FiringPlan (resultado)
    solver.rs          solucionador genérico: eixos + moentes + regra -> plano
  layouts/           contextos de motor: cada um leva nome, limites de cilindros, geometria,
                     regra de ignição e testes
    context.rs         trait Context, Limits, InvalidCount (o que todo contexto compartilha)
    catalog.rs         Layout = contexto + nº de cilindros; testes de toda contagem válida
    line_engine.rs     em linha
    v_engine.rs        V
    vr_engine.rs       VR (bloco estreito, duas colunas a 15°, cabeçote compartilhado)
    w_engine.rs        W = dois blocos VR (reaproveita vr_engine::block)
  ui/                interface 2D sobre a simulação, sem regra de motor
    widgets.rs         caixas, texto com quebra de linha e botões
    configurator.rs    painel configurador: tipo de motor, cilindros, ignição e linha do tempo
    hud.rs             título, controles, legenda e RPM
  view/              só desenha, sem regra de motor
    flat.rs            vista 2D pixel art, paleta e escala
    iso/               vista isométrica: mesh.rs (malha), scene.rs (monta), mod.rs (câmera)
```

## Fluxo

1. Um `Layout` (contexto + número de cilindros) encaminha ao `Context` certo, que devolve um `EngineSpec`: ciclo, virabrequim, lista de cilindros
   (`CylinderAssembly`) e a `FiringRule` do contexto.
2. `EngineSpec::firing_plan()` chama `firing::plan` com os eixos dos cilindros, os moentes e a regra.
   Resultado: fase de cada moente, deslocamento de ciclo (0° ou 360°) de cada cilindro, ordem de
   ignição e intervalos.
3. `assembly::spawn` cria as entidades usando o plano. Cilindros com a mesma fase compartilham o
   moente; cada `bank` compartilha um comando de válvulas.
4. A cada quadro, `ecs::systems::kinematics::step` e `particles::step` atualizam o mundo e a
   vista (`view::flat` ou `view::iso`) o desenha.

## Ignição

Num 4 tempos o ciclo tem 720° e, no disparo uniforme, os disparos ficam `720° / N` um do outro,
**um cilindro por vez**. O que a geometria deixa livre: a fase de cada moente e a volta do ciclo
(0° ou 360°) de cada cilindro. O `solver` procura essas duas coisas; a `FiringRule` do contexto
define até onde ele pode ir:

| Contexto | Regra | Efeito |
|---|---|---|
| em linha (inclui o monocilíndrico, com 1 cilindro), VR | `OWN_PINS` | moente por cilindro: sempre uniforme |
| V, W | `SHARED_PINS` | moente compartilhado; aceita dividir até 30° |

### Moente dividido

Quando os cilindros que dividem um moente não conseguem disparar nos instantes uniformes, o
solucionador atribui a cada cilindro um instante e a fase que ele exige; o moente fica "dividido"
(diferença de ângulo entre os cilindros dele, mostrada na tela como `moente dividido ate N graus`).
A regra do contexto limita isso a 30°. Se nem assim fecha (V2 a 90°, V4 de 2 moentes), o motor
fica **irregular**, como existem motores reais. É escolha de modelagem: não foi verificado como
os motores reais resolvem o virabrequim.

## Interface

* Tudo numa tela só: o motor roda ao fundo e **muda na hora** conforme o configurador. Não há
  lista de motores prontos nem tela separada; o motor é sempre o que o configurador montou.
* **Configurador** (painel à esquerda, `ui/configurator.rs`): escolhe o tipo de motor (botões ou
  tecla `T`) e o número de cilindros (`-`/`+` ou esquerda/direita), mostra a regra de contagem do
  contexto, a ordem de ignição, o ritmo (uniforme ou irregular), o tamanho do moente dividido e,
  embaixo, a linha do tempo dos 720° com o disparo de cada cilindro. O painel só lê `label`,
  `describe`, `limits` e `default_cylinders` do `Context`: não conhece nenhum motor.
* **HUD** (`ui/hud.rs`): título com o nome e o número de cilindros, controles, legenda das
  válvulas e RPM. Clicar nos painéis não gira a câmera (`ui::over_ui`).
* O monocilíndrico é o "em linha" com 1 cilindro; o antigo preset "só cabeçote" foi removido.
* Linha de comando opcional: `cargo run -- [linha|v|vr|w] [cilindros] [2d]`.
* Os textos são só ASCII porque a fonte padrão do raylib não tem acentos.

## Número de cilindros

Cada contexto implementa `Context`: declara os seus `LIMITS` (mínimo, máximo, passo) e valida em `spec(n)`; um número
fora da regra devolve `InvalidCount` com a mensagem da regra. Na janela, **esquerda/direita**
mudam o número de cilindros do motor, andando só por contagens válidas (o configurador faz o
mesmo e mostra a regra).

| Contexto | Contagens | Regra |
|---|---|---|
| em linha | 1 a 8 | um moente por cilindro |
| V | 2 a 12, pares | cada moente recebe um cilindro de cada bancada |
| VR | 2 a 8 | um bloco, duas colunas alternadas |
| W | 4 a 16, pares | dois blocos VR iguais (n/2 cada) |

⚠️ Os limites são do **modelo**. Das fontes consultadas só aparecem W8, W12 e W16 (dois VR4, VR6,
VR8) e o VR6; as outras contagens são extrapolação e não foi verificado se existem em produção.
A ordem de ignição calculada também não foi comparada com a de motores reais.

Os resultados de cada contagem aparecem com `cargo test -- --nocapture`.

## Cabeçotes

`HeadKind::Direct2Valve`: cada cilindro com o seu cabeçote, cames direto sobre as válvulas.
`HeadKind::SharedVr`: um cabeçote para o bloco inteiro (VR e W); um comando serve à admissão das
duas colunas e outro ao escape, por balancins (`CamLobe::linked`). As cames ficam no referencial
do bloco (`CamLobe::frame`), não no do cilindro. Fontes divergem em detalhes dos comandos do VR.

## O que fica onde

* **No contexto** (`layouts/<contexto>_engine.rs`): tudo o que só ele sabe, ou seja, nome, `LIMITS`,
  ângulos e deslocamentos, `FiringRule` e os testes da sua regra. O V tem o deslocamento entre
  bancadas, o VR as colunas a 15° e o cabeçote compartilhado, o W o ângulo entre blocos.
* **Compartilhado** (`parts/standard.rs`, `CylinderAssembly::standard`, `layouts/context.rs`):
  curso, biela, diâmetro, virabrequim e cilindro padrão, o cilindro completo com bloco, pistão e
  cabeçote, e a interface `Context`. Nenhum contexto define isso por conta própria.
* **Entre contextos**: só o W usa algo de outro (`vr_engine::block`), porque o W é feito de blocos VR.

## Como acrescentar

* **Nova arquitetura** (ex.: radial): crie `layouts/radial_engine.rs` com uma `struct` que implementa
  `Context` (nome, limites, `spec`) e a `FiringRule` dela; declare em `layouts/mod.rs` e acrescente
  uma variante em `catalog::Kind` e uma linha em `Kind::context`. Nenhum outro contexto muda.
* **Nova peça** (ex.: cabeçote OHV): variante em `parts/head.rs::HeadKind`. Se for virar padrão,
  entra em `parts/standard.rs`.
* **Novo ciclo** (2 tempos): variante em `ecs/cycle.rs::Cycle`; o compilador aponta o que tratar.

## Verificação

`cargo test` roda: o solucionador, a regra de cada contexto, e para todo o catálogo uma simulação
que mede o ângulo real de cada disparo e compara com o plano.

# Arquitetura

Simulador de motores em Rust com ECS (`hecs`) e `raylib`. A ideia central: **cada contexto de
motor (em linha, V, VR, W...) carrega a sua própria geometria e a sua própria regra de ignição**;
o resto do programa não sabe qual contexto montou o motor.

## Mapa das pastas

```text
src/
  main.rs            janela, laço principal, teclas, HUD
  assembly.rs        EngineSpec + spawn: transforma uma especificação em entidades no World
  ecs/               núcleo, sem conhecer tipos de motor
    components.rs      dados puros (Frame, CrankPin, Cylinder, CamLobe, Valve, Particle...)
    cycle.rs           ciclo (4 tempos por enquanto): período, fase, instante da ignição
    systems/           kinematics (giro, biela, fase, comandos, válvulas) e particles (gás)
  parts/             peças genéricas: block, crank, cylinder, head, piston (Spec + spawn)
  firing/            regra de ignição
    mod.rs             FiringRule (política de um contexto) e FiringPlan (resultado)
    solver.rs          solucionador genérico: eixos + moentes + regra -> plano
  layouts/           contextos de motor (geometria + regra de ignição juntas)
    single.rs          monocilíndrico e "só cabeçote"
    inline.rs          em linha
    v.rs               V
    vr.rs              VR (bloco estreito, duas colunas a 15°, cabeçote compartilhado)
    w.rs               W = dois blocos VR (usa vr::block)
    mod.rs             medidas comuns, catálogo (teclas 1..8) e testes de todo o catálogo
  view/              só desenha, sem regra de motor
    flat.rs            vista 2D pixel art, paleta e escala
    iso/               vista isométrica: mesh.rs (malha), scene.rs (monta), mod.rs (câmera)
```

## Fluxo

1. Um contexto (`layouts::*`) devolve um `EngineSpec`: ciclo, virabrequim, lista de cilindros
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
| monocilíndrico, em linha, VR | `OWN_PINS` | moente por cilindro: sempre uniforme |
| V, W | `SHARED_PINS` | moente compartilhado; aceita dividir até 30° |

Resultados atuais (calculados, ver `cargo test -- --nocapture`):

| Motor | Ordem | Intervalo |
|---|---|---|
| monocilíndrico | 1 | 720° |
| V2 90° | 1-2 | irregular (270°/450°) |
| em linha 4 | 1-3-4-2 | 180° |
| V4 90°, 2 moentes | 1-2-3-4 | irregular (90°/270°) |
| VR6 | 1-5-4-6-2-3 | 120° |
| W8 | 1-5-4-8-2-6-3-7 | 90°, moente dividido |
| W12 | 1-2-8-9-10-11-12-7-3-4-5-6 | 60°, moente dividido |

⚠️ Não conferido: se as ordens calculadas coincidem com as dos motores reais, e como os W reais
resolvem o moente. O "moente dividido" é uma escolha de modelagem.

## Cabeçotes

`HeadKind::Direct2Valve`: cada cilindro com o seu cabeçote, cames direto sobre as válvulas.
`HeadKind::SharedVr`: um cabeçote para o bloco inteiro (VR e W); um comando serve à admissão das
duas colunas e outro ao escape, por balancins (`CamLobe::linked`). As cames ficam no referencial
do bloco (`CamLobe::frame`), não no do cilindro. Fontes divergem em detalhes dos comandos do VR.

## Como acrescentar

* **Nova arquitetura** (ex.: radial): crie `layouts/radial.rs` com a geometria e a `FiringRule`,
  declare em `layouts/mod.rs` e inclua em `catalog()`. Se precisar de regra nova, acrescente uma
  constante em `FiringRule` ou um campo, sem tocar nos outros contextos.
* **Nova peça** (ex.: cabeçote OHV): variante em `parts/head.rs::HeadKind`.
* **Novo ciclo** (2 tempos): variante em `ecs/cycle.rs::Cycle`; o compilador aponta o que tratar.

## Verificação

`cargo test` roda: o solucionador, a regra de cada contexto, e para todo o catálogo uma simulação
que mede o ângulo real de cada disparo e compara com o plano.

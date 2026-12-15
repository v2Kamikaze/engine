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
  layouts/           contextos de motor (geometria, limites de cilindros e regra de ignição juntas)
    single.rs          monocilíndrico e "só cabeçote"
    inline.rs          em linha
    v.rs               V
    vr.rs              VR (bloco estreito, duas colunas a 15°, cabeçote compartilhado)
    w.rs               W = dois blocos VR (usa vr::block)
    mod.rs             medidas comuns, `Layout` (catálogo, teclas 1..8, contagem de cilindros) e testes
                       de todo o catálogo e de toda contagem válida
  view/              só desenha, sem regra de motor
    flat.rs            vista 2D pixel art, paleta e escala
    iso/               vista isométrica: mesh.rs (malha), scene.rs (monta), mod.rs (câmera)
```

## Fluxo

1. Um `Layout` (contexto + número de cilindros) chama o contexto, que devolve um `EngineSpec`: ciclo, virabrequim, lista de cilindros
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

### Moente dividido

Quando os cilindros que dividem um moente não conseguem disparar nos instantes uniformes, o
solucionador atribui a cada cilindro um instante e a fase que ele exige; o moente fica "dividido"
(diferença de ângulo entre os cilindros dele, mostrada na tela como `moente dividido ate N graus`).
A regra do contexto limita isso a 30°. Se nem assim fecha (V2 a 90°, V4 de 2 moentes), o motor
fica **irregular**, como existem motores reais. É escolha de modelagem: não foi verificado como
os motores reais resolvem o virabrequim.

## Número de cilindros

Cada contexto declara os seus `LIMITS` (mínimo, máximo, passo) e valida em `spec(n)`; um número
fora da regra devolve `InvalidCount` com a mensagem da regra. Na janela, **esquerda/direita**
mudam o número de cilindros do motor selecionado, andando só por contagens válidas.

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

## Como acrescentar

* **Nova arquitetura** (ex.: radial): crie `layouts/radial.rs` com a geometria e a `FiringRule`,
  declare em `layouts/mod.rs` e inclua em `catalog()`. Se precisar de regra nova, acrescente uma
  constante em `FiringRule` ou um campo, sem tocar nos outros contextos.
* **Nova peça** (ex.: cabeçote OHV): variante em `parts/head.rs::HeadKind`.
* **Novo ciclo** (2 tempos): variante em `ecs/cycle.rs::Cycle`; o compilador aponta o que tratar.

## Verificação

`cargo test` roda: o solucionador, a regra de cada contexto, e para todo o catálogo uma simulação
que mede o ângulo real de cada disparo e compara com o plano.

# Levantamento: tipos de motores, ciclos e distribuição

Pesquisa feita em 2026-12-15 com busca na web. A maioria das fontes são resumos de enciclopédia
e sites de divulgação, não literatura de engenharia. O que as fontes **não** confirmaram está
marcado com ⚠️ e **não deve ser tratado como fato** (não use para parametrizar a simulação sem
confirmar em livro de engenharia ou documento de fabricante).

## 1. Ciclos e tempos

| Tipo | O que as fontes confirmam |
|---|---|
| 4 tempos | Projeto mais comum em transporte terrestre. Ciclo completo em 720° de virabrequim. |
| 2 tempos | Principal alternativa ao 4 tempos. |
| Otto (ignição por centelha) | O motor a gasolina segue um ciclo que se aproxima do Otto. |
| Diesel (ignição por compressão) | Segue o ciclo Diesel. Uma fonte diz que também pode ser de 2 ou 4 tempos. |
| Atkinson | ⚠️ Fontes divergem: uma fala em cursos de comprimento variável, outra diz que o original completava os quatro tempos numa volta do virabrequim. |
| Miller | Uma fonte o liga ao Atkinson moderno e à indução forçada; outra o descreve com expansão mais longa que a compressão. ⚠️ Ângulos e temporização exatos não confirmados. |
| 6 tempos | Aparece listado como tipo, sem detalhes. |
| Combustão contínua | Turbinas a gás e jatos: classe fora dos motores a pistão. |

## 2. Configurações de cilindros

- **Em linha:** cilindros numa fileira ao longo do virabrequim. Uma fonte diz que é longo e estreito e que precisa da metade dos comandos de um V (com comando no cabeçote).
- **V:** duas bancadas; o ângulo entre elas é o "ângulo de banco". Alguns VR têm menos de 20° e um cabeçote único.
- **Boxer / plano (opostos):** duas bancadas em lados opostos de um virabrequim. No boxer os pistões opostos se movem juntos.
- **Radial:** cilindros dispostos em volta de um cárter central.
- **Rotativo (de aeronave):** virabrequim fixo, **cilindros giram** em volta dele.
- **Wankel:** também chamado de "rotativo", mas é outro projeto. A terminologia varia entre as fontes.
- **Pistões opostos:** pares de pistões coaxiais que dividem uma câmara de combustão, sem virabrequim compartilhado. Exemplo citado: Napier Deltic.

## 3. Distribuição (comando de válvulas)

- **OHV (pushrod):** válvulas no cabeçote, comando no bloco; aciona por tuchos, varetas e balancins. Vantagens citadas: acionamento mais simples e menor volume. Desvantagem: mais inércia, mais suscetível a "flutuar" a válvula em rotação alta.
- **OHC (SOHC / DOHC):** comando no cabeçote, aciona as válvulas diretamente. SOHC = um comando por cabeçote; DOHC = dois. Menos massa móvel, rotação mais alta, mas acionamento por corrente/correia é mais complexo.
- **Outros:** a maioria dos motores atuais usa válvulas tipo cogumelo (*poppet*); válvulas de camisa, de gaveta e rotativas já foram usadas.
- ⚠️ **Desmodrômica:** a busca não trouxe nada confiável.

## 4. Pendências de pesquisa

- ⚠️ Atkinson e Miller: ângulos de abertura/fechamento de válvulas e razão de compressão/expansão.
- ⚠️ Válvula desmodrômica.
- ⚠️ 2 tempos: temporização das janelas (lavagem) e como modelar sem comando de válvulas.
- ⚠️ Biela mestre e articuladas em motores radiais.

## Fontes

- [Four-stroke engine](https://en.wikipedia.org/wiki/Four-stroke_engine)
- [Internal combustion engine](https://wikipedia.com/wiki/IC_engine)
- [Atkinson, Miller, or Otto: Internal Combustion Cycles Explained](https://www.enginelabs.com/tech-stories/atkinson-miller-or-otto-internal-combustion-cycles-explained/)
- [otto vs atkinson vs miller cycle engines](https://motor1.com/features/815104/otto-vs-atkinson-vs-miller-cycle-engines/)
- [Engine configuration](https://en.wikipedia.org/wiki/Engine_configuration)
- [Is there a difference between inline and V engine configurations?](https://auto.howstuffworks.com/question366.htm)
- [Overhead valve engine](https://www.wikipedia.com/wiki/Ohv)
- [Overhead camshaft engine](https://Www.Wikipedia.org/wiki/OHC)
- [OHV, SOHC and DOHC Valve Trains](https://www.tvsmotor.com/media/blog/ohv-sohc-and-dohc-valve-trains-how-they-work-and-their-respective-pros-and-cons/)

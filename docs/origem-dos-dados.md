# Origem dos números

Cada número dos arquivos de dados diz aqui de onde vem. A origem começa por um de três rótulos:

- `source:`: fonte consultada.
- `model:`: escolha do modelo, ajustável no arquivo de dados.
- `memory:`: de memória, **não conferido**.

Um teste exige uma linha para cada número do rotor e da calibração da ECU, e que nenhuma linha fale de um número que não existe.
Nenhum destes valores foi calibrado contra a curva de um motor real: os resultados são do **modelo**.

## Rotor (`data/rotors/mazda_13b.toml`)

| Chave | Origem |
|---|---|
| `shape.r` | source: Wikipedia, Mazda Wankel engine (13B) |
| `shape.e` | source: Wikipedia, Mazda Wankel engine (13B) |
| `shape.width` | source: Wikipedia, Mazda Wankel engine (13B) |
| `shape.sagitta` | model: flecha da face que deixa o rotor dentro da carcaça com folga (teste rotor_stays_inside_the_housing) |
| `shape.ports.intake_deg` | model: aberta durante todo o tempo de admissão |
| `shape.ports.exhaust_deg` | model: aberta durante todo o tempo de escape |
| `shape.ports.plug_degs` | memory: duas velas por rotor, não conferido na fonte |
| `shape.gears.rotor_r` | memory: não conferido; consistente com e = 15 e relação 3:1 |
| `shape.gears.fixed_r` | memory: não conferido; consistente com e = 15 e relação 3:1 |
| `shape.gears.rotor_teeth` | memory: não conferido; 30/20 dentes dá a relação 3:2 entre as engrenagens |
| `shape.gears.fixed_teeth` | memory: não conferido; 30/20 dentes dá a relação 3:2 entre as engrenagens |

## Calibração da ECU (`data/ecu/tune.toml`)

| Chave | Origem |
|---|---|
| `shared.ambient_kpa` | source: atmosfera padrão ao nível do mar, 101,325 kPa |
| `shared.intake_temp_k` | model: ar de admissão a 300 K (27 C) |
| `shared.gas_constant` | source: constante do ar seco, 287,05 J/(kg K) |
| `shared.idle_map_kpa` | model: pressão do coletor em marcha lenta; fontes consultadas divergem (25 a 45 kPa contra 57 a 71 kPa) |
| `shared.min_map_kpa` | model: piso do vácuo do coletor com a borboleta fechada em rotação alta |
| `shared.wot_map_kpa` | model: coletor com borboleta toda aberta; fontes dão 95 a 101 kPa |
| `shared.stoich_afr` | source: relação ar/combustível estequiométrica da gasolina, 14,7:1 |
| `shared.lambda_wot` | model: mistura rica de potência máxima (lambda 0,88) |
| `shared.lhv_mj_per_kg` | memory: poder calorífico inferior da gasolina, perto de 44 MJ/kg, não conferido |
| `shared.gamma` | model: razão de calores específicos efetiva da mistura queimada |
| `turbo.spool_start_rpm` | model: RPM em que o turbo começa a soprar |
| `turbo.spool_full_rpm` | model: RPM em que o turbo entrega toda a pressão pedida |
| `turbo.compressor_efficiency` | model: rendimento isentrópico do compressor |
| `turbo.intercooler_effectiveness` | model: fração do aquecimento da compressão que o intercooler remove |
| `turbo.air_gamma` | source: expoente isentrópico do ar (cp/cv = 1,4 a temperatura ambiente) |
| `turbo.backpressure_ratio` | model: contrapressão do escape por unidade de pressão do turbo |
| `turbo.knock_slope` | model: perda de rendimento por detonação por unidade de CR*(PR-1) |
| `turbo.knock_floor` | model: menor fração do rendimento que a detonação deixa |
| `supercharger.isentropic_efficiency` | model: rendimento isentrópico do supercharger (tipo Roots ou parafuso) |
| `supercharger.drive_efficiency` | model: rendimento da transmissão do supercharger (correia e polias) |
| `piston.ve_peak` | model: eficiência volumétrica máxima de um aspirado; uma fonte secundária deu 80 a 90% |
| `piston.ve_peak_rpm` | model: rotação do pico de eficiência volumétrica |
| `piston.ve_droop` | model: queda quadrática da eficiência volumétrica por (krpm)^2 de distância do pico |
| `piston.efficiency_factor` | model: fração do rendimento de Otto ideal que o motor real aproveita |
| `piston.friction_a` | model: atrito (FMEP) constante, em kPa; forma A + B*Sp + C*Sp^2 como nos modelos tipo Chen-Flynn, coeficientes escolhidos |
| `piston.friction_b` | model: atrito (FMEP) linear na velocidade média do pistão, kPa por m/s |
| `piston.friction_c` | model: atrito (FMEP) quadrático na velocidade média do pistão, kPa por (m/s)^2 |
| `rotary.ve_peak` | model: eficiência volumétrica máxima do rotativo |
| `rotary.ve_peak_rpm` | model: rotação do pico de eficiência volumétrica |
| `rotary.ve_droop` | model: queda quadrática da eficiência volumétrica por (krpm)^2 de distância do pico |
| `rotary.efficiency_factor` | model: fração do rendimento de Otto ideal aproveitada (câmara comprida e vedação pior que a do pistão) |
| `rotary.friction_a` | model: atrito constante, em kPa |
| `rotary.friction_b` | model: atrito linear na velocidade do curso da excêntrica, kPa por m/s |
| `rotary.friction_c` | model: atrito quadrático na velocidade do curso da excêntrica, kPa por (m/s)^2 |

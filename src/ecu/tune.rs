//! Calibração da ECU: os números empíricos (eficiência volumétrica, atrito, pressão do coletor...)
//! que não saem de uma fórmula geométrica. Vêm de `data/ecu/tune.toml`; de onde vem cada um está em `docs/origem-dos-dados.md`.

use serde::Deserialize;

/// Constantes e condições comuns a todos os motores.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Shared {
    pub ambient_kpa: f32,
    pub intake_temp_k: f32,
    pub gas_constant: f32,
    pub idle_map_kpa: f32,
    /// Piso da pressão do coletor com a borboleta fechada em rotação alta.
    pub min_map_kpa: f32,
    pub wot_map_kpa: f32,
    pub stoich_afr: f32,
    pub lambda_wot: f32,
    pub lhv_mj_per_kg: f32,
    pub gamma: f32,
}

/// O que muda de um tipo de motor para outro.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Kind {
    pub ve_peak: f32,
    pub ve_peak_rpm: f32,
    /// Queda da eficiência volumétrica por (krpm)^2 de distância do pico.
    pub ve_droop: f32,
    /// Fração do rendimento de Otto ideal que o motor real aproveita.
    pub efficiency_factor: f32,
    /// Atrito (FMEP, kPa) = a + b*v + c*v^2, com `v` a velocidade média do pistão (ou do curso da excêntrica).
    pub friction_a: f32,
    pub friction_b: f32,
    pub friction_c: f32,
}

/// O turbo e o que ele traz junto.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Turbo {
    /// Abaixo deste RPM o turbo não sopra; do `spool_full_rpm` em diante entrega a pressão pedida.
    pub spool_start_rpm: f32,
    pub spool_full_rpm: f32,
    /// Rendimento isentrópico do compressor (0 a 1).
    pub compressor_efficiency: f32,
    /// Quanto do aquecimento do ar o intercooler tira (0 a 1).
    pub intercooler_effectiveness: f32,
    /// Expoente isentrópico do ar, γ.
    pub air_gamma: f32,
    /// Contrapressão do escape, em kPa, por kPa de pressão do turbo.
    pub backpressure_ratio: f32,
    /// Perda de rendimento por detonação: `slope * CR * (PR - 1)`, com piso `knock_floor`.
    pub knock_slope: f32,
    pub knock_floor: f32,
}

/// O supercharger: compressor movido pelo virabrequim (sem atraso, mas custa potência do eixo).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Supercharger {
    /// Rendimento isentrópico do compressor (0 a 1).
    pub isentropic_efficiency: f32,
    /// Fração da potência tirada do eixo que chega ao compressor (correia e engrenagens).
    pub drive_efficiency: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Tune {
    pub shared: Shared,
    pub turbo: Turbo,
    pub supercharger: Supercharger,
    pub piston: Kind,
    pub rotary: Kind,
}

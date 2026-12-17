//! Síntese do som do motor, sem raylib: dado o RPM, devolve amostras. O som é de 8 bits (estilo
//! videogame antigo): ondas quadradas, amplitude em poucos degraus e a taxa de amostragem reduzida.
//!
//! Cada disparo do plano de ignição (`FiringPlan::fire_deg`) solta um "baque" grave: uma onda
//! quadrada cuja frequência cai rápido (como o bumbo de um chip de som) e some. A frequência de
//! disparo, portanto, é `RPM / 60 × disparos por volta` e sobe junto com o giro; num motor de ignição
//! irregular (V2 a 90°) os baques saem irregulares, como no motor real. Em cima disso, um pouco de
//! ruído grosso. O tom dos baques sobe um pouco com o giro.
//!
//! Tudo aqui é modelo: as frequências, o decaimento e a resolução são escolhas para soar como motor de
//! 8 bits, não medidas de um motor real.

use crate::ecu::Cycle;

pub const SAMPLE_RATE: u32 = 44_100;
/// RPM em que o som chega ao volume máximo.
const LOUD_RPM: f32 = 7000.0;
/// Quantos pulsos soam ao mesmo tempo, no máximo.
const MAX_PULSES: usize = 96;

/// O timbre de um tipo de motor.
#[derive(Clone, Copy, Debug)]
pub struct Timbre {
    /// Frequência em que o baque começa, em marcha lenta, em Hz.
    pub body_hz: f32,
    /// Quanto o baque sobe do RPM mínimo ao máximo (1.0 = 100% mais agudo).
    pub body_rise: f32,
    /// Para quanto a frequência cai no fim do baque (fração da inicial).
    pub sweep: f32,
    /// Constante de tempo de cada baque, em segundos.
    pub decay_s: f32,
    /// Quanto de ruído grosso entra no começo de cada baque.
    pub noise: f32,
    /// Filtro passa-baixa antes da redução de bits (0..1; menor = mais grave): tira o brilho das
    /// ondas quadradas.
    pub lowpass: f32,
    /// Degraus de amplitude da saída (16 = 4 bits).
    pub levels: u32,
    /// Cada amostra é repetida tantas vezes: a taxa efetiva é `SAMPLE_RATE / hold`.
    pub hold: u32,
}

impl Timbre {
    /// Motores de pistão: baque bem grave.
    pub const PISTON: Self = Self { body_hz: 62.0, body_rise: 0.35, sweep: 0.45, decay_s: 0.030, noise: 0.20, lowpass: 0.07, levels: 16, hold: 4 };
    /// Rotativo: um pouco mais agudo e seco, com mais ruído, ainda grave.
    pub const ROTARY: Self = Self { body_hz: 88.0, body_rise: 0.30, sweep: 0.50, decay_s: 0.018, noise: 0.45, lowpass: 0.09, levels: 16, hold: 4 };

    pub fn for_cycle(cycle: Cycle) -> Self {
        match cycle {
            Cycle::FourStroke => Self::PISTON,
            Cycle::Rotary => Self::ROTARY,
        }
    }
}

struct Pulse {
    age: u32,
    amp: f32,
    /// Fase da onda quadrada, em 0..1.
    phase: f32,
}

pub struct EngineSynth {
    /// Ângulos do ciclo (graus) em que cada cilindro dispara.
    fire_deg: Vec<f64>,
    period_deg: f64,
    timbre: Timbre,
    /// Ângulo atual do ciclo, em graus.
    angle: f64,
    rpm: f32,
    pulses: Vec<Pulse>,
    noise_state: u32,
    /// Valor mantido da amostra atual (a taxa reduzida) e quantas amostras faltam para trocá-lo.
    held: f32,
    hold_left: u32,
    filtered: [f32; 2],
    fired: u64,
}

impl EngineSynth {
    pub fn new(fire_deg: &[f64], period_deg: f64, timbre: Timbre) -> Self {
        Self { fire_deg: fire_deg.to_vec(), period_deg, timbre, angle: 0.0, rpm: 0.0, pulses: Vec::new(), noise_state: 0x2545_F491, held: 0.0, hold_left: 0, filtered: [0.0; 2], fired: 0 }
    }

    /// Quantos disparos já soaram.
    pub fn fired(&self) -> u64 {
        self.fired
    }

    /// Disparos por segundo no `rpm` dado: `RPM / 60 × disparos por volta de eixo`.
    pub fn fire_rate_hz(&self, rpm: f32) -> f32 {
        rpm / 60.0 * self.fire_deg.len() as f32 * 360.0 / self.period_deg as f32
    }

    fn noise(&mut self) -> f32 {
        let mut x = self.noise_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise_state = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    fn trigger(&mut self) {
        self.fired += 1;
        let amp = 0.8 + 0.2 * self.noise().abs();
        if self.pulses.len() >= MAX_PULSES {
            self.pulses.remove(0);
        }
        self.pulses.push(Pulse { age: 0, amp, phase: 0.0 });
    }

    /// Escreve `out.len()` amostras (mono, -1..1) para um motor indo ao `rpm` de destino; o RPM muda
    /// de forma linear ao longo do bloco, sem degraus.
    pub fn fill(&mut self, target_rpm: f32, out: &mut [f32]) {
        let n = out.len().max(1) as f32;
        let (from, to) = (self.rpm, target_rpm.max(0.0));
        for (i, sample) in out.iter_mut().enumerate() {
            let rpm = from + (to - from) * (i as f32 + 1.0) / n;
            self.rpm = rpm;
            if rpm < 1.0 {
                *sample = 0.0;
                continue;
            }
            // gira o ciclo e dispara quem passou pelo ângulo de ignição neste passo
            let step = rpm as f64 * 360.0 / 60.0 / SAMPLE_RATE as f64;
            for k in 0..self.fire_deg.len() {
                let ahead = (self.fire_deg[k] - self.angle).rem_euclid(self.period_deg);
                if ahead > 0.0 && ahead <= step {
                    self.trigger();
                }
            }
            self.angle = (self.angle + step).rem_euclid(self.period_deg);

            let t = self.timbre;
            let load = (rpm / LOUD_RPM).clamp(0.0, 1.0);
            let start_hz = t.body_hz * (1.0 + t.body_rise * load);
            let rate = SAMPLE_RATE as f32;
            let mut sum = 0.0;
            for p in &mut self.pulses {
                let age_s = p.age as f32 / rate;
                // a frequência cai do início ao fim do baque; a amplitude decai
                let hz = start_hz * (t.sweep + (1.0 - t.sweep) * (-age_s / (0.25 * t.decay_s)).exp());
                p.phase = (p.phase + hz / rate).fract();
                let square = if p.phase < 0.5 { 1.0 } else { -1.0 };
                sum += p.amp * (-age_s / t.decay_s).exp() * square;
                p.age += 1;
            }
            self.pulses.retain(|p| (p.age as f32) < 7.0 * t.decay_s * rate);
            // ruído grosso no começo do baque mais novo
            let noise = self.noise();
            if let Some(last) = self.pulses.last() {
                sum += noise * t.noise * last.amp * (-(last.age as f32) / (0.15 * t.decay_s * rate)).exp();
            }
            // passa-baixa de dois polos: as quadradas ficam graves
            self.filtered[0] += t.lowpass * (sum - self.filtered[0]);
            self.filtered[1] += t.lowpass * (self.filtered[0] - self.filtered[1]);
            let sum = self.filtered[1] * 0.7;
            // 8 bits: a amostra se repete `hold` vezes e a amplitude tem poucos degraus
            if self.hold_left == 0 {
                // quantos baques soam juntos, em média: quanto mais, menor cada um
                let overlap = self.fire_rate_hz(rpm) * t.decay_s;
                let v = (sum * 1.3 * (0.5 + 0.5 * load) / (1.0 + 0.35 * overlap).sqrt()).tanh();
                let half = t.levels as f32 / 2.0;
                self.held = (v * half).round() / half;
                self.hold_left = t.hold.max(1);
            }
            self.hold_left -= 1;
            *sample = self.held;
        }
    }
}

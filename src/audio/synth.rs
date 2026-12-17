//! Síntese do som do motor, sem raylib: dado o RPM, devolve amostras.
//!
//! Cada disparo do plano de ignição (`FiringPlan::fire_deg`) solta um pulso de escapamento: uma
//! senoide amortecida na frequência do corpo do escape, com a segunda harmônica e um pouco de ruído.
//! A frequência de disparo, portanto, é `RPM / 60 × disparos por volta` e sobe junto com o giro; num
//! motor de ignição irregular (V2 a 90°) os pulsos saem irregulares, como no motor real. Em cima
//! disso, um chiado de admissão que cresce com o RPM. A ressonância sobe um pouco com o giro (o gás
//! sai mais rápido).
//!
//! Tudo aqui é modelo: as frequências do corpo e os tempos de decaimento são escolhas para soar
//! como motor, não medidas de um motor real.

use crate::ecu::Cycle;
use std::f32::consts::TAU;

pub const SAMPLE_RATE: u32 = 44_100;
/// RPM em que o som chega ao volume máximo.
const LOUD_RPM: f32 = 7000.0;
/// Quantos pulsos soam ao mesmo tempo, no máximo.
const MAX_PULSES: usize = 96;

/// O timbre de um tipo de motor.
#[derive(Clone, Copy, Debug)]
pub struct Timbre {
    /// Frequência do corpo do escapamento em marcha lenta, em Hz.
    pub body_hz: f32,
    /// Quanto o corpo sobe do RPM mínimo ao máximo (1.0 = 100% mais agudo).
    pub body_rise: f32,
    /// Constante de tempo de cada pulso, em segundos.
    pub decay_s: f32,
    /// Quanto de ruído entra em cada pulso.
    pub noise: f32,
    /// Chiado de admissão no RPM máximo.
    pub hiss: f32,
}

impl Timbre {
    /// Motores de pistão: pulso grave e redondo.
    pub const PISTON: Self = Self { body_hz: 95.0, body_rise: 0.6, decay_s: 0.018, noise: 0.15, hiss: 0.10 };
    /// Rotativo: pulso mais agudo e curto, com mais ruído.
    pub const ROTARY: Self = Self { body_hz: 170.0, body_rise: 0.5, decay_s: 0.010, noise: 0.40, hiss: 0.16 };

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
    hiss_lp: f32,
    fired: u64,
}

impl EngineSynth {
    pub fn new(fire_deg: &[f64], period_deg: f64, timbre: Timbre) -> Self {
        Self { fire_deg: fire_deg.to_vec(), period_deg, timbre, angle: 0.0, rpm: 0.0, pulses: Vec::new(), noise_state: 0x2545_F491, hiss_lp: 0.0, fired: 0 }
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
        let per_cylinder = 0.9 / (1.0 + 0.12 * self.fire_deg.len() as f32);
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
            let body = t.body_hz * (1.0 + t.body_rise * load);
            let (decay, noise_amt) = (t.decay_s, t.noise);
            let mut sum = 0.0;
            for p in &mut self.pulses {
                let env = (-(p.age as f32) / (decay * SAMPLE_RATE as f32)).exp();
                p.phase = (p.phase + TAU * body / SAMPLE_RATE as f32) % TAU;
                sum += p.amp * env * ((p.phase).sin() + 0.4 * (2.0 * p.phase).sin());
                p.age += 1;
            }
            let noise = self.noise();
            self.pulses.retain(|p| (p.age as f32) < 7.0 * decay * SAMPLE_RATE as f32);
            // o ruído do pulso soa junto com o primeiro instante do pulso mais novo
            if let Some(last) = self.pulses.last() {
                sum += noise * noise_amt * last.amp * (-(last.age as f32) / (0.3 * decay * SAMPLE_RATE as f32)).exp();
            }
            // chiado de admissão: ruído filtrado, mais alto com o giro
            self.hiss_lp += 0.25 * (self.noise() - self.hiss_lp);
            let hiss = self.hiss_lp * t.hiss * load;
            let volume = 0.45 + 0.55 * load;
            *sample = ((sum * per_cylinder + hiss) * volume * 1.4).tanh();
        }
    }
}

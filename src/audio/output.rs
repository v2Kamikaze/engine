//! A saída de som do raylib: alimenta um stream com o sintetizador.

use super::synth::{EngineSynth, Timbre, SAMPLE_RATE};
use crate::ecu::{firing::FiringPlan, Cycle};
use raylib::prelude::{AudioStream, RaylibAudio};

/// Tamanho do stream, em quadros. O raylib divide em dois: cada atualização escreve `CHUNK`.
const BUFFER: i32 = 4096;
const CHUNK: usize = (BUFFER / 2) as usize;

pub struct EngineSound<'a> {
    stream: AudioStream<'a>,
    synth: EngineSynth,
    muted: bool,
    chunk: Vec<f32>,
}

impl<'a> EngineSound<'a> {
    pub fn new(audio: &'a RaylibAudio, plan: &FiringPlan, cycle: Cycle) -> Self {
        audio.set_audio_stream_buffer_size_default(BUFFER);
        let stream = audio.new_audio_stream(SAMPLE_RATE, 32, 1);
        stream.play();
        Self { stream, synth: Self::synth(plan, cycle), muted: false, chunk: vec![0.0; CHUNK] }
    }

    fn synth(plan: &FiringPlan, cycle: Cycle) -> EngineSynth {
        EngineSynth::new(&plan.fire_deg, plan.period_deg, Timbre::for_cycle(cycle))
    }

    /// Troca de motor: o som passa a seguir a ignição e o timbre do novo.
    pub fn set_engine(&mut self, plan: &FiringPlan, cycle: Cycle) {
        self.synth = Self::synth(plan, cycle);
    }

    /// Liga ou desliga o som; devolve se ficou ligado.
    pub fn toggle(&mut self) -> bool {
        self.muted = !self.muted;
        !self.muted
    }

    pub fn is_on(&self) -> bool {
        !self.muted
    }

    /// Alimenta o stream quando ele pede mais. `silent`: pausa (o stream segue, mudo).
    pub fn update(&mut self, rpm: f32, silent: bool) {
        // sem alimentar, o stream repetiria o último bloco: por isso o silêncio também é escrito
        while self.stream.is_processed() {
            if silent || self.muted {
                self.chunk.fill(0.0);
            } else {
                self.synth.fill(rpm, &mut self.chunk);
            }
            if self.stream.update(&self.chunk).is_err() {
                break;
            }
        }
    }
}

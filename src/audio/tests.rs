use super::*;
use crate::{
    ecu::firing::FiringPlan,
    engines::{line_engine, rotary_engine, v_engine},
};

fn synth_of(line: &crate::assembly::AssemblyLine) -> EngineSynth {
    let plan: &FiringPlan = line.firing_plan();
    EngineSynth::new(&plan.fire_deg, plan.period_deg, Timbre::for_cycle(line.cycle()))
}

/// Gera `seconds` de som a um RPM constante, em blocos como os do stream.
fn render(synth: &mut EngineSynth, rpm: f32, seconds: f32) -> Vec<f32> {
    let mut out = vec![0.0; (SAMPLE_RATE as f32 * seconds) as usize];
    for chunk in out.chunks_mut(2048) {
        synth.fill(rpm, chunk);
    }
    out
}

/// Intensidade de `signal` na frequência `hz` (Goertzel).
fn magnitude(signal: &[f32], hz: f32) -> f32 {
    let w = std::f32::consts::TAU * hz / SAMPLE_RATE as f32;
    let (mut re, mut im) = (0.0f32, 0.0f32);
    for (i, s) in signal.iter().enumerate() {
        re += s * (w * i as f32).cos();
        im += s * (w * i as f32).sin();
    }
    (re * re + im * im).sqrt() / signal.len() as f32
}

/// A frequência de disparo é `RPM / 60 × disparos por volta`: 2 por volta num 4 cilindros, 4 num V8,
/// 1 num V2, 2 num rotativo de 2 rotores e 3 num de 3 (cada rotor dispara uma vez por volta).
#[test]
fn the_firing_rate_follows_the_rpm_and_the_number_of_firings_per_turn() {
    let cases = [
        (line_engine(4, Default::default()).unwrap(), 2.0),
        (v_engine(8, Default::default()).unwrap(), 4.0),
        (v_engine(2, Default::default()).unwrap(), 1.0),
        (rotary_engine(2).unwrap(), 2.0),
        (rotary_engine(3).unwrap(), 3.0),
    ];
    for (line, per_turn) in cases {
        for rpm in [800.0, 3000.0, 7000.0] {
            let mut synth = synth_of(&line);
            let seconds = 3.0;
            render(&mut synth, rpm, 0.2); // o RPM sobe de 0 ao alvo no primeiro bloco
            let before = synth.fired();
            render(&mut synth, rpm, seconds);
            let expected = rpm / 60.0 * per_turn * seconds;
            let got = (synth.fired() - before) as f32;
            assert!((got - expected).abs() <= 2.0, "{} at {rpm} rpm: {got} firings, expected {expected}", line.name());
            assert!((synth.fire_rate_hz(rpm) - rpm / 60.0 * per_turn).abs() < 1e-3);
        }
    }
}

/// O som tem o ritmo do disparo: a intensidade do sinal retificado é máxima na frequência de disparo
/// e cai nas frequências vizinhas, em qualquer RPM (o tom sobe junto com o giro).
#[test]
fn the_pitch_is_the_firing_rate_and_rises_with_the_rpm() {
    let line = line_engine(4, Default::default()).unwrap();
    let mut last = 0.0;
    for rpm in [1200.0, 2400.0, 4200.0] {
        let mut synth = synth_of(&line);
        render(&mut synth, rpm, 0.5); // deixa o RPM assentar
        let signal: Vec<f32> = render(&mut synth, rpm, 2.0).iter().map(|s| s.abs()).collect();
        let hz = synth.fire_rate_hz(rpm);
        assert!(hz > last, "the firing rate must grow with the rpm");
        last = hz;
        let at = magnitude(&signal, hz);
        for other in [0.6 * hz, 0.75 * hz, 1.3 * hz, 1.6 * hz] {
            let m = magnitude(&signal, other);
            assert!(at > 2.0 * m, "{rpm} rpm: {at} at the firing rate {hz} Hz, but {m} at {other} Hz");
        }
    }
}

#[test]
fn the_output_is_finite_bounded_and_not_silent() {
    for line in [line_engine(6, Default::default()).unwrap(), v_engine(8, Default::default()).unwrap(), rotary_engine(2).unwrap()] {
        for rpm in [800.0, 7000.0] {
            let mut synth = synth_of(&line);
            let signal = render(&mut synth, rpm, 1.0);
            assert!(signal.iter().all(|s| s.is_finite() && s.abs() <= 1.0), "{}: out of range at {rpm}", line.name());
            let rms = (signal.iter().map(|s| s * s).sum::<f32>() / signal.len() as f32).sqrt();
            assert!(rms > 0.01, "{} at {rpm} rpm is silent (rms {rms})", line.name());
        }
    }
}

#[test]
fn it_gets_louder_with_the_rpm() {
    let line = line_engine(4, Default::default()).unwrap();
    let rms = |rpm: f32| {
        let mut synth = synth_of(&line);
        render(&mut synth, rpm, 0.5);
        let s = render(&mut synth, rpm, 1.0);
        (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt()
    };
    assert!(rms(7000.0) > rms(800.0));
}

#[test]
fn zero_rpm_is_silence_and_fires_nothing() {
    let mut synth = synth_of(&line_engine(4, Default::default()).unwrap());
    let signal = render(&mut synth, 0.0, 0.5);
    assert!(signal.iter().all(|&s| s == 0.0));
    assert_eq!(synth.fired(), 0);
}

/// O RPM muda aos poucos dentro do bloco: uma subida brusca de RPM não pode dar estalo (salto grande
/// entre amostras vizinhas).
#[test]
fn a_sudden_rpm_change_does_not_click() {
    let mut synth = synth_of(&line_engine(4, Default::default()).unwrap());
    render(&mut synth, 800.0, 1.0);
    let mut chunk = vec![0.0; 2048];
    synth.fill(6000.0, &mut chunk);
    let worst = chunk.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    assert!(worst < 0.8, "jump of {worst} between samples");
}

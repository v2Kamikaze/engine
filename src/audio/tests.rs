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
            let peak = signal.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!((0.04..0.5).contains(&rms), "{} at {rpm} rpm: rms {rms} (silent or too loud)", line.name());
            assert!(peak < 0.95, "{} at {rpm} rpm clips (peak {peak})", line.name());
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

/// O RPM muda aos poucos dentro do bloco: de 800 a 6000 RPM a taxa de disparo é a média das duas, não
/// um degrau para nenhuma delas.
#[test]
fn a_sudden_rpm_change_ramps_inside_the_block() {
    let mut synth = synth_of(&line_engine(4, Default::default()).unwrap());
    render(&mut synth, 800.0, 1.0);
    let before = synth.fired();
    let mut chunk = vec![0.0; 2048];
    synth.fill(6000.0, &mut chunk);
    let seconds = 2048.0 / SAMPLE_RATE as f32;
    let fired = (synth.fired() - before) as f32;
    let at = |rpm: f32| synth.fire_rate_hz(rpm) * seconds;
    let average = (at(800.0) + at(6000.0)) / 2.0;
    assert!((fired - average).abs() <= 1.5, "{fired} firings in the block, a ramp gives about {average} (steps would give {} or {})", at(800.0), at(6000.0));
}

/// 8 bits: poucos degraus de amplitude, e cada amostra se repete `hold` vezes.
#[test]
fn the_sound_is_eight_bit() {
    for (line, timbre) in [(line_engine(4, Default::default()).unwrap(), Timbre::PISTON), (rotary_engine(2).unwrap(), Timbre::ROTARY)] {
        let mut synth = synth_of(&line);
        render(&mut synth, 3000.0, 0.2);
        let signal = render(&mut synth, 3000.0, 1.0);
        let mut levels: Vec<i32> = signal.iter().map(|s| (s * timbre.levels as f32 / 2.0).round() as i32).collect();
        for (s, l) in signal.iter().zip(&levels) {
            assert!((s * timbre.levels as f32 / 2.0 - *l as f32).abs() < 1e-4, "{s} is not on a level");
        }
        levels.sort_unstable();
        levels.dedup();
        assert!(levels.len() as u32 <= timbre.levels + 1, "{} amplitude levels", levels.len());
        // as amostras vêm em blocos de `hold` iguais (a troca só acontece nas fronteiras)
        let changes = signal.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(changes <= signal.len() / timbre.hold as usize, "{changes} changes in {} samples with hold {}", signal.len(), timbre.hold);
    }
}

/// Som grave: a energia abaixo de 600 Hz domina a acima de 1,5 kHz, em marcha lenta e em giro alto
/// (a 7000 RPM o disparo de um 4 cilindros já é de 233 Hz, e o de um V8 de 467 Hz).
#[test]
fn the_sound_is_low() {
    let band = |signal: &[f32], lo: u32, hi: u32| (lo..hi).step_by(10).map(|hz| magnitude(signal, hz as f32).powi(2)).sum::<f32>();
    for line in [line_engine(4, Default::default()).unwrap(), v_engine(8, Default::default()).unwrap(), rotary_engine(2).unwrap()] {
        for rpm in [800.0, 3000.0, 7000.0] {
            let mut synth = synth_of(&line);
            render(&mut synth, rpm, 0.3);
            let signal = render(&mut synth, rpm, 0.5);
            let (low, high) = (band(&signal, 20, 600), band(&signal, 1500, 4000));
            assert!(low > 2.0 * high, "{} at {rpm} rpm: low {low}, high {high}", line.name());
        }
    }
}

/// Para ajustar o ganho: `cargo test levels_report -- --ignored --nocapture`.
#[test]
#[ignore]
fn levels_report() {
    for line in [line_engine(4, Default::default()).unwrap(), line_engine(6, Default::default()).unwrap(), v_engine(8, Default::default()).unwrap(), rotary_engine(2).unwrap()] {
        for rpm in [800.0, 3000.0, 7000.0] {
            let mut synth = synth_of(&line);
            render(&mut synth, rpm, 0.3);
            let s = render(&mut synth, rpm, 1.0);
            let rms = (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
            let peak = s.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            println!("{:18} {rpm:5}: rms {rms:.3} peak {peak:.2}", line.name());
        }
    }
}

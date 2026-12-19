use super::*;
use crate::ecu::Cycle;
use hecs::Entity;

fn chamber(phase_deg: f32) -> Chamber {
    Chamber {
        rotor: Entity::DANGLING,
        face: 0,
        cycle: Cycle::Rotary,
        cycle_offset: 0.0,
        phase: phase_deg.to_radians(),
    }
}

/// A fase 0 é o estreitamento de baixo (-90°) e a câmara anda 1° na carcaça a cada 3° de eixo.
#[test]
fn the_chamber_moves_one_degree_on_the_housing_per_three_of_shaft() {
    assert_eq!(chamber(0.0).mid_deg(), -90.0);
    assert_eq!(chamber(270.0).mid_deg(), 0.0);
    assert_eq!(chamber(540.0).mid_deg(), 90.0);
    assert_eq!(chamber(1080.0 - 0.001).mid_deg().round(), 270.0);
}

#[test]
fn a_port_is_inside_the_chamber_only_near_its_middle() {
    let c = chamber(0.0); // meio em -90°
    assert_eq!(c.port_position(-90.0), Some(0.5));
    // 30° adiante na carcaça: um quarto do caminho de 120°
    assert!((c.port_position(-60.0).unwrap() - 0.75).abs() < 1e-6);
    assert!((c.port_position(-120.0).unwrap() - 0.25).abs() < 1e-6);
    // as vedações dos apexes fecham 4° antes das pontas (60° de cada lado do meio)
    assert!(c.port_position(-90.0 + 55.9).is_some());
    assert!(c.port_position(-90.0 + 56.1).is_none());
    assert!(c.port_position(-90.0 - 56.1).is_none());
    assert!(c.port_position(90.0).is_none());
}

/// O ângulo da carcaça dá a volta: -90° e 270° são o mesmo ponto.
#[test]
fn port_angles_wrap_around_the_housing() {
    let c = chamber(0.0);
    assert_eq!(c.port_position(270.0), c.port_position(-90.0));
    assert_eq!(c.port_position(-450.0), c.port_position(-90.0));
}

/// Onde cada porta do 13B abre: a admissão fica aberta durante toda a admissão e o escape durante todo
/// o escape; a admissão não abre na expansão e o escape não abre na compressão.
#[test]
fn the_13b_ports_open_during_their_own_strokes() {
    use crate::{data::RotorData, ecu::Stroke};
    let ports = RotorData::mazda_13b().unwrap().shape.ports;
    let phases = |stroke: Stroke| {
        (0..1080)
            .map(|p| p as f32 + 0.5)
            .filter(move |&p| Cycle::Rotary.stroke(p.to_radians()) == stroke)
    };
    for p in phases(Stroke::Intake) {
        assert!(
            chamber(p).port_position(ports.intake_deg).is_some(),
            "intake port closed at phase {p} of the intake"
        );
    }
    for p in phases(Stroke::Exhaust) {
        assert!(
            chamber(p).port_position(ports.exhaust_deg).is_some(),
            "exhaust port closed at phase {p} of the exhaust"
        );
    }
    for p in phases(Stroke::Power) {
        assert!(
            chamber(p).port_position(ports.intake_deg).is_none(),
            "intake port open at phase {p} of the power stroke"
        );
    }
    for p in phases(Stroke::Compression) {
        assert!(
            chamber(p).port_position(ports.exhaust_deg).is_none(),
            "exhaust port open at phase {p} of the compression"
        );
    }
}

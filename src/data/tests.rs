use super::*;
use crate::{data::documented, engines::registry};

type Load = fn() -> Result<EngineTable, crate::assembly::BuildError>;

const ENGINES: [(&str, Load); 4] = [
    ("line", EngineTable::line),
    ("v", EngineTable::v),
    ("vr", EngineTable::vr),
    ("w", EngineTable::w),
];

/// Cada tabela tem uma entrada para exatamente as contagens que o motor aceita.
#[test]
fn every_engine_table_matches_the_cylinder_counts_of_its_engine() {
    let reg = registry();
    let counts = |id: &str| {
        let design = reg
            .designs()
            .iter()
            .find(|d| d.id() == id)
            .unwrap_or_else(|| panic!("no design {id}"));
        let spec = design
            .params()
            .into_iter()
            .find(|s| s.key == "cylinders")
            .unwrap();
        spec.values()
            .into_iter()
            .map(|v| v as usize)
            .collect::<Vec<_>>()
    };
    for (name, load) in ENGINES {
        let want = counts(name);
        let table = load().unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut have: Vec<usize> = table.firing.iter().map(|e| e.cylinders).collect();
        have.sort_unstable();
        assert_eq!(
            have, want,
            "{name}: the table and the engine disagree on the cylinder counts"
        );
        for n in want {
            table
                .firing_spec(n)
                .unwrap_or_else(|e| panic!("{name} {n}: {e}"));
        }
    }
}

/// Todo número de ignição diz de onde vem: `model:` quando é escolha do modelo, senão uma fonte.
#[test]
fn every_firing_entry_says_where_it_comes_from() {
    use crate::ecu::firing::Basis;
    for (name, load) in ENGINES {
        for e in load().unwrap().firing {
            assert!(
                !e.source.trim().is_empty(),
                "{name} {}: no source",
                e.cylinders
            );
            let model = e.source.starts_with("model:");
            assert_eq!(
                e.basis == Basis::Model,
                model,
                "{name} {}: basis {:?} disagrees with the source text",
                e.cylinders,
                e.basis
            );
        }
    }
}

/// Um tipo de motor só pode ter ângulo se o dado trouxer: V, VR e W precisam dele.
#[test]
fn angles_are_present_where_the_geometry_needs_them() {
    assert_eq!(EngineTable::v().unwrap().angle_deg(8).unwrap(), 90.0);
    assert_eq!(EngineTable::vr().unwrap().angle_deg(6).unwrap(), 15.0);
    let w = EngineTable::w().unwrap();
    assert_eq!(
        [
            w.angle_deg(8).unwrap(),
            w.angle_deg(12).unwrap(),
            w.angle_deg(16).unwrap()
        ],
        [72.0, 72.0, 90.0]
    );
    assert!(EngineTable::line().unwrap().angle_deg(4).is_err());
}

#[test]
fn a_missing_count_is_an_error_not_a_panic() {
    assert!(EngineTable::line().unwrap().firing_spec(99).is_err());
    assert!(
        EngineTable::parse(
            "name = 'x'\nfiring = [{ cylinders = 2, basis = 'model', source = 'model: x' }]"
        )
        .unwrap()
        .firing_spec(2)
        .is_err()
    );
    assert!(EngineTable::parse("isto não é toml").is_err());
}

fn leaf_keys(prefix: &str, value: &toml::Value, out: &mut Vec<String>) {
    match value {
        toml::Value::Table(t) => t
            .iter()
            .for_each(|(k, v)| leaf_keys(&format!("{prefix}.{k}"), v, out)),
        _ => out.push(prefix.to_string()),
    }
}

/// Cada número do rotor tem uma origem em `docs/origem-dos-dados.md`, e só as três formas conhecidas.
#[test]
fn every_rotor_number_has_a_provenance() {
    let text = include_str!("../../data/rotors/mazda_13b.toml");
    let raw: toml::Value = toml::from_str(text).unwrap();
    let mut keys = Vec::new();
    leaf_keys("shape", &raw["shape"], &mut keys);
    let documented = documented();
    for key in &keys {
        let why = documented
            .get(key)
            .unwrap_or_else(|| panic!("{key} has no provenance"));
        assert!(
            ["source:", "model:", "memory:"]
                .iter()
                .any(|p| why.starts_with(p)),
            "{key}: provenance '{why}'"
        );
    }
    for key in documented.keys().filter(|k| k.starts_with("shape.")) {
        assert!(
            keys.contains(key),
            "provenance for {key}, which is not in the shape"
        );
    }
}

/// As engrenagens do rotor precisam ser coerentes com a excentricidade e com a relação 3:2 dos dentes.
#[test]
fn the_rotor_gears_agree_with_the_eccentricity() {
    let s = RotorData::mazda_13b().unwrap().shape;
    assert_eq!(s.gears.rotor_r - s.gears.fixed_r, s.e);
    assert_eq!(
        s.gears.rotor_r * s.gears.fixed_teeth as f32,
        s.gears.fixed_r * s.gears.rotor_teeth as f32,
        "the pitch radii must follow the teeth"
    );
}

/// Portas e velas estão onde a ignição e o escape as esperam: a vela principal fica no ponto de
/// disparo (+90°), e as portas fora dele.
#[test]
fn ports_and_plugs_are_placed_around_the_firing_point() {
    let p = RotorData::mazda_13b().unwrap().shape.ports;
    assert_eq!(p.plug_degs.iter().sum::<f32>() / 2.0, 90.0);
    assert!(p.intake_deg != p.exhaust_deg);
    assert!(
        p.plug_degs
            .iter()
            .all(|d| (d - p.intake_deg).abs() > 30.0 && (d - p.exhaust_deg).abs() > 30.0)
    );
}

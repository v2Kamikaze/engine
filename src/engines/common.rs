//! Parâmetros e geometria que os motores alternativos (pistão e biela) têm em comum.

use crate::{
    assembly::{ParamSpec, Params},
    parts::Geometry,
};

/// Número de cilindros, com a regra do motor.
pub const fn cylinders_param(min: i32, max: i32, step: i32, default: i32) -> ParamSpec {
    ParamSpec { key: "cylinders", label: "cylinders", unit: "", min, max, step, default }
}

/// Diâmetro do cilindro e curso, comuns a todos os alternativos. Os padrões são os da
/// `Geometry::standard()`, e os limites mantêm os blocos dentro do espaçamento entre moentes.
pub fn geometry_params() -> [ParamSpec; 2] {
    [
        ParamSpec { key: "bore", label: "bore", unit: "mm", min: 64, max: 86, step: 2, default: 78 },
        ParamSpec { key: "stroke", label: "stroke", unit: "mm", min: 60, max: 90, step: 2, default: 76 },
    ]
}

/// Todos os parâmetros de um motor alternativo: cilindros, diâmetro e curso.
pub fn reciprocating_params(cylinders: ParamSpec) -> Vec<ParamSpec> {
    let [bore, stroke] = geometry_params();
    vec![cylinders, bore, stroke]
}

/// Lê diâmetro e curso de `params` sobre a geometria padrão.
pub fn geometry_from(params: &Params) -> Geometry {
    Geometry::standard().with_bore(params.get("bore") as f32).with_stroke(params.get("stroke") as f32)
}

/// Valida os parâmetros de geometria. `design` só aparece na mensagem.
pub fn check_geometry(design: &str, params: &Params) -> Result<(), crate::assembly::BuildError> {
    for spec in geometry_params() {
        spec.check(design, params.get(spec.key))?;
    }
    Ok(())
}

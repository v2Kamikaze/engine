//! Parâmetros e geometria que os motores alternativos (pistão e biela) têm em comum.

use crate::{
    assembly::{
        AssemblyLineBuilder, BlocksStation, BuildError, CrankshaftStation, CylindersStation, Domain, ParamSpec, Params, PistonsStation,
    },
    data::EngineTable,
    ecu::firing::FiringSpec,
    parts::{BlockSpec, Geometry},
};

/// O que todo motor de pistão e biela declara: quais contagens de cilindros existem e como cada uma
/// dispara. A ignição é do motor, então cada um responde à sua maneira: uns dão a ordem publicada
/// (`FiringSpec::Order`) e outros o virabrequim (`FiringSpec::Crank`). Os números ficam em
/// `data/engines/`, com a fonte ao lado.
pub trait Reciprocating {
    /// Contagens de cilindros aceitas (e a padrão).
    const CYLINDERS: ParamSpec;

    /// A tabela de dados do motor (ignição e ângulos).
    fn table() -> Result<EngineTable, BuildError>;

    /// Ignição de um motor de `cylinders` cilindros. Só é chamada com contagens de `CYLINDERS`.
    fn firing_spec(cylinders: usize) -> Result<FiringSpec, BuildError> {
        Self::table()?.firing_spec(cylinders)
    }
}

/// Número de cilindros: só as contagens que existiram (`values`, em ordem crescente).
pub const fn cylinders_param(values: &'static [i32], default: i32) -> ParamSpec {
    ParamSpec { key: "cylinders", label: "cylinders", unit: "", domain: Domain::Values(values), default, scale: 1 }
}

/// Medidas do pistão: diâmetro, curso, biela e relação de compressão. Os padrões são os da
/// `Geometry::standard()`; os limites mantêm os blocos dentro do espaçamento entre moentes.
pub fn geometry_params() -> [ParamSpec; 4] {
    [
        ParamSpec { key: "bore", label: "bore", unit: "mm", domain: Domain::Range { min: 64, max: 86, step: 2 }, default: 78, scale: 1 },
        ParamSpec { key: "stroke", label: "stroke", unit: "mm", domain: Domain::Range { min: 60, max: 90, step: 2 }, default: 76, scale: 1 },
        ParamSpec { key: "rod", label: "rod length", unit: "mm", domain: Domain::Range { min: 100, max: 180, step: 2 }, default: 130, scale: 1 },
        ParamSpec { key: "compression", label: "compression", unit: ":1", domain: Domain::Range { min: 80, max: 140, step: 5 }, default: 100, scale: 10 },
    ]
}

/// Todos os parâmetros de um motor alternativo: cilindros e as medidas do pistão.
pub fn reciprocating_params(cylinders: ParamSpec) -> Vec<ParamSpec> {
    let [bore, stroke, rod, compression] = geometry_params();
    vec![cylinders, bore, stroke, rod, compression]
}

/// Lê as medidas de `params` sobre a geometria padrão.
fn geometry_from(params: &Params) -> Geometry {
    let [_, _, _, compression] = geometry_params();
    Geometry::standard()
        .with_bore(params.get("bore") as f32)
        .with_stroke(params.get("stroke") as f32)
        .with_rod(params.get("rod") as f32)
        .with_compression(compression.real(params.get("compression")))
}

/// Valida os parâmetros de geometria. `design` só aparece na mensagem.
fn check_geometry(design: &str, params: &Params) -> Result<(), BuildError> {
    for spec in geometry_params() {
        spec.check(design, params.get(spec.key))?;
    }
    Ok(())
}

/// Lê `cylinders` e as medidas de `params`, validando-as. `design` só aparece na mensagem de erro;
/// a contagem de cilindros quem valida é o builder do motor.
pub fn reciprocating_args(design: &str, params: &Params) -> Result<(usize, Geometry), BuildError> {
    check_geometry(design, params)?;
    Ok((params.get("cylinders") as usize, geometry_from(params)))
}

/// A parte de baixo que os motores de pistão e biela têm em comum: virabrequim, cilindros, bloco e
/// pistões. `pin_spacing` é a distância entre moentes, que cada motor escolhe.
pub fn reciprocating_bottom_end(line: AssemblyLineBuilder, geometry: Geometry, pin_spacing: f32) -> AssemblyLineBuilder {
    line.piston(geometry.specs(0)).bottom_end(CrankshaftStation::new(geometry.crank(true, pin_spacing)))
        .bottom_end(CylindersStation::new(geometry))
        .bottom_end(BlocksStation::new(BlockSpec::default()))
        .bottom_end(PistonsStation::new(geometry.piston()))
}

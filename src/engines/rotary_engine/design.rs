use super::rotary_engine_from;
use crate::engines::common::{SUPERCHARGER, TURBO_BOOST, boost_kpa};
use crate::{
    assembly::{AssemblyLine, BuildError, Domain, EngineDesign, ParamSpec, Params},
    ecu::RotarySpecs,
};

/// O tipo de motor, para o registro.
pub struct RotaryEngine;

impl RotaryEngine {
    /// Quantos rotores: 2 é o 13B (medidas e disparo conferidos); 3 é o 20B (de memória: não
    /// conferi a fonte nesta sessão, mas o disparo segue a mesma regra).
    pub const ROTORS: ParamSpec = ParamSpec {
        key: "rotors",
        label: "rotors",
        unit: "",
        domain: Domain::Values(&[2, 3]),
        default: 2,
        scale: 1,
    };
    /// Raio gerador (do centro do rotor ao apex): 105 mm no 13B.
    pub const RADIUS: ParamSpec = ParamSpec {
        key: "radius",
        label: "radius R",
        unit: "mm",
        domain: Domain::Range {
            min: 100,
            max: 125,
            step: 5,
        },
        default: 105,
        scale: 1,
    };
    /// Excentricidade: 15 mm no 13B. Com o raio acima, `R / e` fica entre 6,25 e 10,4: o rotor não
    /// toca a carcaça (teste `every_allowed_size_keeps_the_rotor_inside_the_housing`).
    pub const ECCENTRICITY: ParamSpec = ParamSpec {
        key: "eccentricity",
        label: "eccentricity e",
        unit: "mm",
        domain: Domain::Range {
            min: 12,
            max: 16,
            step: 1,
        },
        default: 15,
        scale: 1,
    };
    /// Largura do rotor: 80 mm no 13B.
    pub const WIDTH: ParamSpec = ParamSpec {
        key: "width",
        label: "rotor width",
        unit: "mm",
        domain: Domain::Range {
            min: 60,
            max: 100,
            step: 5,
        },
        default: 80,
        scale: 1,
    };
    /// Relação de compressão: escolha do modelo (não conferi o valor do 13B).
    pub const COMPRESSION: ParamSpec = ParamSpec {
        key: "compression",
        label: "compression",
        unit: ":1",
        domain: Domain::Range {
            min: 80,
            max: 110,
            step: 5,
        },
        default: 90,
        scale: 10,
    };

    pub const ALL: [ParamSpec; 7] = [
        Self::ROTORS,
        Self::RADIUS,
        Self::ECCENTRICITY,
        Self::WIDTH,
        Self::COMPRESSION,
        TURBO_BOOST,
        SUPERCHARGER,
    ];

    /// As medidas de `params`, validadas.
    pub fn specs(params: &Params) -> Result<RotarySpecs, BuildError> {
        for spec in Self::ALL {
            spec.check("rotary", params.get(spec.key))?;
        }
        Ok(RotarySpecs {
            rotors: params.get("rotors") as usize,
            r: params.get("radius") as f32,
            e: params.get("eccentricity") as f32,
            width: params.get("width") as f32,
            compression: Self::COMPRESSION.real(params.get("compression")),
            boost_kpa: boost_kpa(&TURBO_BOOST, params.get("boost")),
            sc_kpa: boost_kpa(&SUPERCHARGER, params.get("supercharger")),
        })
    }
}

impl EngineDesign for RotaryEngine {
    fn id(&self) -> &'static str {
        "rotary"
    }
    fn label(&self) -> &'static str {
        "Rotary"
    }
    fn describe(&self) -> &'static str {
        "Wankel: a triangular rotor on an eccentric shaft. Each rotor fires once per shaft turn."
    }
    fn params(&self) -> Vec<ParamSpec> {
        Self::ALL.to_vec()
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        rotary_engine_from(Self::specs(params)?)
    }
}

use super::{BuildContext, BuildError, CylinderSlot, Product, Station};
use crate::{
    ecs::{Engine, PartOf},
    ecu::firing::{FiringGeometry, FiringPlan, FiringSpec},
    ecu::{Cycle, PistonSpecs, RotarySpecs, Specs},
};
use hecs::{Entity, World};
use raylib::prelude::Vector2;
use std::collections::HashSet;

/// Uma linha de montagem pronta: a planta dos cilindros, a ignição calculada e as estações das
/// duas seções. Montar um motor (`assemble`) cria uma entidade `Engine` nova a cada chamada.
pub struct AssemblyLine {
    name: String,
    cycle: Cycle,
    slots: Vec<CylinderSlot>,
    plan: FiringPlan,
    bottom_end: Vec<Box<dyn Station>>,
    top_end: Vec<Box<dyn Station>>,
    unit: &'static str,
    unit_count: usize,
    specs: Specs,
}

impl AssemblyLine {
    pub fn builder(name: impl Into<String>) -> AssemblyLineBuilder {
        AssemblyLineBuilder {
            name: name.into(),
            cycle: Cycle::FourStroke,
            slots: Vec::new(),
            firing: None,
            bottom_end: Vec::new(),
            top_end: Vec::new(),
            unit: "cylinder",
            unit_count: None,
            specs: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// As medidas do motor (cilindrada, compressão...), calculadas das medidas dele.
    pub fn specs(&self) -> &Specs {
        &self.specs
    }

    pub fn cylinder_count(&self) -> usize {
        self.slots.len()
    }

    /// Quantas unidades o motor tem, na unidade dele: `4 cylinders`, `2 rotors`.
    pub fn units_text(&self) -> String {
        let n = self.unit_count;
        format!("{n} {}{}", self.unit, if n == 1 { "" } else { "s" })
    }

    /// Plano de ignição calculado ao construir a linha (não depende do mundo).
    pub fn firing_plan(&self) -> &FiringPlan {
        &self.plan
    }

    /// Nome das estações na ordem em que rodam (parte de baixo, depois parte de cima).
    pub fn station_names(&self) -> Vec<&'static str> {
        self.stations().map(|s| s.name()).collect()
    }

    fn stations(&self) -> impl Iterator<Item = &dyn Station> {
        self.bottom_end
            .iter()
            .chain(self.top_end.iter())
            .map(|s| s.as_ref())
    }

    /// Monta um motor em `world` com o virabrequim em `origin`. Devolve a entidade raiz. Se uma
    /// estação falhar, remove o que já foi montado.
    pub fn assemble(
        &self,
        world: &mut World,
        origin: Vector2,
        rpm: f32,
    ) -> Result<Entity, BuildError> {
        let engine = world.spawn((Engine {
            name: self.name.clone(),
        },));
        let mut ctx = BuildContext::new(
            world,
            engine,
            origin,
            rpm,
            self.cycle,
            &self.slots,
            &self.plan,
        );
        for station in self.stations() {
            let before: HashSet<Entity> = ctx.world.iter().map(|e| e.entity()).collect();
            let result = station
                .run(&mut ctx)
                .map_err(|e| e.in_station(station.name()));
            // toda peça nova passa a pertencer a este motor
            let created: Vec<Entity> = ctx
                .world
                .iter()
                .map(|e| e.entity())
                .filter(|e| !before.contains(e))
                .collect();
            for part in created {
                let _ = ctx.world.insert_one(part, PartOf(engine));
            }
            if let Err(e) = result {
                super::despawn_engine(ctx.world, engine);
                return Err(e);
            }
        }
        Ok(engine)
    }
}

/// Monta uma [`AssemblyLine`] declarando a planta, a ignição e as estações de cada seção.
///
/// ```ignore
/// AssemblyLine::builder("em linha 4")
///     .slots(slots)
///     .firing(FiringSpec::order([0, 2, 3, 1], Basis::Reference))
///     .bottom_end(CrankshaftStation::new(crank))
///     .bottom_end(CylindersStation::new(geometry))
///     .top_end(HeadStation::new(Direct2ValveHead::standard()))
///     .build()?;
/// ```
pub struct AssemblyLineBuilder {
    name: String,
    cycle: Cycle,
    slots: Vec<CylinderSlot>,
    firing: Option<FiringSpec>,
    bottom_end: Vec<Box<dyn Station>>,
    top_end: Vec<Box<dyn Station>>,
    unit: &'static str,
    unit_count: Option<usize>,
    specs: Option<Specs>,
}

impl AssemblyLineBuilder {
    pub fn cycle(mut self, cycle: Cycle) -> Self {
        self.cycle = cycle;
        self
    }

    /// O que o motor conta no título (`rotor`, com quantos); o padrão é `cylinder` e o número de câmaras.
    pub fn units(mut self, unit: &'static str, count: usize) -> Self {
        self.unit = unit;
        self.unit_count = Some(count);
        self
    }

    /// Motor de pistão e biela: as medidas de um cilindro (a contagem vem da planta).
    pub fn piston(mut self, specs: PistonSpecs) -> Self {
        self.specs = Some(Specs::Piston(specs));
        self
    }

    /// Motor rotativo.
    pub fn rotary(mut self, specs: RotarySpecs) -> Self {
        self.specs = Some(Specs::Rotary(specs));
        self
    }

    /// A planta: um `CylinderSlot` por cilindro, na ordem de numeração.
    pub fn slots(mut self, slots: Vec<CylinderSlot>) -> Self {
        self.slots = slots;
        self
    }

    /// A ignição do motor: a ordem publicada ou o virabrequim, declarada pelo próprio motor.
    pub fn firing(mut self, spec: FiringSpec) -> Self {
        self.firing = Some(spec);
        self
    }

    /// Estação da parte de baixo (virabrequim, cilindros, bloco, pistões).
    pub fn bottom_end(mut self, station: impl Station + 'static) -> Self {
        self.bottom_end.push(Box::new(station));
        self
    }

    /// Estação da parte de cima (cabeçotes, válvulas, comandos).
    pub fn top_end(mut self, station: impl Station + 'static) -> Self {
        self.top_end.push(Box::new(station));
        self
    }

    /// Valida a ordem das estações, calcula a ignição e devolve a linha.
    pub fn build(self) -> Result<AssemblyLine, BuildError> {
        if self.slots.is_empty() {
            return Err(BuildError::InvalidParam(format!(
                "{}: o motor precisa de ao menos um cilindro",
                self.name
            )));
        }
        let mut have: Vec<Product> = Vec::new();
        for station in self.bottom_end.iter().chain(self.top_end.iter()) {
            if let Some(&missing) = station.needs().iter().find(|p| !have.contains(p)) {
                return Err(BuildError::MissingProduct {
                    station: station.name(),
                    product: missing,
                });
            }
            have.extend_from_slice(station.provides());
        }
        let specs = match self.specs {
            Some(Specs::Piston(p)) => Specs::Piston(PistonSpecs {
                cylinders: self.slots.len(),
                ..p
            }),
            Some(rotary) => rotary,
            None => {
                return Err(BuildError::InvalidParam(format!(
                    "{}: o motor não declarou as medidas",
                    self.name
                )));
            }
        };
        // o motor com turbo ganha a peça do turbo, do tamanho do cilindro
        let mut top_end = self.top_end;
        if specs.boost_kpa() > 0.0 {
            // o rotativo é medido inteiro pela vista; no motor de pistão o bloco passa da caixa medida
            let (scale, gap) = match specs {
                Specs::Piston(p) => (p.bore, p.bore * 1.3),
                Specs::Rotary(r) => (r.r * 0.75, 20.0),
            };
            top_end.push(Box::new(super::stations::TurbochargerStation::new(
                scale, gap,
            )));
        }
        if specs.sc_kpa() > 0.0 {
            let (scale, gap) = match specs {
                Specs::Piston(p) => (p.bore, p.bore * 1.3),
                Specs::Rotary(r) => (r.r * 0.75, 20.0),
            };
            top_end.push(Box::new(super::stations::SuperchargerStation::new(
                scale, gap,
            )));
        }
        let unit_count = self.unit_count.unwrap_or(self.slots.len());
        let axes: Vec<f64> = self
            .slots
            .iter()
            .map(|s| s.angle_deg as f64 - 90.0)
            .collect();
        let pins: Vec<usize> = self.slots.iter().map(|s| s.pin).collect();
        let Some(spec) = &self.firing else {
            return Err(BuildError::InvalidParam(format!(
                "{}: o motor não declarou a ignição",
                self.name
            )));
        };
        let geometry = FiringGeometry {
            axes_deg: &axes,
            pins: &pins,
            period_deg: self.cycle.period().to_degrees(),
            fire_phase_deg: self.cycle.fire_phase_deg(),
        };
        let plan = spec
            .plan(&geometry)
            .map_err(|e| BuildError::InvalidParam(format!("{}: {e}", self.name)))?;
        Ok(AssemblyLine {
            name: self.name,
            cycle: self.cycle,
            slots: self.slots,
            plan,
            bottom_end: self.bottom_end,
            top_end,
            unit: self.unit,
            unit_count,
            specs,
        })
    }
}

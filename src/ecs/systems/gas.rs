//! Gás das câmaras como partículas: entra pela admissão, queima na expansão e sai pelo escape. É só
//! visual; não alimenta a cinemática.
//!
//! As regras que valem para qualquer motor ficam aqui: a cor (o estado) do gás muda com o tempo do
//! ciclo, as sobras do ciclo anterior somem na admissão, o gás tem um limite por câmara e a
//! entrada é por pulsos. O que depende da forma da câmara (como a partícula se move, onde fica a
//! admissão e o escape) é de cada [`ChamberSpace`]: `piston_gas` (cilindro) e `rotary_gas` (rotor).

use super::{piston_gas::PistonSpace, rng::Rng, rotary_gas::RotarySpace};
use crate::{ecs::GasKind, ecu::Stroke};
use hecs::{Component, Entity, World};
use std::collections::HashMap;

/// Uma partícula de gás, de qualquer tipo de câmara.
pub trait Gas: Component {
    /// A câmara em que a partícula está.
    fn chamber(&self) -> Entity;
    fn kind(&self) -> GasKind;
    fn set_kind(&mut self, kind: GasKind);
}

/// O que acontece com a partícula depois de se mover.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fate {
    Stay,
    /// Saiu pelo escape.
    Vanish,
}

/// A forma de uma câmara: onde o gás se move e por onde entra e sai.
pub trait ChamberSpace {
    type Gas: Gas;
    /// O estado de uma câmara neste quadro (tempo do ciclo, portas...).
    type Chamber;
    /// Quantas partículas cabem numa câmara.
    const CAPACITY: usize;

    /// Uma entrada para cada câmara do mundo.
    fn chambers(world: &World) -> HashMap<Entity, Self::Chamber>;
    fn stroke(chamber: &Self::Chamber) -> Stroke;
    /// Move a partícula (agitação, escape puxando, paredes). `dcrank`: giro do eixo no quadro, em rad.
    fn advance(
        chamber: &Self::Chamber,
        gas: &mut Self::Gas,
        dt: f32,
        dcrank: f32,
        rng: &mut Rng,
    ) -> Fate;
    /// A chama já chegou a este gás? Só importa na expansão, para a mistura fresca que ainda não queimou: por
    /// padrão a câmara toda queima de uma vez; os cilindros de pistão fazem a chama sair da vela.
    fn flame_reaches(_chamber: &Self::Chamber, _gas: &Self::Gas) -> bool {
        true
    }
    /// As partículas novas que entram pela admissão. `room` é quantas ainda cabem.
    fn inlet(
        owner: Entity,
        chamber: &Self::Chamber,
        dcrank: f32,
        room: usize,
        rng: &mut Rng,
    ) -> Vec<Self::Gas>;
}

/// O estado do gás depois de o ciclo chegar em `stroke`: a mistura fresca queima na expansão e o gás
/// queimando vira queimado no escape.
pub fn retag(stroke: Stroke, kind: GasKind) -> GasKind {
    match (stroke, kind) {
        (Stroke::Power, GasKind::Fresh) => GasKind::Burning,
        (Stroke::Exhaust, GasKind::Burning) => GasKind::Spent,
        (_, kind) => kind,
    }
}

/// As sobras do ciclo anterior somem aos poucos durante a admissão.
pub fn leftover_fades(stroke: Stroke, kind: GasKind, dt: f32, rng: &mut Rng) -> bool {
    stroke == Stroke::Intake && kind != GasKind::Fresh && rng.next_f32() < 4.0 * dt
}

/// Atrito do gás num quadro de `dt` segundos.
pub fn damping(dt: f32) -> f32 {
    (1.0 - 2.0 * dt).max(0.0)
}

/// Quantas partículas entram num quadro: `expected` em média (a parte fracionária é sorteada), sem
/// passar de `room`.
pub fn inflow(expected: f32, room: usize, rng: &mut Rng) -> usize {
    (expected as usize + usize::from(rng.next_f32() < expected.fract())).min(room)
}

/// Um quadro do gás de todos os motores do mundo (cilindros e rotores).
pub fn step(world: &mut World, dt: f32, dcrank: f32, rng: &mut Rng) {
    step_space::<PistonSpace>(world, dt, dcrank, rng);
    step_space::<RotarySpace>(world, dt, dcrank, rng);
}

/// Um quadro do gás de um tipo de câmara. `dt`: segundos de simulação; `dcrank`: giro do eixo (rad).
pub fn step_space<S: ChamberSpace>(world: &mut World, dt: f32, dcrank: f32, rng: &mut Rng) {
    if dt <= 0.0 {
        return;
    }
    let chambers = S::chambers(world);
    let mut counts: HashMap<Entity, usize> = HashMap::new();
    let mut gone = Vec::new();
    for (e, gas) in world.query_mut::<(Entity, &mut S::Gas)>() {
        let Some(chamber) = chambers.get(&gas.chamber()) else {
            gone.push(e);
            continue;
        };
        let stroke = S::stroke(chamber);
        if stroke != Stroke::Power || gas.kind() != GasKind::Fresh || S::flame_reaches(chamber, gas)
        {
            gas.set_kind(retag(stroke, gas.kind()));
        }
        if leftover_fades(stroke, gas.kind(), dt, rng)
            || S::advance(chamber, gas, dt, dcrank, rng) == Fate::Vanish
        {
            gone.push(e);
            continue;
        }
        *counts.entry(gas.chamber()).or_insert(0) += 1;
    }
    for e in gone {
        let _ = world.despawn(e);
    }
    let mut fresh = Vec::new();
    for (&owner, chamber) in &chambers {
        let room = S::CAPACITY.saturating_sub(counts.get(&owner).copied().unwrap_or(0));
        fresh.extend(S::inlet(owner, chamber, dcrank, room, rng));
    }
    for gas in fresh {
        world.spawn((gas,));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_gas_burns_in_the_power_stroke_and_burnt_gas_is_spent_in_the_exhaust() {
        assert_eq!(retag(Stroke::Power, GasKind::Fresh), GasKind::Burning);
        assert_eq!(retag(Stroke::Exhaust, GasKind::Burning), GasKind::Spent);
        for stroke in [Stroke::Intake, Stroke::Compression] {
            for kind in [GasKind::Fresh, GasKind::Burning, GasKind::Spent] {
                assert_eq!(
                    retag(stroke, kind),
                    kind,
                    "{stroke:?} must not change {kind:?}"
                );
            }
        }
        assert_eq!(retag(Stroke::Power, GasKind::Spent), GasKind::Spent);
        assert_eq!(retag(Stroke::Exhaust, GasKind::Fresh), GasKind::Fresh);
    }

    #[test]
    fn only_leftovers_fade_and_only_during_the_intake() {
        let mut rng = Rng::new(7);
        for _ in 0..200 {
            assert!(!leftover_fades(
                Stroke::Intake,
                GasKind::Fresh,
                1.0,
                &mut rng
            ));
            assert!(!leftover_fades(
                Stroke::Power,
                GasKind::Spent,
                1.0,
                &mut rng
            ));
        }
        // com dt grande o sorteio sempre passa
        assert!(leftover_fades(
            Stroke::Intake,
            GasKind::Spent,
            1.0,
            &mut rng
        ));
    }

    #[test]
    fn inflow_respects_the_room_and_averages_the_expected_value() {
        let mut rng = Rng::new(11);
        assert_eq!(inflow(50.0, 3, &mut rng), 3);
        assert_eq!(inflow(50.0, 0, &mut rng), 0);
        let total: usize = (0..20_000).map(|_| inflow(2.4, 100, &mut rng)).sum();
        let mean = total as f32 / 20_000.0;
        assert!((mean - 2.4).abs() < 0.05, "mean {mean}");
    }

    #[test]
    fn damping_stays_between_zero_and_one() {
        assert_eq!(damping(0.0), 1.0);
        assert_eq!(damping(10.0), 0.0);
        assert!((0.0..=1.0).contains(&damping(0.016)));
    }
}

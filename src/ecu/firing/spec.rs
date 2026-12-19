use super::{Basis, FiringGeometry, FiringPlan};

/// Como um motor declara a sua ignição.
#[derive(Clone, Debug)]
pub enum FiringSpec {
    /// Ordem de ignição (índices de cilindro a partir de 0), com disparos uniformes.
    Order { order: Vec<usize>, basis: Basis },
    /// Virabrequim dado: fase (graus) de cada moente e volta do ciclo (0 ou 1) de cada cilindro.
    Crank {
        pin_phases_deg: Vec<f64>,
        turns: Vec<usize>,
        basis: Basis,
    },
}

impl FiringSpec {
    pub fn order(order: impl Into<Vec<usize>>, basis: Basis) -> Self {
        Self::Order {
            order: order.into(),
            basis,
        }
    }

    pub fn crank(
        pin_phases_deg: impl Into<Vec<f64>>,
        turns: impl Into<Vec<usize>>,
        basis: Basis,
    ) -> Self {
        Self::Crank {
            pin_phases_deg: pin_phases_deg.into(),
            turns: turns.into(),
            basis,
        }
    }

    /// Calcula o plano. Erro se a declaração não for coerente com a geometria.
    pub fn plan(&self, g: &FiringGeometry) -> Result<FiringPlan, String> {
        let n = g.axes_deg.len();
        let revs = ((g.period_deg / 360.0).round() as usize).max(1);
        match self {
            FiringSpec::Order { order, basis } => {
                let mut seen = vec![false; n];
                if order.len() != n
                    || order
                        .iter()
                        .any(|&i| i >= n || std::mem::replace(&mut seen[i], true))
                {
                    return Err(format!(
                        "a ordem de ignição {order:?} não é uma permutação dos {n} cilindros"
                    ));
                }
                let step = g.period_deg / n as f64;
                let mut phases = vec![0.0; n];
                let mut turns = vec![0usize; n];
                for (slot, &i) in order.iter().enumerate() {
                    let target = slot as f64 * step;
                    // fire = axis - fase + ignição - 360 * volta (mod período)
                    phases[i] = (g.axes_deg[i] + g.fire_phase_deg - target).rem_euclid(360.0);
                    let turn = (g.axes_deg[i] - phases[i] + g.fire_phase_deg - target) / 360.0;
                    turns[i] = (turn.round() as i64).rem_euclid(revs as i64) as usize;
                }
                Ok(FiringPlan::derive(g, phases, turns, *basis))
            }
            FiringSpec::Crank {
                pin_phases_deg,
                turns,
                basis,
            } => {
                let pin_count = g.pins.iter().map(|p| p + 1).max().unwrap_or(0);
                if pin_phases_deg.len() != pin_count
                    || turns.len() != n
                    || turns.iter().any(|&t| t >= revs)
                {
                    return Err(format!(
                        "virabrequim incoerente: {} fases para {pin_count} moentes, {} voltas para {n} cilindros",
                        pin_phases_deg.len(),
                        turns.len()
                    ));
                }
                let phases = g.pins.iter().map(|&p| pin_phases_deg[p]).collect();
                Ok(FiringPlan::derive(g, phases, turns.clone(), *basis))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecu::firing::assert_one_at_a_time;

    fn geometry<'a>(axes: &'a [f64], pins: &'a [usize]) -> FiringGeometry<'a> {
        FiringGeometry {
            axes_deg: axes,
            pins,
            period_deg: 720.0,
            fire_phase_deg: 360.0,
        }
    }

    #[test]
    fn order_gives_even_firing_and_the_crank_of_a_real_inline_4() {
        let (axes, pins) = ([-90.0; 4], [0, 1, 2, 3]);
        let plan = FiringSpec::order([0, 2, 3, 1], Basis::Reference)
            .plan(&geometry(&axes, &pins))
            .unwrap();
        assert!(plan.even);
        assert_eq!(plan.order_text(), "1-3-4-2");
        // cilindros 1 e 4 na mesma posição de manivela, e 2 e 3 na oposta
        let ph = &plan.cylinder_phases_deg;
        assert!((ph[0] - ph[3]).abs() < 1e-9 && (ph[1] - ph[2]).abs() < 1e-9);
        assert!(((ph[0] - ph[1]).rem_euclid(360.0) - 180.0).abs() < 1e-9);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn invalid_order_is_rejected() {
        let (axes, pins) = ([-90.0; 3], [0, 1, 2]);
        assert!(
            FiringSpec::order([0, 1, 1], Basis::Model)
                .plan(&geometry(&axes, &pins))
                .is_err()
        );
        assert!(
            FiringSpec::order([0, 1], Basis::Model)
                .plan(&geometry(&axes, &pins))
                .is_err()
        );
        assert!(
            FiringSpec::order([0, 1, 3], Basis::Model)
                .plan(&geometry(&axes, &pins))
                .is_err()
        );
    }

    #[test]
    fn single_cylinder_fires_once_per_cycle() {
        let plan = FiringSpec::order([0], Basis::Reference)
            .plan(&geometry(&[-90.0], &[0]))
            .unwrap();
        assert_eq!(plan.intervals_deg, vec![720.0]);
        assert!(plan.even);
    }
}

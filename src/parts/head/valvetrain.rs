use crate::ecs::*;
use hecs::{Entity, World};

/// Quando cada válvula está no ponto mais aberto, em graus de virabrequim depois do PMS
/// de início da admissão.
#[derive(Clone, Copy, Debug)]
pub struct ValveTiming {
    pub intake_center_deg: f64,
    pub exhaust_center_deg: f64,
}

/// Onde a vela fica em relação ao cilindro: ao lado das cames (que ocupam o centro, e giram até x = ±7), do lado de
/// quem olha, e com o eletrodo de massa 12 abaixo do plano do cabeçote.
const SPARK_PLUG_Z: f32 = 20.0;
const SPARK_PLUG_TIP: f32 = 12.0;

/// Mecanismo de válvulas de uma admissão e um escape por cilindro.
#[derive(Clone, Copy, Debug)]
pub struct Valvetrain {
    pub timing: ValveTiming,
    pub valve_x: f32,
    pub stem_len: f32,
    pub cam_base: f32,
    pub cam_lift: f32,
    /// Meia-largura do lóbulo em rad do comando (1.05 ≈ 120° de virabrequim num 4 tempos).
    pub cam_half_width: f32,
}

impl Valvetrain {
    pub fn standard() -> Self {
        Self {
            timing: ValveTiming {
                intake_center_deg: 90.0,
                exhaust_center_deg: 630.0,
            },
            valve_x: 19.0,
            stem_len: 44.0,
            cam_base: 14.0,
            cam_lift: 12.0,
            cam_half_width: 1.05,
        }
    }

    /// Meia-largura do cabeçote de um cilindro: o furo mais uma folga de parede.
    pub fn cover_half_width(world: &World, cylinder: Entity) -> f32 {
        world
            .get::<&Cylinder>(cylinder)
            .map(|c| c.bore / 2.0 + 12.0)
            .unwrap_or(51.0)
    }

    /// Cria o cabeçote (`Head`), a vela, as duas válvulas e os dois lóbulos.
    ///
    /// * `frame`: referencial em que as cames ficam montadas (o do cilindro, ou o do bloco).
    /// * `linked`: as cames não ficam sobre a haste, um balancim liga as duas.
    /// * `cover_half_w`: meia-largura do cabeçote que cobre as cames.
    pub fn spawn(
        &self,
        world: &mut World,
        cylinder: Entity,
        camshaft: Entity,
        frame: Frame,
        linked: bool,
        cover_half_w: f32,
    ) -> Entity {
        let (pin, deck_h, cycle_offset, z) = {
            let c = world
                .get::<&Cylinder>(cylinder)
                .expect("cilindro inexistente");
            (c.pin, c.deck_h, c.cycle_offset as f64, c.z)
        };
        let axis = world
            .get::<&Frame>(cylinder)
            .expect("cilindro sem Frame")
            .axis_angle();
        let pin_phase = world
            .get::<&CrankPin>(pin)
            .expect("moente inexistente")
            .phase;
        let ratio = world
            .get::<&Geared>(camshaft)
            .expect("comando sem Geared")
            .ratio;

        let head = world.spawn((Head { cylinder },));
        world.spawn((SparkPlug {
            cylinder,
            x: 0.0,
            z_offset: SPARK_PLUG_Z,
            tip_depth: SPARK_PLUG_TIP,
            glow: 0.0,
            last_phase: None,
        },));
        // O seguidor encosta no fundo da came quando a válvula está fechada.
        let center_h = deck_h + 6.0 + self.stem_len + self.cam_base;

        for (kind, x, center_deg) in [
            (
                ValveKind::Intake,
                -self.valve_x,
                self.timing.intake_center_deg,
            ),
            (
                ValveKind::Exhaust,
                self.valve_x,
                self.timing.exhaust_center_deg,
            ),
        ] {
            // ângulo do virabrequim em que o lóbulo está no pico, convertido para ângulo do comando
            let crank_at_peak = axis + center_deg.to_radians() - pin_phase - cycle_offset;
            let lobe = world.spawn((CamLobe {
                camshaft,
                cylinder,
                frame,
                z,
                cover_half_w,
                linked,
                x,
                center_h,
                base: self.cam_base,
                lift_max: self.cam_lift,
                half_width: self.cam_half_width,
                tip_at: crank_at_peak * ratio,
                delta: 0.0,
                lift: 0.0,
            },));
            world.spawn((Valve {
                lobe,
                cylinder,
                kind,
                x,
                stem_len: self.stem_len,
                lift: 0.0,
            },));
        }
        head
    }
}

/// Comando de válvulas (um `Rotor` com as cames como lóbulos) girando a `ratio` da rotação de `source`.
pub fn spawn_camshaft(world: &mut World, source: Entity, ratio: f64) -> Entity {
    world.spawn((
        Rotor { angle: 0.0 },
        Geared {
            source,
            ratio,
            offset: 0.0,
        },
    ))
}

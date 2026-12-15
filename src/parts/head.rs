use crate::ecs::components::*;
use hecs::{Entity, World};

/// Tipos de cabeçote. Para um novo tipo (OHV, 4 válvulas...), adicione uma variante e um `spawn_*`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HeadKind {
    /// Uma válvula de admissão e uma de escape, cada uma acionada direto por sua própria came.
    Direct2Valve,
    /// Cabeçote único para duas colunas de cilindros de um bloco VR/W. Um comando aciona as
    /// válvulas de admissão das duas colunas e outro as de escape, por balancins (como descrito
    /// nas fontes para o VR6). `bank_angle_deg` é a inclinação do centro do bloco.
    SharedVr { bank_angle_deg: f32 },
}

/// Quando cada válvula está no ponto mais aberto, em graus de virabrequim depois do PMS
/// de início da admissão.
pub struct ValveTiming {
    pub intake_center_deg: f64,
    pub exhaust_center_deg: f64,
}

pub struct HeadSpec {
    pub kind: HeadKind,
    pub timing: ValveTiming,
    pub valve_x: f32,
    pub stem_len: f32,
    pub cam_base: f32,
    pub cam_lift: f32,
    /// Meia-largura do lóbulo em rad do comando (1.05 ≈ 120° de virabrequim num 4 tempos).
    pub cam_half_width: f32,
}

impl HeadSpec {
    pub fn direct_2v() -> Self {
        Self {
            kind: HeadKind::Direct2Valve,
            timing: ValveTiming { intake_center_deg: 90.0, exhaust_center_deg: 630.0 },
            valve_x: 19.0,
            stem_len: 44.0,
            cam_base: 14.0,
            cam_lift: 12.0,
            cam_half_width: 1.05,
        }
    }

    /// Cabeçote compartilhado pelas duas colunas de um bloco VR (usado nos W).
    pub fn shared_vr(bank_angle_deg: f32) -> Self {
        Self { kind: HeadKind::SharedVr { bank_angle_deg }, ..Self::direct_2v() }
    }

    pub fn spawn(&self, world: &mut World, cylinder: Entity, camshaft: Entity) -> Entity {
        match self.kind {
            HeadKind::Direct2Valve => self.spawn_head(world, cylinder, camshaft, None),
            HeadKind::SharedVr { bank_angle_deg } => self.spawn_head(world, cylinder, camshaft, Some(bank_angle_deg)),
        }
    }

    /// `bank_angle_deg`: com `Some`, as cames ficam no referencial da bancada e ligadas às válvulas
    /// por balancins; com `None`, ficam sobre a válvula, no referencial do cilindro.
    fn spawn_head(&self, world: &mut World, cylinder: Entity, camshaft: Entity, bank_angle_deg: Option<f32>) -> Entity {
        let (pin, deck_h, cycle_offset) = {
            let c = world.get::<&Cylinder>(cylinder).expect("cilindro inexistente");
            (c.pin, c.deck_h, c.cycle_offset as f64)
        };
        let cyl_frame = *world.get::<&Frame>(cylinder).expect("cilindro sem Frame");
        let axis = cyl_frame.axis_angle();
        let (lobe_frame, linked, cover_half_w) = match bank_angle_deg {
            None => (cyl_frame, false, self.bore_half_cover(world, cylinder)),
            Some(angle) => {
                let frame = Frame::new(cyl_frame.origin, angle);
                // quanto a coluna se afasta do centro do bloco na altura do cabeçote
                let tilt = (axis - frame.axis_angle()).sin() as f32;
                (frame, true, self.bore_half_cover(world, cylinder) + deck_h * tilt.abs())
            }
        };
        let z = world.get::<&Cylinder>(cylinder).expect("cilindro inexistente").z;
        let pin_phase = world.get::<&CrankPin>(pin).expect("moente inexistente").phase;
        let ratio = world.get::<&Geared>(camshaft).expect("comando sem Geared").ratio;

        let head = world.spawn((Head { cylinder },));
        // O seguidor encosta no fundo da came quando a válvula está fechada.
        let center_h = deck_h + 6.0 + self.stem_len + self.cam_base;

        for (kind, x, center_deg) in [
            (ValveKind::Intake, -self.valve_x, self.timing.intake_center_deg),
            (ValveKind::Exhaust, self.valve_x, self.timing.exhaust_center_deg),
        ] {
            // ângulo do virabrequim em que o lóbulo está no pico, convertido para ângulo do comando
            let crank_at_peak = axis + center_deg.to_radians() - pin_phase - cycle_offset;
            let lobe = world.spawn((CamLobe {
                camshaft,
                cylinder,
                frame: lobe_frame,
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
            world.spawn((Valve { lobe, cylinder, kind, x, stem_len: self.stem_len, lift: 0.0 },));
        }
        head
    }
}

impl HeadSpec {
    /// Meia-largura do cabeçote de um cilindro: o furo mais uma folga de parede.
    fn bore_half_cover(&self, world: &World, cylinder: Entity) -> f32 {
        world.get::<&Cylinder>(cylinder).map(|c| c.bore / 2.0 + 12.0).unwrap_or(51.0)
    }
}

/// Comando de válvulas (um `Rotor` com as cames como lóbulos) girando a `ratio` da rotação de `source`.
pub fn spawn_camshaft(world: &mut World, source: Entity, ratio: f64) -> Entity {
    world.spawn((Rotor { angle: 0.0 }, Geared { source, ratio, offset: 0.0 }))
}

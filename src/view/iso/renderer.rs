use super::{assets::Assets, camera::OrbitCamera, painter::Painter, scene};
use crate::view::palette::BG;
use raylib::prelude::*;

/// A vista isométrica: peças de voxel desenhadas pela câmera 3D do raylib, com a câmera orbital.
pub struct Iso {
    assets: Assets,
    camera: OrbitCamera,
}

impl Iso {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<Self, String> {
        Ok(Self {
            assets: Assets::load(rl, thread)?,
            camera: OrbitCamera::new(),
        })
    }

    /// Recalcula o enquadramento (chame ao trocar de motor). Mantém o ângulo da câmera.
    pub fn reset(&mut self) {
        self.camera.refit();
    }

    /// Volta a câmera ao ângulo e zoom iniciais.
    pub fn reset_camera(&mut self) {
        self.camera.reset();
    }

    /// Gira a câmera a partir do movimento do mouse (em pixels).
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.camera.orbit(dx, dy);
    }

    pub fn zoom_by(&mut self, wheel: f32) {
        self.camera.zoom_by(wheel);
    }

    /// Desenha o motor. `origin` é o ponto da janela onde fica o centro do motor (a interface
    /// ocupa as bordas) e `fit_px` o menor lado da área livre, para o motor caber nela.
    pub fn render(
        &mut self,
        d: &mut impl RaylibDraw,
        world: &hecs::World,
        win_w: f32,
        win_h: f32,
        origin: Vector2,
        fit_px: f32,
    ) {
        self.camera.fit_once(scene::bounds(world));
        let camera = self.camera.camera(win_w, win_h, origin, fit_px);
        self.assets.set_screen(win_w, win_h);
        d.clear_background(BG);
        let mut d3 = d.begin_mode3D(camera);
        let view = camera.position - camera.target;
        scene::draw(
            world,
            &mut Painter {
                assets: &mut self.assets,
                d: &mut d3,
                view,
            },
        );
        self.assets.flush(&mut d3);
        super::spark_plug::draw_sparks(world, &mut d3);
    }
}

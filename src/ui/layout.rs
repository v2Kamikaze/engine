//! Posição de cada painel da interface, calculada a partir do tamanho da janela. Tudo é recalculado
//! a cada quadro, então a interface acompanha o redimensionamento.
//!
//! Disposição: configurador na coluna da esquerda (altura toda); controles no canto de cima à
//! direita; título no meio, em cima; RPM e medidor no canto de baixo à direita; linha do tempo
//! embaixo, no meio, com o painel de desempenho (torque e potência) logo acima. O motor fica centrado no que sobra.

use raylib::prelude::*;

/// Tamanho mínimo da janela: abaixo disso os painéis não cabem.
pub const MIN_WINDOW: (i32, i32) = (900, 700);

const MARGIN: f32 = 16.0;
const CONFIGURATOR_W: f32 = 264.0;
const CONTROLS: (f32, f32) = (204.0, 224.0);
const RPM_BOX: (f32, f32) = (148.0, 50.0);
const GAUGE_RADIUS: f32 = 52.0;
const TITLE_MAX_W: f32 = 440.0;
const TITLE_H: f32 = 84.0;
const TIMELINE_MAX_W: f32 = 510.0;
const TIMELINE_H: f32 = 70.0;
const PERF_MAX_W: f32 = 560.0;
const PERF_H: f32 = 184.0;

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub window: Vector2,
    pub configurator: Rectangle,
    pub title: Rectangle,
    pub controls: Rectangle,
    pub specs: Rectangle,
    pub timeline: Rectangle,
    /// Torque, potência e o resto do desempenho, acima da linha do tempo.
    pub perf: Rectangle,
    pub rpm_box: Rectangle,
    pub gauge_center: Vector2,
    pub gauge_radius: f32,
    /// Ponto da janela onde fica o centro do motor.
    pub engine_origin: Vector2,
    /// O menor lado da área livre para o motor, em pixels: o motor é enquadrado para caber nela.
    pub engine_fit: f32,
}

impl Layout {
    pub fn new(width: f32, height: f32) -> Self {
        let (width, height) = (
            width.max(MIN_WINDOW.0 as f32),
            height.max(MIN_WINDOW.1 as f32),
        );
        let configurator = Rectangle::new(MARGIN, MARGIN, CONFIGURATOR_W, height - 2.0 * MARGIN);
        let controls = Rectangle::new(width - MARGIN - CONTROLS.0, MARGIN, CONTROLS.0, CONTROLS.1);
        let rpm_box = Rectangle::new(
            width - MARGIN - RPM_BOX.0,
            height - MARGIN - RPM_BOX.1,
            RPM_BOX.0,
            RPM_BOX.1,
        );
        let gauge_center = Vector2::new(
            rpm_box.x + rpm_box.width / 2.0,
            rpm_box.y - MARGIN - GAUGE_RADIUS,
        );

        // as medidas do motor ocupam o que sobra da coluna da direita, entre os controles e o medidor
        let specs_top = controls.y + controls.height + MARGIN;
        let specs = Rectangle::new(
            controls.x,
            specs_top,
            controls.width,
            gauge_center.y - GAUGE_RADIUS - MARGIN - specs_top,
        );

        // o miolo: entre o configurador e a coluna da direita
        let (left, right) = (
            configurator.x + configurator.width + MARGIN,
            controls.x - MARGIN,
        );
        let title_w = TITLE_MAX_W.min(right - left);
        let title = Rectangle::new(
            left + (right - left - title_w) / 2.0,
            MARGIN,
            title_w,
            TITLE_H,
        );
        let timeline_w = TIMELINE_MAX_W.min(rpm_box.x - MARGIN - left);
        let timeline = Rectangle::new(left, height - MARGIN - TIMELINE_H, timeline_w, TIMELINE_H);

        let perf_w = PERF_MAX_W.min(right - left);
        let perf = Rectangle::new(left, timeline.y - 10.0 - PERF_H, perf_w, PERF_H);

        let (top, bottom) = (title.y + title.height + 20.0, perf.y);
        // o motor cabe entre o configurador e a coluna da direita, acima do desempenho
        let engine_origin = Vector2::new((left + right) / 2.0, (top + bottom) / 2.0);
        let engine_fit = (right - left).min(bottom - top);
        Self {
            window: Vector2::new(width, height),
            configurator,
            title,
            controls,
            specs,
            timeline,
            perf,
            rpm_box,
            gauge_center,
            gauge_radius: GAUGE_RADIUS,
            engine_origin,
            engine_fit,
        }
    }

    /// Áreas ocupadas por painéis (o mouse sobre elas não gira a câmera).
    pub fn panels(&self) -> [Rectangle; 7] {
        [
            self.configurator,
            self.title,
            self.controls,
            self.specs,
            self.timeline,
            self.perf,
            self.rpm_box,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlap(a: Rectangle, b: Rectangle) -> bool {
        a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
    }

    #[test]
    fn panels_never_overlap_nor_leave_the_window() {
        for (w, h) in [
            (900.0, 700.0),
            (1000.0, 760.0),
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (2560.0, 1440.0),
            (900.0, 1600.0),
            (100.0, 100.0),
        ] {
            let l = Layout::new(w, h);
            let panels = l.panels();
            for (i, a) in panels.iter().enumerate() {
                assert!(
                    a.x >= 0.0
                        && a.y >= 0.0
                        && a.x + a.width <= l.window.x
                        && a.y + a.height <= l.window.y,
                    "{w}x{h}: panel {i} leaves the window"
                );
                for (j, b) in panels.iter().enumerate().skip(i + 1) {
                    assert!(!overlap(*a, *b), "{w}x{h}: panels {i} and {j} overlap");
                }
            }
            // o medidor também cabe, sem cobrir as medidas
            assert!(
                l.specs.height >= 240.0,
                "{w}x{h}: the specs panel is too short"
            );
            assert!(
                l.gauge_center.y - l.gauge_radius > l.specs.y + l.specs.height,
                "{w}x{h}: gauge over the controls"
            );
        }
    }

    #[test]
    fn the_engine_is_centered_in_the_free_area() {
        for (w, h) in [(900.0, 700.0), (1000.0, 760.0), (1920.0, 1080.0)] {
            let l = Layout::new(w, h);
            let free_left = l.configurator.x + l.configurator.width;
            assert!(
                l.engine_origin.x > free_left && l.engine_origin.x < l.window.x,
                "{w}x{h}"
            );
            assert!(
                l.engine_origin.y > l.title.y + l.title.height && l.engine_origin.y < l.perf.y,
                "{w}x{h}"
            );
        }
    }
}

//! Configurador de motores: painel da HUD para escolher o tipo de motor e os parâmetros dele. O
//! motor na tela muda na hora e o painel mostra a ignição resultante, com a linha do tempo dos
//! disparos.
//!
//! O painel não conhece nenhum motor: lista os `EngineDesign` do `Registry` e desenha um controle
//! para cada `ParamSpec` que o motor declara. Motor novo no registro = botão e controles novos, sem
//! código aqui.
//!
//! Teclado: `T` troca o tipo, `P` escolhe o parâmetro, esquerda/direita mudam o valor dele.
//! Mouse: clicar nos botões.

use super::Layout;
use super::widgets::{GOLD, RED, TEAL, button, contains, panel, rect, wrapped};
use crate::assembly::{AssemblyLine, EngineConfig, ParamSpec, Registry};
use raylib::prelude::*;

const PARAM_ROW: i32 = 44;
/// Distância entre os botões de tipo de motor.
const DESIGN_ROW: i32 = 32;

/// Estado da interface do configurador (o motor escolhido fica com quem o usa).
#[derive(Default)]
pub struct Configurator {
    /// Parâmetro selecionado pelo teclado.
    focus: usize,
}

fn design_button(p: Rectangle, i: usize) -> Rectangle {
    rect(
        p.x as i32 + 14,
        p.y as i32 + 40 + DESIGN_ROW * i as i32,
        p.width as i32 - 28,
        28,
    )
}

/// `y` do primeiro parâmetro: abaixo dos botões de tipo e da descrição (reservada).
fn params_top(p: Rectangle, design_count: usize) -> i32 {
    p.y as i32 + 40 + DESIGN_ROW * design_count as i32 + 56
}

fn param_y(p: Rectangle, design_count: usize, i: usize) -> i32 {
    params_top(p, design_count) + PARAM_ROW * i as i32
}

fn minus(p: Rectangle, design_count: usize, i: usize) -> Rectangle {
    rect(p.x as i32 + 14, param_y(p, design_count, i) + 14, 44, 28)
}

fn plus(p: Rectangle, design_count: usize, i: usize) -> Rectangle {
    rect(
        p.x as i32 + p.width as i32 - 14 - 44,
        param_y(p, design_count, i) + 14,
        44,
        28,
    )
}

impl Configurator {
    fn select_design(&mut self, registry: &Registry, config: &mut EngineConfig, i: usize) {
        let id = registry.designs()[i].id();
        if id != config.design {
            *config = registry.default_config(id).expect("design do registro");
            self.focus = 0;
        }
    }

    fn step_param(&self, registry: &Registry, config: &mut EngineConfig, i: usize, up: bool) {
        let specs = registry
            .get(config.design)
            .expect("design do registro")
            .params();
        let Some(spec) = specs.get(i) else { return };
        if let Some(next) = spec.next(config.params.get(spec.key), up) {
            config.params.set(spec.key, next);
        }
    }

    /// Lê teclado e mouse e altera `config`. Devolve `true` se o motor mudou.
    pub fn update(
        &mut self,
        rl: &RaylibHandle,
        layout: &Layout,
        registry: &Registry,
        config: &mut EngineConfig,
    ) -> bool {
        let before = config.clone();
        let p = layout.configurator;
        let designs = registry.designs();
        let n = designs.len();
        let current = designs
            .iter()
            .position(|d| d.id() == config.design)
            .unwrap_or(0);
        let param_count = designs[current].params().len().max(1);

        if rl.is_key_pressed(KeyboardKey::KEY_T) {
            self.select_design(registry, config, (current + 1) % n);
        }
        if rl.is_key_pressed(KeyboardKey::KEY_P) {
            self.focus = (self.focus + 1) % param_count;
        }
        for (key, up) in [
            (KeyboardKey::KEY_RIGHT, true),
            (KeyboardKey::KEY_LEFT, false),
        ] {
            if rl.is_key_pressed(key) {
                self.step_param(registry, config, self.focus, up);
            }
        }
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            let m = rl.get_mouse_position();
            if let Some(i) = (0..n).find(|&i| contains(design_button(p, i), m)) {
                self.select_design(registry, config, i);
            } else {
                for i in 0..param_count {
                    if contains(minus(p, n, i), m) {
                        self.focus = i;
                        self.step_param(registry, config, i, false);
                    } else if contains(plus(p, n, i), m) {
                        self.focus = i;
                        self.step_param(registry, config, i, true);
                    }
                }
            }
        }
        *config != before
    }

    /// Desenha o painel e a linha do tempo. `line` é a linha de montagem de `config`.
    pub fn draw(
        &self,
        d: &mut RaylibDrawHandle,
        layout: &Layout,
        registry: &Registry,
        config: &EngineConfig,
        line: &AssemblyLine,
    ) {
        let p = layout.configurator;
        let (x, inner) = (p.x as i32, p.width as i32 - 28);
        panel(d, p, Some("CONFIGURATOR"));

        let designs = registry.designs();
        let n = designs.len();
        for (i, design) in designs.iter().enumerate() {
            button(
                d,
                design_button(p, i),
                design.label(),
                design.id() == config.design,
                true,
            );
        }
        let design = registry.get(config.design).expect("design do registro");
        wrapped(
            d,
            design.describe(),
            x + 14,
            p.y as i32 + 40 + DESIGN_ROW * n as i32 + 4,
            inner,
            13,
            Color::GRAY,
        );

        for (i, spec) in design.params().iter().enumerate() {
            self.param_row(d, p, n, i, spec, config.params.get(spec.key));
        }

        // ignição
        let plan = line.firing_plan();
        let mut iy = param_y(p, n, design.params().len()) + 8;
        d.draw_text("FIRING", x + 14, iy, 14, GOLD);
        iy += 20;
        iy += wrapped(
            d,
            &format!("order {}", plan.order_text().replace('-', ", ")),
            x + 14,
            iy,
            inner,
            14,
            Color::WHITE,
        );
        let rhythm = if plan.even { TEAL } else { RED };
        iy += wrapped(d, &plan.rhythm_text(), x + 14, iy, inner, 14, rhythm);
        if let Some(split) = plan.split_text() {
            iy += wrapped(d, &split, x + 14, iy, inner, 13, Color::LIGHTGRAY);
        }
        wrapped(d, plan.basis_text(), x + 14, iy, inner, 12, Color::GRAY);

        timeline(d, layout.timeline, line);
    }

    fn param_row(
        &self,
        d: &mut RaylibDrawHandle,
        p: Rectangle,
        designs: usize,
        i: usize,
        spec: &ParamSpec,
        value: i32,
    ) {
        let (x, w) = (p.x as i32, p.width as i32);
        let y = param_y(p, designs, i);
        let label = if spec.unit.is_empty() {
            spec.label.to_uppercase()
        } else {
            format!("{} ({})", spec.label.to_uppercase(), spec.unit)
        };
        d.draw_text(
            &label,
            x + 14,
            y,
            14,
            if i == self.focus {
                GOLD
            } else {
                Color::LIGHTGRAY
            },
        );
        let rule = spec.rule();
        let rw = d.measure_text(&rule, 11);
        d.draw_text(&rule, x + w - 14 - rw, y + 2, 11, Color::GRAY);
        button(
            d,
            minus(p, designs, i),
            "-",
            false,
            spec.next(value, false).is_some(),
        );
        button(
            d,
            plus(p, designs, i),
            "+",
            false,
            spec.next(value, true).is_some(),
        );
        let text = spec.text(value);
        let tw = d.measure_text(&text, 24);
        d.draw_text(&text, x + w / 2 - tw / 2, y + 16, 24, Color::WHITE);
    }
}

/// Linha do tempo do ciclo de 720 graus com o instante de ignição de cada cilindro.
fn timeline(d: &mut RaylibDrawHandle, area: Rectangle, line: &AssemblyLine) {
    let (px, py, pw, ph) = (
        area.x as i32,
        area.y as i32,
        area.width as i32,
        area.height as i32,
    );
    panel(d, area, None);
    let period = line.firing_plan().period_deg as f32;
    d.draw_text(
        &format!("FIRINGS OVER {period:.0} DEG"),
        px + 10,
        py + 5,
        11,
        Color::GRAY,
    );
    let (x, w, y) = (px + 24, pw - 48, py + ph - 18);
    d.draw_line(x, y, x + w, y, Color::GRAY);
    for quarter in 0..=4 {
        let deg = (period / 4.0 * quarter as f32).round() as i32;
        let tx = x + (w as f32 * deg as f32 / period) as i32;
        d.draw_line(tx, y - 3, tx, y + 3, Color::GRAY);
        let label = deg.to_string();
        let lw = d.measure_text(&label, 10);
        d.draw_text(&label, tx - lw / 2, y + 5, 10, Color::GRAY);
    }
    for (i, &fire) in line.firing_plan().fire_deg.iter().enumerate() {
        let mx = x + (w as f32 * (fire as f32 / period)) as i32;
        // os números alternam de altura para não se sobrepor quando os disparos são próximos
        let up = 8 + 10 * (i as i32 % 2);
        d.draw_line(mx, y, mx, y - up, GOLD);
        d.draw_circle(mx, y, 3.0, GOLD);
        let label = (i + 1).to_string();
        let lw = d.measure_text(&label, 11);
        d.draw_text(&label, mx - lw / 2, y - up - 12, 11, Color::WHITE);
    }
}

//! O que o motor rotativo (Wankel) precisa: a forma do rotor e da carcaça, e os componentes.
//!
//! Geometria (a que o próprio motor impõe): o eixo excêntrico gira `θ`; o centro do rotor anda
//! num círculo de raio `e` em volta do eixo, e o rotor gira `θ/3` (a engrenagem fixa dá 1/3 de
//! volta por volta do eixo). Cada vértice (apex) do rotor está a `R` do centro do rotor, e
//! o lugar que ele percorre é a carcaça, uma epitrocoide de duas lobos:
//! `R·e^{iu} + e·e^{3iu}`. O apex `j` está na carcaça no parâmetro `u = α + 120°·j`, com `α`
//! o ângulo do rotor. Cada face do rotor é um arco que sai do plano entre dois apexes.
//!
//! De onde vem cada medida (fonte, escolha do modelo ou memória) está em `data/rotors/`, ao lado do
//! número. A engrenagem 3:1 e um disparo por volta do eixo por rotor são da Wikipedia, "Wankel
//! engine" e "Mazda Wankel engine".

use crate::{ecs::GasKind, ecu::Cycle};
use hecs::Entity;
use raylib::prelude::Vector2;
use serde::Deserialize;
use std::f32::consts::TAU;

/// Soma ao ângulo do eixo para o ciclo de cada câmara (ver `Chamber`) coincidir com a geometria:
/// com isto, a face dispara (`phase = 540°`) quando o meio dela passa pelo estreitamento da
/// carcaça em que está a vela. Conferido em `chamber_fires_at_the_waist`.
pub const GEOMETRY_OFFSET_DEG: f64 = 270.0;

/// Quanto da carcaça uma câmara cobre (entre dois apexes), em graus do parâmetro `u`.
pub const CHAMBER_SPAN_DEG: f32 = 120.0;

/// Onde ficam as portas e as velas na carcaça, como o ângulo do ponto da carcaça (o `u` da
/// epitrocoide, em graus). O estreitamento de onde a admissão recomeça está em -90° e a vela
/// principal (onde a câmara dispara) em +90°.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Ports {
    pub intake_deg: f32,
    pub exhaust_deg: f32,
    pub plug_degs: [f32; 2],
}

/// Engrenagens que fazem o rotor girar 1/3 do eixo: a interna do rotor engrena na fixa da carcaça;
/// a diferença dos raios primitivos é a excentricidade.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Gears {
    pub rotor_r: f32,
    pub fixed_r: f32,
    pub rotor_teeth: usize,
    pub fixed_teeth: usize,
}

/// Forma de um rotor e da sua carcaça, com as portas, as velas e as engrenagens. Os números vêm de
/// `data/rotors/` (ver `data::RotorData`).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct RotorShape {
    /// Raio gerador: do centro do rotor a cada apex.
    pub r: f32,
    /// Excentricidade.
    pub e: f32,
    /// Quanto o meio de cada face avança além da corda entre os apexes.
    pub sagitta: f32,
    /// Largura do rotor (ao longo do eixo).
    pub width: f32,
    pub ports: Ports,
    pub gears: Gears,
}

impl RotorShape {
    /// A mesma forma com outro raio gerador, excentricidade e largura. A flecha das faces cresce com
    /// o raio e as engrenagens seguem a excentricidade (raios primitivos `3e` e `2e`, que dão a
    /// relação 3:1 e diferença `e`); os dentes e as posições das portas e das velas ficam.
    pub fn with_dimensions(mut self, r: f32, e: f32, width: f32) -> Self {
        self.sagitta *= r / self.r;
        self.gears.rotor_r = 3.0 * e;
        self.gears.fixed_r = 2.0 * e;
        (self.r, self.e, self.width) = (r, e, width);
        self
    }

    /// Ponto da carcaça, relativo ao eixo, no parâmetro `u`.
    pub fn housing_point(&self, u: f32) -> Vector2 {
        Vector2::new(
            self.r * u.cos() + self.e * (3.0 * u).cos(),
            self.r * u.sin() + self.e * (3.0 * u).sin(),
        )
    }

    /// A carcaça inteira, `n` pontos.
    pub fn housing_outline(&self, n: usize) -> Vec<Vector2> {
        (0..n)
            .map(|i| self.housing_point(TAU * i as f32 / n as f32))
            .collect()
    }

    /// Apex `j` de um rotor com centro `center` (relativo ao eixo) girado `alpha`.
    pub fn apex(&self, center: Vector2, alpha: f32, j: usize) -> Vector2 {
        let a = alpha + TAU / 3.0 * j as f32;
        center + Vector2::new(a.cos(), a.sin()) * self.r
    }

    /// Ponto da face `k` (entre os apexes `k` e `k + 1`): `s` = 0 no apex `k`, 1 no `k + 1`.
    pub fn flank_point(&self, center: Vector2, alpha: f32, k: usize, s: f32) -> Vector2 {
        let (a, b) = (self.apex(center, alpha, k), self.apex(center, alpha, k + 1));
        let mid = (a + b) * 0.5;
        let out = {
            let m = alpha + TAU / 3.0 * (k as f32 + 0.5);
            Vector2::new(m.cos(), m.sin())
        };
        let chord = (b - a).length();
        let radius = (chord * chord / 4.0 + self.sagitta * self.sagitta) / (2.0 * self.sagitta);
        let arc_center = mid + out * (self.sagitta - radius);
        let (g0, g1) = (
            (a.y - arc_center.y).atan2(a.x - arc_center.x),
            (b.y - arc_center.y).atan2(b.x - arc_center.x),
        );
        let sweep = (g1 - g0 + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        let g = g0 + sweep * s;
        arc_center + Vector2::new(g.cos(), g.sin()) * radius
    }

    /// A face `k`, de um apex ao outro, com `n + 1` pontos.
    pub fn flank(&self, center: Vector2, alpha: f32, k: usize, n: usize) -> Vec<Vector2> {
        (0..=n)
            .map(|i| self.flank_point(center, alpha, k, i as f32 / n as f32))
            .collect()
    }

    /// O contorno do rotor: as três faces em sequência (sem repetir os apexes).
    pub fn rotor_outline(&self, center: Vector2, alpha: f32, n: usize) -> Vec<Vector2> {
        (0..3)
            .flat_map(|k| self.flank(center, alpha, k, n).into_iter().take(n))
            .collect()
    }

    /// A câmara da face `k`: de um lado o arco da carcaça entre os apexes, do outro a face do
    /// rotor. Devolve os dois lados com o mesmo número de pontos (`n + 1`), de um apex ao outro.
    pub fn chamber_sides(
        &self,
        origin: Vector2,
        center: Vector2,
        alpha: f32,
        k: usize,
        n: usize,
    ) -> (Vec<Vector2>, Vec<Vector2>) {
        let u0 = alpha + TAU / 3.0 * k as f32;
        let housing = (0..=n)
            .map(|i| origin + self.housing_point(u0 + TAU / 3.0 * i as f32 / n as f32))
            .collect();
        let flank = self
            .flank(center, alpha, k, n)
            .into_iter()
            .map(|p| origin + p)
            .collect();
        (housing, flank)
    }

    /// Ponto dentro da câmara da face `k`: `s` vai de um apex ao outro e `t` da carcaça (0) à face do rotor (1).
    pub fn chamber_point(
        &self,
        origin: Vector2,
        center: Vector2,
        alpha: f32,
        k: usize,
        s: f32,
        t: f32,
    ) -> Vector2 {
        let housing = origin + self.housing_point(alpha + TAU / 3.0 * (k as f32 + s));
        let flank = origin + self.flank_point(center, alpha, k, s);
        housing + (flank - housing) * t
    }

    /// Caixa do rotor com o apex 0 para cima (+y): `(centro da caixa relativo ao centro do rotor,
    /// tamanho)`. É o que alinha um modelo desenhado com o centro do rotor na origem.
    pub fn local_bounds(&self) -> (Vector2, Vector2) {
        let pts = self.rotor_outline(Vector2::zero(), std::f32::consts::FRAC_PI_2, 32);
        let (mut lo, mut hi) = (
            Vector2::new(f32::MAX, f32::MAX),
            Vector2::new(f32::MIN, f32::MIN),
        );
        for p in pts {
            lo = Vector2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = Vector2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        ((lo + hi) * 0.5, hi - lo)
    }
}

/// Um rotor: gira no eixo excêntrico. `center` e `angle` são calculados pela cinemática.
pub struct WankelRotor {
    pub shaft: Entity,
    pub shape: RotorShape,
    /// Posição ao longo do eixo (vista isométrica).
    pub z: f32,
    /// Fase da excêntrica deste rotor no eixo, em rad.
    pub phase: f64,
    /// Centro do rotor (calculado), na mesma unidade da posição do eixo.
    pub center: Vector2,
    /// Giro do rotor (calculado), em rad.
    pub angle: f64,
}

/// Vela do rotativo, na carcaça a `deg` graus (ver `Ports::plug_degs`), no meio da largura do rotor. Faísca quando alguma câmara do rotor chega à fase da ignição (a câmara dispara no ponto das velas).
pub struct RotorPlug {
    pub rotor: Entity,
    pub deg: f32,
    /// Brilho da faísca: 1 na ignição, decai a 0 (calculado).
    pub glow: f32,
    /// Fase de cada face no quadro anterior, para achar o disparo entre dois quadros (calculado).
    pub last_phases: [Option<f32>; 3],
}

/// Uma câmara: o espaço entre uma face do rotor e a carcaça. Faz o ciclo inteiro (admissão,
/// compressão, expansão, escape) a cada volta do rotor, ou seja, a cada 3 do eixo.
pub struct Chamber {
    pub rotor: Entity,
    /// Face do rotor (0..3).
    pub face: usize,
    pub cycle: Cycle,
    /// Volta do ciclo em que a câmara está em relação à geometria (0, 1 ou 2 voltas do eixo, em rad).
    pub cycle_offset: f32,
    /// Fase do ciclo em rad: 0..`cycle.period()` (calculada).
    pub phase: f32,
}

impl Chamber {
    /// Ângulo (`u`, graus) do meio da câmara na carcaça. A fase 0 é o estreitamento de baixo (-90°)
    /// e a câmara anda 1° na carcaça a cada 3° de eixo.
    pub fn mid_deg(&self) -> f32 {
        self.phase.to_degrees() / 3.0 - 90.0
    }

    /// Onde, de um apex (0) ao outro (1), está o ponto da carcaça de ângulo `deg`; `None` se a
    /// câmara não o cobre agora (as vedações dos apexes fecham 4° antes das pontas).
    pub fn port_position(&self, deg: f32) -> Option<f32> {
        let d = (deg - self.mid_deg() + 180.0).rem_euclid(360.0) - 180.0;
        (d.abs() < CHAMBER_SPAN_DEG / 2.0 - 4.0).then(|| 0.5 + d / CHAMBER_SPAN_DEG)
    }
}

/// Uma partícula de gás numa câmara. `s` vai de um apex ao outro e `t` da carcaça (0) à face do
/// rotor (1): o gás acompanha a câmara, abrindo quando ela cresce e se juntando quando ela encolhe.
pub struct RotaryGas {
    pub chamber: Entity,
    pub s: f32,
    pub t: f32,
    pub vs: f32,
    pub vt: f32,
    pub kind: GasKind,
}

//! Componentes: só dados. Nenhuma lógica aqui.
//!
//! Peças se referem umas às outras por `Entity` (ex.: um `Piston` aponta para seu `Cylinder`),
//! então qualquer combinação de peças pode ser montada sem mudar os sistemas.

use crate::ecu::Cycle;
use hecs::Entity;
use raylib::prelude::Vector2;

/// Sistema de coordenadas de um cilindro: `x` perpendicular ao eixo, `h` ao longo do eixo.
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: Vector2,
    /// Direção do eixo (da origem para o cabeçote).
    pub u: Vector2,
    pub perp: Vector2,
}

impl Frame {
    pub fn new(origin: Vector2, angle_from_vertical_deg: f32) -> Self {
        let a = angle_from_vertical_deg.to_radians();
        let u = Vector2::new(a.sin(), -a.cos());
        Self {
            origin,
            u,
            perp: Vector2::new(-u.y, u.x),
        }
    }

    /// Ponto de tela a partir de coordenadas locais.
    pub fn p(&self, x: f32, h: f32) -> Vector2 {
        self.origin + self.u * h + self.perp * x
    }

    /// Ângulo do eixo em coordenadas de tela (rad).
    pub fn axis_angle(&self) -> f64 {
        self.u.y.atan2(self.u.x) as f64
    }
}

// ---------- Rotação e transmissão ----------

/// Qualquer coisa que gira (virabrequim, comando...). Ângulo acumulado, sem wrap, em rad.
pub struct Rotor {
    pub angle: f64,
}

/// Fonte de movimento: gira sozinho.
pub struct Spin {
    pub rpm: f32,
}

/// O turbo: só visual (o efeito nos números está em `ecu::performance`). A roda gira a `speed_rpm`,
/// que a janela ajusta pela pressão de turbo de agora; `scale` é o diâmetro de referência do motor.
pub struct Turbocharger {
    pub scale: f32,
    /// Folga entre a caixa que a vista mede do motor e o turbo: o motor passa dessa caixa (blocos, cabeçotes).
    pub gap: f32,
    /// Ângulo da roda, rad.
    pub angle: f32,
    pub speed_rpm: f32,
}

/// Quantas vezes a polia do supercharger gira mais que o virabrequim (diâmetro da polia do virabrequim
/// dividido pelo da polia do supercharger). Vale para o desenho e para a animação.
pub const SUPERCHARGER_DRIVE_RATIO: f32 = 1.4;

/// O supercharger: só visual (o efeito está em `ecu::performance`). A polia gira a `speed_rpm`, que a
/// janela ajusta pelo RPM do motor (é movido por correia pelo virabrequim); `scale` e `gap` como no turbo.
pub struct Supercharger {
    pub scale: f32,
    pub gap: f32,
    /// Ângulo da polia, rad.
    pub angle: f32,
    pub speed_rpm: f32,
}

/// Gira em função de outro `Rotor`: `angle = source.angle * ratio + offset`.
/// (Comando de válvulas = ratio 0.5 do virabrequim. Pode virar engrenagem, correia, etc.)
pub struct Geared {
    pub source: Entity,
    pub ratio: f64,
    pub offset: f64,
}

/// Posição de tela de um eixo.
pub struct Position(pub Vector2);

/// Só visual: carcaça redonda em volta do virabrequim (precisa de `Position` no eixo).
pub struct Crankcase {
    pub shaft: Entity,
    /// Raio interno.
    pub radius: f32,
    pub wall: f32,
}

/// Só visual: desenha um contrapeso/disco no eixo (precisa de `Position`).
pub struct CrankDisc {
    pub radius: f32,
}

/// Moente da manivela. `pos` e `angle` são calculados pelo sistema de cinemática.
pub struct CrankPin {
    pub shaft: Entity,
    pub radius: f32,
    pub phase: f64,
    /// Posição ao longo do eixo do virabrequim (usada só na vista isométrica).
    pub z: f32,
    pub pos: Vector2,
    pub angle: f64,
}

// ---------- Cilindro e peças móveis ----------

/// O cilindro em si: geometria, mais o estado do ciclo (calculado).
/// Os cilindros nascem com `Frame`.
pub struct Cylinder {
    pub pin: Entity,
    pub cycle: Cycle,
    pub bore: f32,
    /// Altura do plano do cabeçote (assento das válvulas).
    pub deck_h: f32,
    /// Altura da coroa do pistão (calculada; sem pistão fica fixa).
    pub piston_h: f32,
    /// Posição do cilindro ao longo do eixo do virabrequim (vista isométrica).
    pub z: f32,
    /// Em qual volta do ciclo o cilindro está em relação à geometria (0 ou uma volta inteira, em rad).
    /// É o que faz dois cilindros que sobem e descem juntos dispararem em momentos diferentes.
    pub cycle_offset: f32,
    /// Fase do ciclo em rad: 0..`cycle.period()`, 0 = PMS no início da admissão (calculada).
    pub phase: f32,
}

/// Parede do cilindro / bloco.
pub struct Block {
    pub cylinder: Entity,
    pub wall: f32,
}

pub struct Piston {
    pub cylinder: Entity,
    pub height: f32,
}

/// Liga o pistão ao moente e impõe a distância entre eles.
pub struct ConRod {
    pub piston: Entity,
    pub pin: Entity,
    pub length: f32,
}

// ---------- Cabeçote ----------

pub struct Head {
    pub cylinder: Entity,
}

/// Vela de ignição de um cilindro de pistão: no centro do cabeçote, entre as válvulas, com a ponta dentro da
/// câmara. A faísca (`glow`) acende no instante da ignição e apaga logo depois.
pub struct SparkPlug {
    pub cylinder: Entity,
    /// Posição ao lado do eixo do cilindro (0 = no centro, entre as válvulas).
    pub x: f32,
    /// Deslocamento ao longo do virabrequim em relação ao cilindro: as cames ocupam o centro, e a vela fica ao
    /// lado delas, do lado de quem olha, para não atravessá-las.
    pub z_offset: f32,
    /// Quanto a base da vela (o eletrodo de massa) avança para dentro da câmara, abaixo do plano do cabeçote.
    pub tip_depth: f32,
    /// Brilho da faísca: 1 na ignição, decai a 0 (calculado).
    pub glow: f32,
    /// Fase do ciclo do cilindro no quadro anterior, para achar o disparo entre dois quadros (calculado).
    pub last_phase: Option<f32>,
}

impl SparkPlug {
    /// A altura do vão entre os eletrodos, onde salta o arco e a chama nasce, num cilindro com o plano do cabeçote
    /// em `deck`: `GAP_ABOVE_BASE` acima da base do modelo `spark_plug.vox`.
    pub fn gap_height(&self, deck: f32) -> f32 {
        deck - self.tip_depth + SPARK_GAP_ABOVE_BASE
    }
}

/// O vão do modelo da vela fica a este tanto da base dele (2 voxels de 2 unidades de altura sobre o eletrodo de massa).
pub const SPARK_GAP_ABOVE_BASE: f32 = 4.0;

/// Lóbulo de came. Um `Rotor` (o comando) pode ter vários lóbulos.
pub struct CamLobe {
    pub camshaft: Entity,
    pub cylinder: Entity,
    /// Referencial em que a came está montada: o do próprio cilindro (cabeçote individual) ou o
    /// da bancada (cabeçote compartilhado por várias colunas).
    pub frame: Frame,
    /// Posição ao longo do eixo do virabrequim (a do cilindro que a came aciona).
    pub z: f32,
    /// Meia-largura do cabeçote que cobre esta came, na direção lateral.
    pub cover_half_w: f32,
    /// A came não fica sobre a haste da válvula: um balancim liga as duas.
    pub linked: bool,
    pub x: f32,
    pub center_h: f32,
    pub base: f32,
    pub lift_max: f32,
    pub half_width: f32,
    /// Ângulo do comando em que o pico do lóbulo está sobre o seguidor.
    pub tip_at: f64,
    /// Calculados:
    pub delta: f32,
    pub lift: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValveKind {
    Intake,
    Exhaust,
}

pub struct Valve {
    pub lobe: Entity,
    pub cylinder: Entity,
    pub kind: ValveKind,
    pub x: f32,
    pub stem_len: f32,
    /// Calculado a partir do lóbulo.
    pub lift: f32,
}

// ---------- Gás (partículas) ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GasKind {
    /// Mistura fresca (entrou pela admissão).
    Fresh,
    /// Queimando (depois da ignição).
    Burning,
    /// Gás queimado, a caminho do escape.
    Spent,
}

/// Uma partícula de gás dentro de um cilindro. `x` em coordenadas locais do `Frame`;
/// `r` é a posição como fração da altura da câmara (0 = coroa do pistão, 1 = cabeçote),
/// então o gás acompanha o pistão: espalha ao descer e comprime ao subir.
pub struct Particle {
    pub cylinder: Entity,
    pub x: f32,
    pub r: f32,
    /// Velocidades em px/s (`vh` ao longo do eixo do cilindro).
    pub vx: f32,
    pub vh: f32,
    pub kind: GasKind,
}

// ---------- Motor como entidade ----------

/// Raiz de um motor montado. Todas as peças dele carregam [`PartOf`] apontando para esta entidade,
/// então vários motores convivem no mesmo `World` e podem ser removidos independentemente.
pub struct Engine {
    pub name: String,
}

/// Esta entidade é peça do motor indicado.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PartOf(pub Entity);

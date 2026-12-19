//! Os tubos entre o motor, o turbo e o supercharger, como num carro:
//!
//! * escape: as pontas dos coletores de escape (cobre) vão à **entrada da turbina**, que é movida por esses
//!   gases; da turbina sai o escapamento, que desce;
//! * ar: a boca do compressor respira por um filtro; do compressor o ar vai à entrada do supercharger (se
//!   houver; os dois ficam em série) e, da saída dele, ao intercooler, na frente do coletor de admissão,
//!   e daí às pontas dos coletores. O supercharger não recebe escape: só ar, e é movido pela correia
//!   (`supercharger.rs`).
//!
//! Os tubos andam em ângulo reto (como tubos de verdade), com os cantos chanfrados e um flange em cada
//! canto e em cada ponta.

use super::{assets::Part, matrix::Mat4, painter::Painter, scene::Ends, supercharger, turbo};
use hecs::World;
use raylib::prelude::*;

const COPPER: Color = Color::new(196, 112, 72, 255);
const AIR: Color = Color::new(96, 140, 150, 255);
const FILTER: Color = Color::new(150, 205, 205, 255);
const INTERCOOLER: Color = Color::new(150, 160, 165, 255);
const FLANGE: Color = Color::new(170, 178, 180, 255);

/// Medidas em voxels do turbo (`u` no mundo).
const PIPE: f32 = 5.0;
const FLANGE_SCALE: f32 = 1.3;
const FLANGE_LENGTH: f32 = 1.4;
/// Quanto cada canto é chanfrado.
const BEND: f32 = 3.5;
const FILTER_DIAMETER: f32 = 12.0;
const FILTER_LENGTH: f32 = 6.0;
/// Largura, espessura e comprimento do intercooler (um bloco plano sobre o motor).
const INTERCOOLER_SIZE: (f32, f32, f32) = (16.0, 5.0, 26.0);
/// Saída do escapamento: para trás e para baixo.
const TAILPIPE: (f32, f32) = (12.0, 26.0);

fn average(points: &[Vector3]) -> Option<Vector3> {
    (!points.is_empty())
        .then(|| points.iter().fold(Vector3::zero(), |a, b| a + *b) * (1.0 / points.len() as f32))
}

fn at_height(v: Vector3, y: f32) -> Vector3 {
    Vector3::new(v.x, y, v.z)
}

/// Caminho de `a` a `b` por cima: sobe até a altura `level`, anda em x e depois em z lá em cima, e desce.
fn over(a: Vector3, b: Vector3, level: f32) -> Vec<Vector3> {
    vec![
        a,
        at_height(a, level),
        Vector3::new(b.x, level, a.z),
        at_height(b, level),
        b,
    ]
}

/// Tira os pontos repetidos e os que estão no meio de uma reta.
fn simplify(points: Vec<Vector3>) -> Vec<Vector3> {
    let mut out: Vec<Vector3> = Vec::new();
    for p in points {
        if out.last().is_some_and(|q| (*q - p).length() < 1e-3) {
            continue;
        }
        while out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            let (d1, d2) = ((b - a).normalize(), (p - b).normalize());
            if (d1 - d2).length() < 1e-4 {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// Um flange (anel um pouco mais grosso) no ponto `at`, com o eixo na direção `dir`.
fn flange<D: RaylibDraw3D>(p: &mut Painter<D>, at: Vector3, dir: Vector3, diameter: f32, u: f32) {
    let half = dir * (FLANGE_LENGTH * u * 0.5);
    p.pipe(at - half, at + half, diameter * FLANGE_SCALE, FLANGE);
}

/// Desenha o tubo pelos pontos, com os cantos chanfrados e flanges nos cantos e nas pontas.
fn tube<D: RaylibDraw3D>(
    p: &mut Painter<D>,
    points: Vec<Vector3>,
    color: Color,
    diameter: f32,
    u: f32,
) {
    let pts = simplify(points);
    if pts.len() < 2 {
        return;
    }
    let dir = |a: Vector3, b: Vector3| (b - a).normalize();
    // pontos do caminho já chanfrado: reta, diagonal, reta, ...
    let mut path = vec![pts[0]];
    for i in 1..pts.len() - 1 {
        let (a, c, b) = (pts[i - 1], pts[i], pts[i + 1]);
        let k = (BEND * u)
            .min((c - a).length() * 0.5)
            .min((b - c).length() * 0.5);
        path.push(c - dir(a, c) * k);
        path.push(c + dir(c, b) * k);
        flange(
            p,
            *path.iter().rev().nth(1).unwrap(),
            dir(a, c),
            diameter,
            u,
        );
        flange(p, *path.last().unwrap(), dir(c, b), diameter, u);
    }
    path.push(*pts.last().unwrap());
    for w in path.windows(2) {
        p.pipe(w[0], w[1], diameter, color);
    }
    flange(p, pts[0], dir(pts[0], pts[1]), diameter, u);
    flange(
        p,
        pts[pts.len() - 1],
        dir(pts[pts.len() - 2], pts[pts.len() - 1]),
        diameter,
        u,
    );
}

/// Filtro de ar numa boca: um tubo curto e um cilindro mais grosso na ponta, para fora de `mouth` em `dir`.
fn air_filter<D: RaylibDraw3D>(p: &mut Painter<D>, mouth: Vector3, dir: Vector3, u: f32) {
    let neck = mouth + dir * (4.0 * u);
    p.pipe(mouth, neck, PIPE * u, AIR);
    flange(p, neck, dir, PIPE * u, u);
    p.pipe(
        neck,
        neck + dir * (FILTER_LENGTH * u),
        FILTER_DIAMETER * u,
        FILTER,
    );
}

pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, base: &[Vector3], ends: &Ends) {
    let (turbo, sc) = (turbo::ports(world, base), supercharger::ports(world, base));
    let Some(u) = turbo.as_ref().map(|t| t.u).or(sc.as_ref().map(|s| s.u)) else {
        return;
    };
    let d = PIPE * u;
    let (up, back) = (Vector3::new(0.0, 1.0, 0.0), Vector3::new(0.0, 0.0, 1.0));
    let Some((lo, hi)) = turbo::extent(base) else {
        return;
    };
    let Some(intake) = average(&ends.intake) else {
        return;
    };

    // todos os tubos passam por cima do cabeçote: o escape num nível e o ar, um pouco mais alto
    let top = hi.y.max(ends.top) + 6.0 * u;
    let (exhaust_y, air_y) = (top, top + 11.0 * u);
    // o intercooler fica sobre o motor, no meio do comprimento, na altura do ar
    let cooler = Vector3::new(intake.x, air_y, (lo.z + hi.z) * 0.5);
    let half = Vector3::new(INTERCOOLER_SIZE.0, INTERCOOLER_SIZE.1, INTERCOOLER_SIZE.2) * (u * 0.5);

    if let Some(t) = &turbo {
        // escape: de cada ponta do coletor sobe, passa por cima do motor e desce na turbina
        for e in &ends.exhaust {
            tube(p, over(*e, t.turbine_in, exhaust_y), COPPER, d, u);
        }
        // escapamento: para trás e para baixo
        let out = t.turbine_out;
        let tail = out - back * (TAILPIPE.0 * u);
        tube(
            p,
            vec![out, tail, tail - up * (TAILPIPE.1 * u)],
            COPPER,
            d * 1.3,
            u,
        );
        // ar: o turbo respira pelo filtro
        air_filter(p, t.air_in, back, u);
    }

    // o ar: do compressor do turbo (se houver) ao supercharger (se houver) e ao intercooler, tudo por cima
    let mut from_turbo = turbo.as_ref().map(|t| t.air_out);
    if let Some(s) = &sc {
        match from_turbo.take() {
            // por cima do motor até o topo do supercharger, e desce na entrada
            Some(a) => {
                tube(p, over(a, s.air_in, air_y), AIR, d, u);
            }
            None => air_filter(p, s.air_in, up, u),
        }
        // a saída sai do lado do motor, sobe e vai ao intercooler pelo lado esquerdo dele
        let side = s.air_out.x + 6.0 * u;
        let into = Vector3::new(cooler.x - half.x, air_y, cooler.z);
        let pts = vec![
            s.air_out,
            Vector3::new(side, s.air_out.y, s.air_out.z),
            Vector3::new(side, air_y, s.air_out.z),
            Vector3::new(side, air_y, cooler.z),
            into,
        ];
        tube(p, pts, AIR, d, u);
    } else if let Some(a) = from_turbo {
        // só o turbo: do compressor sobe e entra no intercooler pelo lado direito dele
        let into = Vector3::new(cooler.x + half.x, air_y, cooler.z);
        tube(
            p,
            vec![
                a,
                at_height(a, air_y),
                Vector3::new(a.x, air_y, cooler.z),
                into,
            ],
            AIR,
            d,
            u,
        );
    }
    p.part(Part::Cube, cooler, Mat4::IDENTITY, half * 2.0, INTERCOOLER);
    // do intercooler, pela frente, a cada ponta do coletor de admissão: anda por cima e desce
    let out = Vector3::new(cooler.x, air_y, cooler.z + half.z);
    for e in &ends.intake {
        let pts = vec![
            out,
            Vector3::new(e.x, air_y, out.z),
            Vector3::new(e.x, air_y, e.z),
            *e,
        ];
        tube(p, pts, AIR, d, u);
    }
}

#[cfg(test)]
mod tests {
    use super::super::scene::manifold_ends;
    use super::*;
    use crate::engines::registry;

    /// Todo motor tem um coletor de escape e um de admissão por bancada (um canal de cada por rotor no
    /// rotativo), nas pontas da frente: é onde o turbo se liga.
    #[test]
    fn every_engine_has_manifold_ends_for_the_turbo() {
        let reg = registry();
        for design in reg.designs() {
            let config = reg.default_config(design.id()).unwrap();
            let line = design.build(&config.params).unwrap();
            let mut world = World::new();
            line.assemble(&mut world, Vector2::zero(), 200.0).unwrap();
            let ends = manifold_ends(&world);
            assert!(
                !ends.exhaust.is_empty() && ends.exhaust.len() == ends.intake.len(),
                "{}: {} exhaust, {} intake",
                design.id(),
                ends.exhaust.len(),
                ends.intake.len()
            );
            for (e, i) in ends.exhaust.iter().zip(&ends.intake) {
                assert!(
                    e.x.is_finite() && e.y.is_finite() && e.z.is_finite() && i.x.is_finite(),
                    "{}",
                    design.id()
                );
                assert!(
                    (*e - *i).length() > 1.0,
                    "{}: exhaust and intake at the same point",
                    design.id()
                );
            }
        }
        // V: duas bancadas; rotativo de 2 rotores: dois canais de cada
        let count = |id: &str| {
            let design = reg.get(id).unwrap();
            let line = design
                .build(&reg.default_config(id).unwrap().params)
                .unwrap();
            let mut world = World::new();
            line.assemble(&mut world, Vector2::zero(), 200.0).unwrap();
            manifold_ends(&world).exhaust.len()
        };
        assert_eq!((count("line"), count("v"), count("rotary")), (1, 2, 2));
    }

    /// O caminho por cima liga os dois pontos, sobe até o nível, anda um eixo de cada vez lá em cima e desce:
    /// nada fica abaixo do nível, a não ser as pontas.
    #[test]
    fn pipes_pass_over_the_engine() {
        let (a, b) = (Vector3::new(1.0, 2.0, 3.0), Vector3::new(5.0, -1.0, 9.0));
        let path = simplify(over(a, b, 20.0));
        assert_eq!(path.first(), Some(&a));
        assert_eq!(path.last(), Some(&b));
        assert_eq!(path.len(), 5);
        for point in &path[1..path.len() - 1] {
            assert_eq!(point.y, 20.0, "a point of the middle is not at the level");
        }
        for w in path.windows(2) {
            let d = w[1] - w[0];
            assert_eq!(
                [d.x, d.y, d.z].iter().filter(|c| c.abs() > 1e-6).count(),
                1,
                "a leg changes more than one axis"
            );
        }
        // alinhados em x e z: só sobe e desce, sem andar por cima
        assert_eq!(simplify(over(a, at_height(a, -5.0), 20.0)).len(), 3);
    }
}

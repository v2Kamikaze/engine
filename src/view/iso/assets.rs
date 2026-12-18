use super::{matrix::Mat4, voxel_mesh::VoxelGrid};
use raylib::prelude::*;
use std::mem::ManuallyDrop;

const MODELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models");
const SHADERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders");

/// As peças de voxel. O eixo comprido de cada uma é o y local; o resto é a largura (x) e a
/// profundidade (z). O tamanho final vem de quem desenha: o modelo é esticado até lá.
#[derive(Clone, Copy)]
pub enum Part {
    /// Cilindro cheio: pinos, eixos, hastes, discos.
    Cylinder,
    /// Meio tubo, aberto para +z local: cilindros do bloco e cárter.
    HalfTube,
    Cube,
    Piston,
    /// Came com o bico para +y local; o centro do círculo fica 3/20 do comprimento antes do centro.
    Lobe,
    /// Rotor do rotativo, com o apex 0 para +y, o centro do rotor na origem do desenho e o furo da engrenagem.
    Rotor,
    /// Anel da carcaça em epitrocoide, simétrico em volta do eixo.
    Housing,
    /// Turbo inteiro (compressor, cubo e turbina), 28 x 40 x 28 voxels, boca do compressor em -y local.
    Turbo,
    /// Roda do compressor, 12 x 4 x 12 voxels: gira em torno do y local.
    TurboWheel,
    /// Supercharger tipo Roots, 36 x 32 x 28 voxels; a frente (polia) em -y local.
    Supercharger,
    /// Polia do supercharger, 14 x 4 x 14 voxels: gira em torno do y local.
    SuperchargerPulley,
}

impl Part {
    const ALL: [(Part, &'static str); 11] = [
        (Part::Cylinder, "cylinder"),
        (Part::HalfTube, "half_tube"),
        (Part::Cube, "cube"),
        (Part::Piston, "piston"),
        (Part::Lobe, "lobe"),
        (Part::Rotor, "rotor"),
        (Part::Housing, "housing"),
        (Part::Turbo, "turbo"),
        (Part::TurboWheel, "turbo_wheel"),
        (Part::Supercharger, "supercharger"),
        (Part::SuperchargerPulley, "supercharger_pulley"),
    ];
}

struct Loaded {
    /// Não é descarregado: o raylib descarregaria também o shader, que é compartilhado e tem dono.
    model: ManuallyDrop<Model>,
    center: Vector3,
    size: Vector3,
}

/// Os modelos carregados de `assets/models` e o shader de luz de `assets/shaders`.
pub struct Assets {
    parts: Vec<Loaded>,
    _shader: Shader,
}

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<Self, String> {
        let shader = rl.load_shader(thread, Some(&format!("{SHADERS}/lit.vs")), Some(&format!("{SHADERS}/lit.fs")));
        let mut parts = Vec::new();
        for (_, name) in Part::ALL {
            let path = format!("{MODELS}/{name}.vox");
            let (model, min, max) = load_model(rl, thread, &path)?;
            let model = ManuallyDrop::new(model);
            // todos os materiais usam o mesmo shader
            for i in 0..model.materialCount as usize {
                unsafe { (*model.materials.add(i)).shader = *shader.as_ref() };
            }
            parts.push(Loaded { model, center: (min + max) * 0.5, size: max - min });
        }
        Ok(Self { parts, _shader: shader })
    }

    /// Desenha `part` com o centro em `center`, no tamanho `size` (largura, comprimento,
    /// profundidade), girado por `rot` em torno do centro.
    pub fn draw(&mut self, d: &mut impl RaylibDraw3D, part: Part, center: Vector3, rot: Mat4, size: Vector3, tint: Color) {
        let l = &mut self.parts[part as usize];
        let m = Mat4::translate(-l.center.x, -l.center.y, -l.center.z)
            .then(Mat4::scale(size.x / l.size.x, size.y / l.size.y, size.z / l.size.z))
            .then(rot)
            .then(Mat4::translate(center.x, center.y, center.z));
        l.model.set_transform(&m.to_raylib());
        d.draw_model(&*l.model, Vector3::zero(), 1.0, tint);
    }
}

/// Lê um `.vox`, junta as faces dos voxels (`voxel_mesh`) e monta o modelo do raylib. Devolve também
/// os cantos da caixa do modelo.
fn load_model(rl: &mut RaylibHandle, thread: &RaylibThread, path: &str) -> Result<(Model, Vector3, Vector3), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let mesh = VoxelGrid::parse(&bytes).and_then(|g| g.mesh()).map_err(|e| format!("{path}: {e}"))?;
    let vertices: Vec<Vector3> = mesh.vertices.iter().map(|v| Vector3::new(v[0], v[1], v[2])).collect();
    let normals: Vec<Vector3> = mesh.normals.iter().map(|v| Vector3::new(v[0], v[1], v[2])).collect();
    let colors: Vec<Color> = mesh.colors.iter().map(|c| Color::new(c[0], c[1], c[2], c[3])).collect();
    let texcoords = vec![Vector2::zero(); vertices.len()];
    let (mut min, mut max) = (vertices[0], vertices[0]);
    for v in &vertices {
        (min, max) = (Vector3::new(min.x.min(v.x), min.y.min(v.y), min.z.min(v.z)), Vector3::new(max.x.max(v.x), max.y.max(v.y), max.z.max(v.z)));
    }
    let built = Mesh::gen_mesh(&vertices, &texcoords).normals(&normals).colors(&colors).indices(&mesh.indices).build(thread).map_err(|e| format!("{path}: {e:?}"))?;
    // o modelo passa a ser o dono da malha
    let model = rl.load_model_from_mesh(thread, unsafe { built.make_weak() }).map_err(|e| format!("{path}: {e:?}"))?;
    Ok((model, min, max))
}

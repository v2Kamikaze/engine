use super::matrix::Mat4;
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
}

impl Part {
    const ALL: [(Part, &'static str); 7] = [
        (Part::Cylinder, "cylinder"),
        (Part::HalfTube, "half_tube"),
        (Part::Cube, "cube"),
        (Part::Piston, "piston"),
        (Part::Lobe, "lobe"),
        (Part::Rotor, "rotor"),
        (Part::Housing, "housing"),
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
            let model = rl.load_model(thread, &path).map_err(|e| format!("{path}: {e:?}"))?;
            let b = unsafe { raylib::ffi::GetModelBoundingBox(*model.as_ref()) };
            let (min, max) = (Vector3::new(b.min.x, b.min.y, b.min.z), Vector3::new(b.max.x, b.max.y, b.max.z));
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

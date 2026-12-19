use super::{matrix::Mat4, voxel_mesh::VoxelGrid};
use raylib::prelude::*;
use std::mem::ManuallyDrop;

// Na web os assets são empacotados com o programa e ficam em `assets/` (veja `web/build.sh`).
#[cfg(not(target_os = "emscripten"))]
const MODELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models");
#[cfg(not(target_os = "emscripten"))]
const SHADERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders");
#[cfg(target_os = "emscripten")]
const MODELS: &str = "assets/models";
#[cfg(target_os = "emscripten")]
const SHADERS: &str = "assets/shaders";
/// Os shaders da web são GLSL ES 1.00 (WebGL 1), sem instanciamento.
#[cfg(not(target_os = "emscripten"))]
const SHADER_SUFFIX: &str = "";
#[cfg(target_os = "emscripten")]
const SHADER_SUFFIX: &str = "_es";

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
    /// Vela de ignição com a bobina em cima, 10 x 48 x 10 voxels (2 unidades por voxel) e paleta própria (desenhar com
    /// tint branco): o eletrodo de massa fica na base (-y local) e a bobina em +y.
    SparkPlug,
}

impl Part {
    const ALL: [(Part, &'static str); 12] = [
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
        (Part::SparkPlug, "spark_plug"),
    ];
}

struct Loaded {
    /// Não é descarregado: o raylib descarregaria também o shader, que é compartilhado e tem dono.
    model: ManuallyDrop<Model>,
    /// A mesma malha com as normais suavizadas (a média nos vértices do mesmo ponto), para o contorno.
    outline: ManuallyDrop<Model>,
    /// As instâncias desta peça no quadro: a matriz, com a cor nos elementos m3, m7 e m11.
    batch: Vec<Matrix>,
    center: Vector3,
    size: Vector3,
}

/// Os modelos carregados de `assets/models` e o shader de luz de `assets/shaders`.
pub struct Assets {
    parts: Vec<Loaded>,
    _shader: Shader,
    outline_shader: Shader,
    screen_loc: i32,
}

/// Quanto o contorno é puxado para a câmera (profundidade normalizada), para aparecer também entre peças que se encostam.
const OUTLINE_BIAS: f32 = 0.0;
/// Espessura do contorno, em pixels.
const OUTLINE_PIXELS: f32 = 2.2;

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<Self, String> {
        let shader = rl.load_shader(
            thread,
            Some(&format!("{SHADERS}/lit{SHADER_SUFFIX}.vs")),
            Some(&format!("{SHADERS}/lit{SHADER_SUFFIX}.fs")),
        );
        let mut outline_shader = rl.load_shader(
            thread,
            Some(&format!("{SHADERS}/outline{SHADER_SUFFIX}.vs")),
            Some(&format!("{SHADERS}/outline{SHADER_SUFFIX}.fs")),
        );
        let (screen_loc, thickness_loc, bias_loc) = (
            outline_shader.get_shader_location("screen"),
            outline_shader.get_shader_location("thickness"),
            outline_shader.get_shader_location("bias"),
        );
        outline_shader.set_shader_value(bias_loc, OUTLINE_BIAS);
        outline_shader.set_shader_value(thickness_loc, OUTLINE_PIXELS);
        let mut parts = Vec::new();
        for (_, name) in Part::ALL {
            let path = format!("{MODELS}/{name}.vox");
            let (model, outline, min, max) = load_model(rl, thread, &path)?;
            let (model, outline) = (ManuallyDrop::new(model), ManuallyDrop::new(outline));
            // todos os materiais de cada tipo usam o mesmo shader
            for i in 0..model.materialCount as usize {
                unsafe { (*model.materials.add(i)).shader = *shader.as_ref() };
            }
            for i in 0..outline.materialCount as usize {
                unsafe { (*outline.materials.add(i)).shader = *outline_shader.as_ref() };
            }
            parts.push(Loaded {
                model,
                outline,
                batch: Vec::new(),
                center: (min + max) * 0.5,
                size: max - min,
            });
        }
        Ok(Self {
            parts,
            _shader: shader,
            outline_shader,
            screen_loc,
        })
    }

    /// Diz ao contorno o tamanho da janela (chame antes de desenhar o quadro).
    pub fn set_screen(&mut self, width: f32, height: f32) {
        self.outline_shader
            .set_shader_value(self.screen_loc, Vector2::new(width, height));
    }

    /// Põe `part` na fila do quadro, com o centro em `center`, no tamanho `size` (largura, comprimento,
    /// profundidade), girada por `rot` em torno do centro. `flush` desenha a fila.
    pub fn draw(
        &mut self,
        _d: &mut impl RaylibDraw3D,
        part: Part,
        center: Vector3,
        rot: Mat4,
        size: Vector3,
        tint: Color,
    ) {
        let l = &mut self.parts[part as usize];
        let m = Mat4::translate(-l.center.x, -l.center.y, -l.center.z)
            .then(Mat4::scale(
                size.x / l.size.x,
                size.y / l.size.y,
                size.z / l.size.z,
            ))
            .then(rot)
            .then(Mat4::translate(center.x, center.y, center.z));
        let mut m = m.to_raylib();
        (m.m3, m.m7, m.m11) = (
            tint.r as f32 / 255.0,
            tint.g as f32 / 255.0,
            tint.b as f32 / 255.0,
        );
        l.batch.push(m);
    }

    /// Desenha a fila do quadro, uma chamada instanciada por tipo de peça (e mais uma para o contorno): só as
    /// faces de trás, empurradas para fora, e depois a peça normal por cima.
    #[cfg(not(target_os = "emscripten"))]
    pub fn flush(&mut self, _d: &mut impl RaylibDraw3D) {
        for l in &mut self.parts {
            if l.batch.is_empty() {
                continue;
            }
            let n = l.batch.len() as i32;
            unsafe {
                raylib::ffi::rlSetCullFace(raylib::ffi::rlCullMode::RL_CULL_FACE_FRONT as i32);
                raylib::ffi::DrawMeshInstanced(
                    *l.outline.meshes,
                    *l.outline.materials,
                    l.batch.as_ptr(),
                    n,
                );
                raylib::ffi::rlSetCullFace(raylib::ffi::rlCullMode::RL_CULL_FACE_BACK as i32);
                raylib::ffi::DrawMeshInstanced(
                    *l.model.meshes,
                    *l.model.materials,
                    l.batch.as_ptr(),
                    n,
                );
            }
            l.batch.clear();
        }
    }
}

/// Na web (WebGL 1) o desenho não é instanciado: uma chamada por instância, com a cor no material.
#[cfg(target_os = "emscripten")]
impl Assets {
    pub fn flush(&mut self, _d: &mut impl RaylibDraw3D) {
        for l in &mut self.parts {
            for m in l.batch.drain(..) {
                let tint = raylib::ffi::Color {
                    r: (m.m3 * 255.0 + 0.5) as u8,
                    g: (m.m7 * 255.0 + 0.5) as u8,
                    b: (m.m11 * 255.0 + 0.5) as u8,
                    a: 255,
                };
                let plain = Matrix {
                    m3: 0.0,
                    m7: 0.0,
                    m11: 0.0,
                    ..m
                };
                unsafe {
                    raylib::ffi::rlSetCullFace(raylib::ffi::rlCullMode::RL_CULL_FACE_FRONT as i32);
                    raylib::ffi::DrawMesh(*l.outline.meshes, *l.outline.materials, plain);
                    raylib::ffi::rlSetCullFace(raylib::ffi::rlCullMode::RL_CULL_FACE_BACK as i32);
                    (*(*l.model.materials).maps).color = tint;
                    raylib::ffi::DrawMesh(*l.model.meshes, *l.model.materials, plain);
                }
            }
        }
    }
}

/// Lê um `.vox`, junta as faces dos voxels (`voxel_mesh`) e monta o modelo do raylib. Devolve também
/// os cantos da caixa do modelo.
fn load_model(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    path: &str,
) -> Result<(Model, Model, Vector3, Vector3), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let mesh = VoxelGrid::parse(&bytes)
        .and_then(|g| g.mesh())
        .map_err(|e| format!("{path}: {e}"))?;
    let vertices: Vec<Vector3> = mesh
        .vertices
        .iter()
        .map(|v| Vector3::new(v[0], v[1], v[2]))
        .collect();
    let normals: Vec<Vector3> = mesh
        .normals
        .iter()
        .map(|v| Vector3::new(v[0], v[1], v[2]))
        .collect();
    let colors: Vec<Color> = mesh
        .colors
        .iter()
        .map(|c| Color::new(c[0], c[1], c[2], c[3]))
        .collect();
    let texcoords = vec![Vector2::zero(); vertices.len()];
    let (mut min, mut max) = (vertices[0], vertices[0]);
    for v in &vertices {
        (min, max) = (
            Vector3::new(min.x.min(v.x), min.y.min(v.y), min.z.min(v.z)),
            Vector3::new(max.x.max(v.x), max.y.max(v.y), max.z.max(v.z)),
        );
    }
    let built = Mesh::gen_mesh(&vertices, &texcoords)
        .normals(&normals)
        .colors(&colors)
        .indices(&mesh.indices)
        .build(thread)
        .map_err(|e| format!("{path}: {e:?}"))?;
    // o modelo passa a ser o dono da malha
    let model = rl
        .load_model_from_mesh(thread, unsafe { built.make_weak() })
        .map_err(|e| format!("{path}: {e:?}"))?;
    // a malha do contorno: as mesmas posições, com a normal de cada vértice igual à média das normais dos vértices naquele ponto
    let smooth = smoothed_normals(&vertices, &normals);
    let outline_mesh = Mesh::gen_mesh(&vertices, &texcoords)
        .normals(&smooth)
        .colors(&colors)
        .indices(&mesh.indices)
        .build(thread)
        .map_err(|e| format!("{path}: {e:?}"))?;
    let outline = rl
        .load_model_from_mesh(thread, unsafe { outline_mesh.make_weak() })
        .map_err(|e| format!("{path}: {e:?}"))?;
    Ok((model, outline, min, max))
}

/// Para cada vértice, a média (normalizada) das normais de todos os vértices na mesma posição: os cantos
/// do contorno andam todos na mesma direção e a malha não abre nas quinas.
fn smoothed_normals(vertices: &[Vector3], normals: &[Vector3]) -> Vec<Vector3> {
    let key = |v: &Vector3| {
        (
            (v.x * 1000.0).round() as i64,
            (v.y * 1000.0).round() as i64,
            (v.z * 1000.0).round() as i64,
        )
    };
    let mut sums: std::collections::HashMap<(i64, i64, i64), Vector3> =
        std::collections::HashMap::new();
    for (v, n) in vertices.iter().zip(normals) {
        let e = sums.entry(key(v)).or_insert_with(Vector3::zero);
        *e += *n;
    }
    vertices
        .iter()
        .map(|v| {
            let s = sums[&key(v)];
            if s.length() > 1e-6 {
                s.normalize()
            } else {
                Vector3::new(0.0, 1.0, 0.0)
            }
        })
        .collect()
}

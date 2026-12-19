//! Malha de um modelo de voxel (`.vox` do MagicaVoxel), sem raylib.
//!
//! O carregador de `.vox` do raylib gera 2 triângulos para cada face exposta de cada voxel. Aqui as
//! faces vizinhas, do mesmo plano e da mesma cor, são juntas num retângulo só (*greedy meshing*): a
//! forma e as cores são as mesmas, com bem menos triângulos.
//!
//! As convenções são as do carregador do raylib, para os modelos ficarem iguais: o `z` do voxel
//! (para cima no MagicaVoxel) vira o `y`, o `y` vira `z` (invertido), cada voxel mede 0,25 e a cor
//! `c` do voxel é a entrada `c - 1` do bloco `RGBA`.

/// Lado de um voxel, em unidades do mundo.
pub const VOXEL: f32 = 0.25;

/// Uma malha pronta para o raylib: quatro vértices por retângulo e dois triângulos indexados.
#[derive(Default, Debug)]
pub struct VoxelMesh {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[u8; 4]>,
    pub indices: Vec<u16>,
}

impl VoxelMesh {
    #[cfg(test)]
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// A grade de voxels de um modelo, já nos eixos do raylib.
pub struct VoxelGrid {
    size: [usize; 3],
    /// Índice de cor de cada voxel (0 = vazio), na ordem `x + sx * (y + sy * z)`.
    cells: Vec<u8>,
    palette: Vec<[u8; 4]>,
}

fn read_u32(bytes: &[u8], at: usize) -> Result<usize, String> {
    bytes
        .get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or_else(|| "arquivo .vox cortado".to_string())
}

impl VoxelGrid {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.get(..4) != Some(b"VOX ") {
            return Err("não é um arquivo .vox".into());
        }
        let version = read_u32(bytes, 4)?;
        if version != 150 && version != 200 {
            return Err(format!("versão {version} de .vox não suportada"));
        }
        let (mut dims, mut voxels, mut palette) = (None, Vec::new(), vec![[0u8; 4]; 256]);
        let mut at = 8;
        // os blocos vêm em sequência (MAIN não tem conteúdo, só filhos); só nos interessam três
        while at + 12 <= bytes.len() {
            let tag = &bytes[at..at + 4];
            let content = read_u32(bytes, at + 4)?;
            let body = at + 12;
            let chunk = bytes
                .get(body..body + content)
                .ok_or("bloco do .vox cortado")?;
            match tag {
                b"SIZE" => {
                    dims = Some([
                        read_u32(chunk, 0)?,
                        read_u32(chunk, 4)?,
                        read_u32(chunk, 8)?,
                    ])
                }
                b"XYZI" => {
                    let n = read_u32(chunk, 0)?;
                    let list = chunk.get(4..4 + 4 * n).ok_or("XYZI cortado")?;
                    voxels = list.as_chunks::<4>().0.to_vec();
                }
                b"RGBA" => {
                    // a cor de índice `i` é a entrada `i - 1`
                    for (i, c) in chunk.as_chunks::<4>().0.iter().take(255).enumerate() {
                        palette[i + 1] = *c;
                    }
                }
                _ => {}
            }
            at = body + content;
        }
        let [vx, vy, vz] = dims.ok_or("o .vox não tem SIZE")?;
        // eixos do raylib: x = x, y = z, z = (tamanho em y) - y - 1
        let size = [vx, vz, vy];
        let mut cells = vec![0u8; vx * vz * vy];
        for [x, y, z, color] in voxels {
            let (x, y, z) = (
                x as usize,
                z as usize,
                vy.checked_sub(y as usize + 1).ok_or("voxel fora do SIZE")?,
            );
            if x >= size[0] || y >= size[1] || z >= size[2] {
                return Err("voxel fora do SIZE".into());
            }
            cells[x + size[0] * (y + size[1] * z)] = color;
        }
        Ok(Self {
            size,
            cells,
            palette,
        })
    }

    fn get(&self, p: [i64; 3]) -> u8 {
        if (0..3).any(|a| p[a] < 0 || p[a] >= self.size[a] as i64) {
            return 0;
        }
        self.cells[p[0] as usize + self.size[0] * (p[1] as usize + self.size[1] * p[2] as usize)]
    }

    #[cfg(test)]
    /// Quantas faces expostas há (o que o carregador do raylib transforma em 2 triângulos cada).
    pub fn exposed_faces(&self) -> usize {
        let mut n = 0;
        for z in 0..self.size[2] as i64 {
            for y in 0..self.size[1] as i64 {
                for x in 0..self.size[0] as i64 {
                    if self.get([x, y, z]) == 0 {
                        continue;
                    }
                    for axis in 0..3 {
                        for side in [-1i64, 1] {
                            let mut q = [x, y, z];
                            q[axis] += side;
                            n += usize::from(self.get(q) == 0);
                        }
                    }
                }
            }
        }
        n
    }

    /// A malha com as faces juntas.
    pub fn mesh(&self) -> Result<VoxelMesh, String> {
        let mut mesh = VoxelMesh::default();
        for axis in 0..3 {
            let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
            let (nu, nv) = (self.size[ua], self.size[va]);
            for side in [-1i64, 1] {
                for k in 0..self.size[axis] as i64 {
                    // a cor da face de cada célula da fatia, ou 0 quando não há face
                    let mut mask = vec![0u8; nu * nv];
                    for v in 0..nv {
                        for u in 0..nu {
                            let mut p = [0i64; 3];
                            (p[axis], p[ua], p[va]) = (k, u as i64, v as i64);
                            let color = self.get(p);
                            p[axis] += side;
                            if color != 0 && self.get(p) == 0 {
                                mask[u + nu * v] = color;
                            }
                        }
                    }
                    for v in 0..nv {
                        let mut u = 0;
                        while u < nu {
                            let color = mask[u + nu * v];
                            if color == 0 {
                                u += 1;
                                continue;
                            }
                            let mut w = 1;
                            while u + w < nu && mask[u + w + nu * v] == color {
                                w += 1;
                            }
                            let mut h = 1;
                            while v + h < nv && (0..w).all(|i| mask[u + i + nu * (v + h)] == color)
                            {
                                h += 1;
                            }
                            for dv in 0..h {
                                for du in 0..w {
                                    mask[u + du + nu * (v + dv)] = 0;
                                }
                            }
                            self.quad(&mut mesh, [axis, ua, va], side, k, [u, v, w, h], color)?;
                            u += w;
                        }
                    }
                }
            }
        }
        Ok(mesh)
    }

    fn quad(
        &self,
        mesh: &mut VoxelMesh,
        [axis, ua, va]: [usize; 3],
        side: i64,
        k: i64,
        [u, v, w, h]: [usize; 4],
        color: u8,
    ) -> Result<(), String> {
        let plane = (k + i64::from(side > 0)) as f32;
        let corner = |du: usize, dv: usize| {
            let mut p = [0.0f32; 3];
            (p[axis], p[ua], p[va]) = (plane, (u + du) as f32, (v + dv) as f32);
            [p[0] * VOXEL, p[1] * VOXEL, p[2] * VOXEL]
        };
        // sentido anti-horário visto de fora: (axis, ua, va) é um giro cíclico, então u -> v tem
        // a normal +axis; do lado negativo a ordem se inverte
        let mut corners = [corner(0, 0), corner(w, 0), corner(w, h), corner(0, h)];
        if side < 0 {
            corners.reverse();
        }
        let base =
            u16::try_from(mesh.vertices.len()).map_err(|_| "a malha passa de 65535 vértices")?;
        if mesh.vertices.len() + 4 > u16::MAX as usize {
            return Err("a malha passa de 65535 vértices".into());
        }
        let mut normal = [0.0f32; 3];
        normal[axis] = side as f32;
        for c in corners {
            mesh.vertices.push(c);
            mesh.normals.push(normal);
            mesh.colors.push(self.palette[color as usize]);
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const MODELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models");
    const NAMES: [&str; 11] = [
        "cylinder",
        "half_tube",
        "cube",
        "piston",
        "lobe",
        "rotor",
        "housing",
        "turbo",
        "turbo_wheel",
        "supercharger",
        "supercharger_pulley",
    ];

    fn load(name: &str) -> VoxelGrid {
        VoxelGrid::parse(&std::fs::read(format!("{MODELS}/{name}.vox")).unwrap()).unwrap()
    }

    /// Triângulos que o carregador do raylib gerava (medidos antes desta mudança): 2 por face exposta.
    #[test]
    fn exposed_faces_match_what_the_raylib_loader_built() {
        let expected = [
            ("cylinder", 832),
            ("half_tube", 968),
            ("cube", 192),
            ("piston", 1856),
            ("lobe", 1384),
            ("rotor", 9488),
            ("housing", 7504),
        ];
        for (name, triangles) in expected {
            assert_eq!(load(name).exposed_faces() * 2, triangles, "{name}");
        }
    }

    /// As faces do voxel, uma a uma, cobertas pela malha: cada face exposta aparece em exatamente um
    /// retângulo, com a mesma cor, e nenhuma face escondida aparece.
    #[test]
    fn the_merged_mesh_covers_exactly_the_exposed_faces() {
        for name in NAMES {
            let grid = load(name);
            let mesh = grid.mesh().unwrap();
            // cada retângulo vira as faces unitárias que cobre: (eixo, lado, posição) -> cor
            let mut covered: BTreeMap<(usize, i32, [i64; 3]), [u8; 4]> = BTreeMap::new();
            for (q, quad) in mesh.indices.chunks(6).enumerate() {
                let vs: Vec<[f32; 3]> = (0..4)
                    .map(|i| mesh.vertices[mesh.indices[q * 6 + [0, 1, 2, 5][i]] as usize])
                    .collect();
                let n = mesh.normals[quad[0] as usize];
                let axis = (0..3).find(|&a| n[a] != 0.0).unwrap();
                let side = n[axis] as i32;
                let to_voxel = |p: [f32; 3]| [0, 1, 2].map(|a| (p[a] / VOXEL).round() as i64);
                let (lo, hi) = (
                    [0, 1, 2].map(|a| vs.iter().map(|p| to_voxel(*p)[a]).min().unwrap()),
                    [0, 1, 2].map(|a| vs.iter().map(|p| to_voxel(*p)[a]).max().unwrap()),
                );
                assert_eq!(lo[axis], hi[axis], "{name}: the quad is not flat");
                let cell_axis = if side > 0 { lo[axis] - 1 } else { lo[axis] };
                let ranges: Vec<std::ops::Range<i64>> = (0..3)
                    .map(|a| {
                        if a == axis {
                            cell_axis..cell_axis + 1
                        } else {
                            lo[a]..hi[a]
                        }
                    })
                    .collect();
                for x in ranges[0].clone() {
                    for y in ranges[1].clone() {
                        for z in ranges[2].clone() {
                            let prev = covered
                                .insert((axis, side, [x, y, z]), mesh.colors[quad[0] as usize]);
                            assert!(prev.is_none(), "{name}: a face is covered twice");
                        }
                    }
                }
            }
            assert_eq!(
                covered.len(),
                grid.exposed_faces(),
                "{name}: the mesh covers a different number of faces"
            );
            for ((axis, side, p), color) in &covered {
                let mut here = *p;
                assert_ne!(grid.get(here), 0, "{name}: a face on an empty voxel");
                assert_eq!(
                    grid.palette[grid.get(here) as usize],
                    *color,
                    "{name}: wrong color"
                );
                here[*axis] += *side as i64;
                assert_eq!(grid.get(here), 0, "{name}: a hidden face is drawn");
            }
        }
    }

    /// Todo triângulo está de frente para fora (o raylib descarta a face de trás): a normal da
    /// geometria aponta no mesmo sentido da normal do vértice.
    #[test]
    fn every_triangle_faces_outward() {
        for name in NAMES {
            let mesh = load(name).mesh().unwrap();
            for t in mesh.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]);
                let (e1, e2) = (
                    [0, 1, 2].map(|i| b[i] - a[i]),
                    [0, 1, 2].map(|i| c[i] - a[i]),
                );
                let cross = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let n = mesh.normals[t[0] as usize];
                let dot: f32 = (0..3).map(|i| cross[i] * n[i]).sum();
                assert!(dot > 0.0, "{name}: a triangle faces inward");
            }
        }
    }

    #[test]
    fn the_merged_mesh_has_far_fewer_triangles_and_the_same_bounds() {
        let mut before = 0;
        let mut after = 0;
        for name in NAMES {
            let grid = load(name);
            let mesh = grid.mesh().unwrap();
            let (b, a) = (grid.exposed_faces() * 2, mesh.triangle_count());
            println!("{name:10} {b:5} -> {a:5} triangles");
            assert!(a <= b);
            before += b;
            after += a;
            // a caixa é a dos voxels: cada eixo vai de 0 ao tamanho do modelo
            let max = |axis: usize| {
                mesh.vertices
                    .iter()
                    .map(|v| v[axis])
                    .fold(f32::MIN, f32::max)
            };
            let min = |axis: usize| {
                mesh.vertices
                    .iter()
                    .map(|v| v[axis])
                    .fold(f32::MAX, f32::min)
            };
            for (axis, size) in grid.size.iter().enumerate() {
                assert!(
                    min(axis) >= 0.0 && max(axis) <= *size as f32 * VOXEL + 1e-4,
                    "{name}: out of the grid"
                );
            }
        }
        println!("total {before} -> {after}");
        assert!(
            after * 2 < before,
            "merging should at least halve the triangles ({before} -> {after})"
        );
    }

    /// O turbo e a roda são simétricos em volta do eixo (o y do raylib): em cada camada, o centro dos
    /// voxels é o centro do modelo, sem desvio para nenhum lado.
    #[test]
    fn the_turbo_parts_are_centered_on_their_axis() {
        // o supercharger só é simétrico de lado a lado: tem o duto de entrada em cima
        for (name, vertical) in [
            ("turbo", true),
            ("turbo_wheel", true),
            ("supercharger", false),
            ("supercharger_pulley", true),
        ] {
            let g = load(name);
            let [sx, sy, sz] = g.size;
            for y in 0..sy {
                let (mut n, mut cx, mut cz) = (0.0f32, 0.0f32, 0.0f32);
                for z in 0..sz {
                    for x in 0..sx {
                        if g.cells[x + sx * (y + sy * z)] != 0 {
                            n += 1.0;
                            cx += x as f32 + 0.5;
                            cz += z as f32 + 0.5;
                        }
                    }
                }
                if n > 0.0 {
                    assert!(
                        (cx / n - sx as f32 / 2.0).abs() < 0.05
                            && (!vertical || (cz / n - sz as f32 / 2.0).abs() < 0.05),
                        "{name}: layer {y} off center ({}, {})",
                        cx / n,
                        cz / n
                    );
                }
            }
        }
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(VoxelGrid::parse(b"nope").is_err());
        assert!(VoxelGrid::parse(b"VOX \x96\x00\x00\x00MAIN").is_err());
        let ok = std::fs::read(format!("{MODELS}/cube.vox")).unwrap();
        assert!(VoxelGrid::parse(&ok[..ok.len() / 2]).is_err());
    }
}

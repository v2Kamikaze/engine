"""Gera os modelos de voxel de `assets/models`. Ver `tools/voxel.py`."""
import os
from voxel import Model

# Paleta compartilhada: o índice é a cor do voxel (1 = primeira cor).
# Tons de cinza: o código pinta cada peça multiplicando pela cor da peça (tint).
PALETTE = [
    (255, 255, 255),  # 1 claro
    (205, 205, 205),  # 2 médio
    (150, 150, 150),  # 3 escuro
]
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "models")


def cylinder():
    """Cilindro cheio, eixo no z do voxel (vira o eixo y no raylib): 12 de diâmetro x 4 de altura.
    O comprimento é esticado ao desenhar, então poucos voxels de altura bastam (menos faces)."""
    m = Model(12, 12, 4)
    m.cylinder_z(6, 6, 6, 0, 4, 1)
    return m


def half_tube():
    """Meio tubo (corte): diâmetro 24, parede de 15% do raio; o lado y < 12 é removido para mostrar
    o interior. A superfície de dentro é mais escura (cor 3)."""
    m = Model(24, 24, 4)
    m.cylinder_z(12, 12, 12, 0, 4, 1, inner=10.2)
    for key in [k for k in m.voxels if k[1] < 12]:
        del m.voxels[key]
    for (x, y, z) in list(m.voxels):
        if ((x + 0.5 - 12) ** 2 + (y + 0.5 - 12) ** 2) ** 0.5 < 11.2:
            m.voxels[(x, y, z)] = 3
    return m


def cube():
    m = Model(4, 4, 4)
    m.box(0, 0, 0, 4, 4, 4, 1)
    return m


def piston():
    """16 de diâmetro x 8 de altura; coroa clara e dois canais de anel."""
    m = Model(16, 16, 8)
    m.cylinder_z(8, 8, 8, 0, 8, 2)
    m.cylinder_z(8, 8, 8, 7, 8, 1)
    for z in (4, 5):
        m.cylinder_z(8, 8, 8, z, z + 1, 3, inner=7.0)
    return m


def lobe():
    """Came: círculo de raio 7 com o bico para +z (alcance 13), extrudada em y (4 de espessura)."""
    import math
    m = Model(14, 4, 20)
    for x in range(14):
        for z in range(20):
            px, pz = x + 0.5 - 7, z + 0.5 - 7  # centro do círculo em (7, 7)
            r = math.hypot(px, pz)
            ang = math.atan2(px, pz)  # 0 = direção do bico
            reach = 7 + 6 * max(0.0, math.cos(ang)) ** 6
            if r <= reach:
                for y in range(4):
                    m.set(x, y, z, 2 if r > 5 else 1)
    return m


os.makedirs(OUT, exist_ok=True)
for name, make in [("cylinder", cylinder), ("half_tube", half_tube), ("cube", cube), ("piston", piston), ("lobe", lobe)]:
    make().save(os.path.join(OUT, name + ".vox"), PALETTE)
print("ok")

"""Escritor mínimo de arquivos MagicaVoxel (.vox) e primitivas para montar peças.

Uso: `python3 tools/make_models.py` regenera `assets/models/*.vox`. Os arquivos gerados são só
um ponto de partida: podem ser substituídos por modelos feitos à mão no MagicaVoxel, com o mesmo
nome, sem mudar o código (o código só conhece os nomes e a escala).
"""
import struct


class Model:
    """Grade de voxels; (x, y, z) com z para cima, como no MagicaVoxel. Cor = índice 1..255."""

    def __init__(self, size_x, size_y, size_z):
        self.size = (size_x, size_y, size_z)
        self.voxels = {}

    def set(self, x, y, z, color):
        sx, sy, sz = self.size
        if 0 <= x < sx and 0 <= y < sy and 0 <= z < sz:
            self.voxels[(x, y, z)] = color

    def box(self, x0, y0, z0, x1, y1, z1, color):
        for x in range(x0, x1):
            for y in range(y0, y1):
                for z in range(z0, z1):
                    self.set(x, y, z, color)

    def cylinder_z(self, cx, cy, radius, z0, z1, color, inner=0.0):
        """Cilindro (ou tubo, com `inner`) ao longo de z, centrado em (cx, cy)."""
        r = int(radius + 1)
        for x in range(int(cx - r), int(cx + r) + 1):
            for y in range(int(cy - r), int(cy + r) + 1):
                d = ((x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2) ** 0.5
                if inner <= d <= radius:
                    for z in range(z0, z1):
                        self.set(x, y, z, color)

    def save(self, path, palette):
        sx, sy, sz = self.size
        xyzi = struct.pack("<i", len(self.voxels)) + b"".join(struct.pack("<4B", x, y, z, c) for (x, y, z), c in self.voxels.items())
        rgba = b"".join(struct.pack("<4B", *c, 255) for c in palette) + bytes(4 * (256 - len(palette)))

        def chunk(tag, content, children=b""):
            return tag + struct.pack("<ii", len(content), len(children)) + content + children

        children = chunk(b"SIZE", struct.pack("<3i", sx, sy, sz)) + chunk(b"XYZI", xyzi) + chunk(b"RGBA", rgba)
        with open(path, "wb") as f:
            f.write(b"VOX " + struct.pack("<i", 150) + chunk(b"MAIN", b"", children))

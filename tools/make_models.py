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


def turbo():
    """Turbo, 28 x 28 x 40, eixo no z do voxel e tudo concêntrico (sem desvio para nenhum lado). A boca do
    compressor fica em z = 0 (oca, para ver a roda por dentro) e a saída da turbina em z = 40. Do compressor
    para a turbina: boca, carcaça do compressor (cor 1, clara) com um anel de reforço, cubo central com
    duas nervuras (cor 2) e carcaça da turbina (cor 3, escura) com o tubo de saída."""
    m = Model(28, 28, 40)
    c = 14
    # boca do compressor: tubo de raio 8, parede 2,5, oco até a roda
    m.cylinder_z(c, c, 8.0, 0, 5, 1, inner=5.5)
    # carcaça do compressor, com um anel de reforço no meio
    m.cylinder_z(c, c, 11.0, 5, 17, 1)
    m.cylinder_z(c, c, 13.0, 10, 12, 1)
    # cubo central e nervuras
    m.cylinder_z(c, c, 6.0, 17, 24, 2)
    for z in (18, 22):
        m.cylinder_z(c, c, 8.0, z, z + 1, 2)
    # carcaça da turbina, com o anel de reforço, e o tubo de saída (oco)
    m.cylinder_z(c, c, 11.0, 24, 36, 3)
    m.cylinder_z(c, c, 13.0, 28, 30, 3)
    m.cylinder_z(c, c, 7.0, 36, 40, 3, inner=4.5)
    # fundo da boca: o furo da roda
    m.cylinder_z(c, c, 5.5, 5, 6, 2)
    return m


def turbo_wheel():
    """Roda do compressor, 12 x 12 x 4: cubo de raio 2,5 e seis pás finas até o raio 5,5. Gira em z."""
    import math
    m = Model(12, 12, 4)
    c = 6
    m.cylinder_z(c, c, 2.5, 0, 4, 2)
    for k in range(6):
        a = k * math.pi / 3
        for i in range(10, 56):
            r = i / 10.0
            # a pá encosta o cubo e se curva um pouco
            t = a + 0.25 * (r / 5.5)
            m.set(int(c + r * math.cos(t)), int(c + r * math.sin(t)), 0, 1)
            m.set(int(c + r * math.cos(t)), int(c + r * math.sin(t)), 1, 1)
            m.set(int(c + r * math.cos(t)), int(c + r * math.sin(t)), 2, 3 if r > 4.5 else 1)
            m.set(int(c + r * math.cos(t)), int(c + r * math.sin(t)), 3, 3 if r > 4.5 else 1)
    return m


# Paleta própria da vela (cores reais; a peça é desenhada com tint branco): 1 casca de metal, 2 porca,
# 3 cerâmica, 4 capa de borracha, 5 bobina, 6 detalhe da bobina, 7 eletrodos
SPARK_PLUG_PALETTE = [
    (176, 182, 182),
    (122, 128, 132),
    (232, 230, 214),
    (26, 30, 36),
    (54, 60, 72),
    (96, 112, 142),
    (214, 218, 218),
]


def spark_plug():
    """Vela com bobina sobre a vela (coil-on-plug), 10 x 10 x 48, eixo no z do voxel, 2 unidades do mundo por voxel
    (20 x 96). De baixo para cima: eletrodo de massa em L (z 0 a 5, dobrado para baixo do central) e eletrodo
    central (z 3 a 6), com um vão de 2 voxels entre eles para o arco; nariz de cerâmica e casca roscada (que ficam
    no cabeçote), porca sextavada (z 15 a 19), isolante de cerâmica com dois anéis (z 19 a 31), capa preta
    (z 31 a 40) e a bobina quadrada (z 40 a 48) com uma faixa clara."""
    m = Model(10, 10, 48)
    c = 5
    # eletrodo central (2 x 2) e o de massa: sobe pelo lado +x, dobra e passa por baixo do central
    m.box(4, 4, 3, 6, 6, 6, 7)
    m.box(8, 4, 0, 9, 6, 5, 7)
    m.box(4, 4, 0, 9, 6, 1, 7)
    # nariz de cerâmica e casca roscada
    m.cylinder_z(c, c, 2.0, 4, 5, 3)
    m.cylinder_z(c, c, 3.2, 5, 15, 1)
    # porca sextavada (lados paralelos ao eixo x): 8,4 entre faces
    for x in range(10):
        for y in range(10):
            px, py = abs(x + 0.5 - c), abs(y + 0.5 - c)
            if py <= 4.2 and px * 0.866 + py * 0.5 <= 4.2:
                for z in range(15, 19):
                    m.set(x, y, z, 2)
    # isolante e anéis
    m.cylinder_z(c, c, 2.6, 19, 31, 3)
    for z in (23, 27):
        m.cylinder_z(c, c, 3.6, z, z + 2, 3)
    # capa de borracha, com a base mais larga
    m.cylinder_z(c, c, 4.2, 31, 34, 4)
    m.cylinder_z(c, c, 3.3, 34, 40, 4)
    # bobina: caixa quadrada com uma faixa clara e a tampa
    m.box(0, 0, 40, 10, 10, 48, 5)
    for x in range(10):
        for y in range(10):
            if x in (0, 9) or y in (0, 9):
                m.set(x, y, 43, 6)
    m.box(2, 2, 47, 8, 8, 48, 6)
    return m


def supercharger():
    """Supercharger tipo Roots, 36 x 28 x 32, eixo no z do voxel e simétrico em x. A frente (onde entra a polia) fica
    em z = 0: placa clara com o cárter dos dois rotores (cor 2, dois furos redondos que se cruzam em oito) e, no
    fundo, a placa traseira. Duto de entrada em cima e de saída nas laterais (cor 1)."""
    m = Model(36, 28, 32)
    # placas da frente e de trás
    m.box(4, 3, 0, 32, 25, 2, 3)
    m.box(4, 3, 30, 32, 25, 32, 3)
    # cárter: dois rotores lado a lado, raio 10 (o "8" do Roots)
    m.cylinder_z(12, 14, 10.5, 2, 30, 2)
    m.cylinder_z(24, 14, 10.5, 2, 30, 2)
    m.box(12, 5, 2, 24, 23, 30, 2)
    # duto de entrada em cima e dutos de saída nas laterais (o do lado do motor é o que se usa)
    m.box(8, 24, 6, 28, 28, 26, 1)
    m.box(0, 10, 6, 4, 18, 26, 1)
    m.box(32, 10, 6, 36, 18, 26, 1)
    return m


def supercharger_pulley():
    """Polia do supercharger, 14 x 14 x 4: aro de raio 6,5, quatro raios e cubo de raio 2. Gira em z."""
    m = Model(14, 14, 4)
    c = 7
    m.cylinder_z(c, c, 6.8, 0, 4, 3, inner=5.0)
    m.cylinder_z(c, c, 2.2, 0, 4, 2)
    for k in range(-6, 6):
        for z in range(0, 4):
            m.set(c + k, c, z, 1)
            m.set(c + k, c - 1, z, 1)
            m.set(c, c + k, z, 1)
            m.set(c - 1, c + k, z, 1)
    return m


# ---- rotativo: mesmas fórmulas de src/ecs/wankel.rs (13B: R 105, e 15, flecha 16) ----
R, E, SAGITTA = 105.0, 15.0, 16.0
UNIT = 3.0  # unidades do mundo por voxel nos modelos do rotativo


def rotor_outline(n=64):
    """Contorno do rotor com o apex 0 para +y e o centro do rotor na origem."""
    import math
    pts = []
    for k in range(3):
        a0, a1 = math.pi / 2 + 2 * math.pi / 3 * k, math.pi / 2 + 2 * math.pi / 3 * (k + 1)
        A, B = (R * math.cos(a0), R * math.sin(a0)), (R * math.cos(a1), R * math.sin(a1))
        mid = ((A[0] + B[0]) / 2, (A[1] + B[1]) / 2)
        am = (a0 + a1) / 2
        out = (math.cos(am), math.sin(am))
        chord = math.hypot(B[0] - A[0], B[1] - A[1])
        r = (chord * chord / 4 + SAGITTA ** 2) / (2 * SAGITTA)
        c = (mid[0] + out[0] * (SAGITTA - r), mid[1] + out[1] * (SAGITTA - r))
        g0, g1 = math.atan2(A[1] - c[1], A[0] - c[0]), math.atan2(B[1] - c[1], B[0] - c[0])
        d = (g1 - g0 + math.pi) % (2 * math.pi) - math.pi
        pts += [(c[0] + r * math.cos(g0 + d * i / n), c[1] + r * math.sin(g0 + d * i / n)) for i in range(n)]
    return pts


def inside_polygon(x, y, poly):
    c = False
    for i in range(len(poly)):
        (ax, ay), (bx, by) = poly[i], poly[(i + 1) % len(poly)]
        if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
            c = not c
    return c


def rotor():
    """Rotor: perfil no plano (x, z do voxel) com o apex 0 para +z, furo da engrenagem interna (raio 47) no
    centro e um rebaixo de combustão no meio de cada face, 4 voxels de espessura (o rebaixo deixa
    1 voxel de borda em cada ponta)."""
    import math
    poly = rotor_outline()
    shrunk = [(x * (1 - 8.0 / math.hypot(x, y)), y * (1 - 8.0 / math.hypot(x, y))) for x, y in poly]
    sx, sz, cx, cz = 64, 60, 32, 23  # o centro do rotor fica no voxel (cx, cz)
    m = Model(sx, 4, sz)
    for x in range(sx):
        for z in range(sz):
            wx, wy = (x + 0.5 - cx) * UNIT, (z + 0.5 - cz) * UNIT
            r = math.hypot(wx, wy)
            if not inside_polygon(wx, wy, poly) or r <= 47.0:
                continue
            # o meio de cada face está a 60, 180 e 300 graus
            ang = math.degrees(math.atan2(wy, wx)) % 360
            near_mid = min(abs((ang - mid + 180) % 360 - 180) for mid in (90 + 60, 90 + 180, 90 + 300))
            pocket = near_mid < 24 and not inside_polygon(wx, wy, shrunk)
            for y in range(4):
                if pocket and y in (1, 2):
                    continue
                m.set(x, y, z, 3 if r < 54.0 else (1 if y in (0, 3) else 2))
    return m


def housing():
    """Carcaça: anel de 9 de parede em volta da epitrocoide (R e^{iu} + e e^{3iu}), simétrico em volta do centro."""
    import math
    table = []
    for i in range(4096):
        u = 2 * math.pi * i / 4096
        px, py = R * math.cos(u) + E * math.cos(3 * u), R * math.sin(u) + E * math.sin(3 * u)
        table.append((math.atan2(py, px), math.hypot(px, py)))
    table.sort()

    def radius_at(phi):
        lo, hi = 0, len(table) - 1
        while hi - lo > 1:
            mid = (lo + hi) // 2
            if table[mid][0] <= phi:
                lo = mid
            else:
                hi = mid
        return table[lo][1] if abs(table[lo][0] - phi) < abs(table[hi][0] - phi) else table[hi][1]

    sx, sz = 86, 66
    m = Model(sx, 4, sz)
    for x in range(sx):
        for z in range(sz):
            wx, wy = (x + 0.5 - sx / 2) * UNIT, (z + 0.5 - sz / 2) * UNIT
            r, rh = math.hypot(wx, wy), radius_at(math.atan2(wy, wx))
            if rh <= r <= rh + 9.0:
                for y in range(4):
                    m.set(x, y, z, 1 if y in (0, 3) else 2)
    return m


os.makedirs(OUT, exist_ok=True)
for name, make in [("cylinder", cylinder), ("half_tube", half_tube), ("cube", cube), ("piston", piston), ("lobe", lobe), ("rotor", rotor), ("housing", housing), ("turbo", turbo), ("turbo_wheel", turbo_wheel), ("supercharger", supercharger), ("supercharger_pulley", supercharger_pulley), ("spark_plug", spark_plug)]:
    make().save(os.path.join(OUT, name + ".vox"), SPARK_PLUG_PALETTE if name == "spark_plug" else PALETTE)
print("ok")

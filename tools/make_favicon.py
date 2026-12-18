#!/usr/bin/env python3
"""Gera o favicon do site (web/favicon.svg e web/favicon.png): uma engrenagem em pixels, nas cores da interface.

Só usa a biblioteca padrão. O desenho é uma grade de 16x16; o PNG tem cada pixel ampliado 2x (32x32).
Uso: python3 tools/make_favicon.py
"""
import math, os, struct, zlib

N = 16
BG = (14, 27, 33)         # fundo da interface
DARK = (7, 15, 19)        # anel em volta do furo
CORE = (60, 200, 200)     # turquesa da admissão
LIGHT = (255, 160, 90)
MID = (224, 101, 56)      # laranja do bloco
SHADE = (150, 58, 34)
TOOTH = (255, 196, 64)    # dourado do escape
TEETH = 8


def pixel(x, y):
    dx, dy = x + 0.5 - N / 2, y + 0.5 - N / 2
    r = math.hypot(dx, dy)
    theta = math.atan2(dy, dx)
    if r <= 2.1:
        return CORE
    if r <= 3.1:
        return DARK
    # dente: avança até o raio externo onde o cosseno do ângulo é alto
    tooth = r <= 7.9 and math.cos(TEETH * theta) > 0.1
    if r <= 6.5 or tooth:
        if tooth and r > 6.5:
            return TOOTH
        # luz vinda de cima à esquerda, em três faixas
        k = (dx * -0.6 + dy * -0.8) / max(r, 1e-6)
        return LIGHT if k > 0.4 else SHADE if k < -0.4 else MID
    return BG


def grid():
    return [[pixel(x, y) for x in range(N)] for y in range(N)]


def write_svg(path, g):
    rects = []
    for y, row in enumerate(g):
        x = 0
        while x < N:
            c = row[x]
            w = 1
            while x + w < N and row[x + w] == c:
                w += 1
            rects.append(f'<rect x="{x}" y="{y}" width="{w}" height="1" fill="#{c[0]:02x}{c[1]:02x}{c[2]:02x}"/>')
            x += w
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {N} {N}" shape-rendering="crispEdges">' + ''.join(rects) + '</svg>\n'
    open(path, 'w').write(svg)


def write_png(path, g, scale=2):
    size = N * scale
    rows = b''
    for y in range(size):
        rows += b'\x00' + b''.join(bytes(g[y // scale][x // scale]) for x in range(size))
    def chunk(t, b):
        c = struct.pack('>I', len(b)) + t + b
        return c + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', size, size, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows, 9)) + chunk(b'IEND', b''))


if __name__ == '__main__':
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'web')
    g = grid()
    write_svg(os.path.join(out, 'favicon.svg'), g)
    write_png(os.path.join(out, 'favicon.png'), g)
    print('ok: web/favicon.svg, web/favicon.png')

#version 100
precision mediump float;
varying vec3 fragNormal;
varying vec4 fragColor;
uniform vec4 colDiffuse;
// Sombreamento em faixas (estilo quadrinhos): poucos tons, com bordas duras. Igual ao `lit.fs`.
void main() {
    vec3 light = normalize(vec3(-0.45, 0.75, 0.55));
    float l = dot(normalize(fragNormal), light);
    float k = l > 0.55 ? 1.0 : (l > 0.05 ? 0.78 : 0.58);
    gl_FragColor = vec4(fragColor.rgb * colDiffuse.rgb * k, fragColor.a * colDiffuse.a);
}

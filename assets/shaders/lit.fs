#version 330
in vec3 fragNormal;
in vec4 fragColor;
uniform vec4 colDiffuse;
out vec4 finalColor;
const vec3 LIGHT = normalize(vec3(-0.45, 0.75, 0.55));
// Sombreamento em faixas (estilo quadrinhos): poucos tons, com bordas duras.
void main() {
    float l = dot(normalize(fragNormal), LIGHT);
    float k = l > 0.55 ? 1.0 : (l > 0.05 ? 0.78 : 0.58);
    finalColor = vec4(fragColor.rgb * colDiffuse.rgb * k, fragColor.a * colDiffuse.a);
}

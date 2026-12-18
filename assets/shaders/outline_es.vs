#version 100
attribute vec3 vertexPosition;
attribute vec3 vertexNormal;
uniform mat4 mvp;
uniform vec2 screen;
uniform float thickness;
uniform float bias;
// Casco invertido, versão para a web (WebGL 1): igual ao `outline.vs`, sem instanciamento.
void main() {
    vec4 pos = mvp * vec4(vertexPosition, 1.0);
    vec2 dir = (mvp * vec4(vertexNormal, 0.0)).xy;
    if (length(dir) > 1e-5) {
        pos.xy += normalize(dir) * (thickness * 2.0 / screen) * pos.w;
    }
    pos.z -= bias * pos.w;
    gl_Position = pos;
}

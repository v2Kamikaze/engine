#version 330
in vec3 vertexPosition;
in vec3 vertexNormal;
in mat4 instanceTransform;
uniform mat4 mvp;
uniform vec2 screen;
uniform float thickness;
uniform float bias;
// Casco invertido: a malha empurrada para fora (em pixels, pelas normais suavizadas), desenhada só com as faces de trás.
void main() {
    mat4 model = mat4(vec4(instanceTransform[0].xyz, 0.0), vec4(instanceTransform[1].xyz, 0.0), vec4(instanceTransform[2].xyz, 0.0), vec4(instanceTransform[3].xyz, 1.0));
    mat4 full = mvp * model;
    vec4 pos = full * vec4(vertexPosition, 1.0);
    vec2 dir = (mat3(full) * vertexNormal).xy;
    if (length(dir) > 1e-5) {
        pos.xy += normalize(dir) * (thickness * 2.0 / screen) * pos.w;
    }
    pos.z -= bias * pos.w;
    gl_Position = pos;
}

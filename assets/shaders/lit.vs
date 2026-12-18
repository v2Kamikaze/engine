#version 330
in vec3 vertexPosition;
in vec3 vertexNormal;
in vec4 vertexColor;
// Uma matriz por instância (`DrawMeshInstanced`). A cor da instância vai nos elementos que seriam a linha de baixo
// da matriz: rgb em m3, m7 e m11 (0 a 1).
in mat4 instanceTransform;
uniform mat4 mvp;
out vec3 fragNormal;
out vec4 fragColor;
void main() {
    mat4 model = mat4(vec4(instanceTransform[0].xyz, 0.0), vec4(instanceTransform[1].xyz, 0.0), vec4(instanceTransform[2].xyz, 0.0), vec4(instanceTransform[3].xyz, 1.0));
    vec3 tint = vec3(instanceTransform[0].w, instanceTransform[1].w, instanceTransform[2].w);
    fragNormal = normalize(transpose(inverse(mat3(model))) * vertexNormal);
    fragColor = vec4(vertexColor.rgb * tint, vertexColor.a);
    gl_Position = mvp * model * vec4(vertexPosition, 1.0);
}

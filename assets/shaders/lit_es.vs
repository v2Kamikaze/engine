#version 100
attribute vec3 vertexPosition;
attribute vec3 vertexNormal;
attribute vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matNormal;
varying vec3 fragNormal;
varying vec4 fragColor;
// Versão para a web (WebGL 1, GLSL ES 1.00): sem instanciamento, a normal vem pronta no `matNormal` do raylib.
void main() {
    fragNormal = normalize(vec3(matNormal * vec4(vertexNormal, 0.0)));
    fragColor = vertexColor;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}

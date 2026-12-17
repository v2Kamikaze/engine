#version 330
in vec3 fragNormal;
in vec4 fragColor;
uniform vec4 colDiffuse;
out vec4 finalColor;
const vec3 LIGHT = normalize(vec3(-0.45, 0.75, 0.55));
void main() {
    float k = 0.45 + 0.55 * max(dot(normalize(fragNormal), LIGHT), 0.0);
    finalColor = vec4(fragColor.rgb * colDiffuse.rgb * k, fragColor.a * colDiffuse.a);
}

#version 330

in vec3 geometryColor;

out vec4 fragColor;

void main() {
    fragColor = vec4(geometryColor, 1.0);
}
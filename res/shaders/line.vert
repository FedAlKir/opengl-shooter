#version 330
in vec2 position;
in vec3 color;

uniform float angleSin;
uniform float angleCos;

out vec3 vertexColor;

void main() {
    vec2 newPos = position;
    newPos.x *= angleCos;
    newPos.y *= angleSin;
    gl_Position = vec4(position, 0.0, 1.0);
    vertexColor = color;
}
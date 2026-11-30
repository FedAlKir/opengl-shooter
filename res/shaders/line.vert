#version 330
in vec2 position;
in vec3 color;

uniform float angleSin;
uniform float angleCos;

out vec3 vertexColor;

void main() {
    vec2 newPos;
    newPos.x = position.x * angleCos - position.y * angleSin;
    newPos.y = position.x * angleSin + position.y * angleCos;
    gl_Position = vec4(newPos, 0.0, 1.0);
    vertexColor = color;
}
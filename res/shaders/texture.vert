#version 330
in vec2 position;
in vec2 vertexTexCoords;

out vec2 texCoords;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    texCoords = vertexTexCoords;
}
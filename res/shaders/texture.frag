#version 330
in vec2 texCoords;

uniform sampler2D logoTexture;
uniform sampler2D texture;
uniform bool useTexture;
uniform vec4 color;

out vec4 fragColor;

void main() {
    if (useTexture) {
        vec4 color0 = texture(logoTexture, texCoords);
        vec4 color1 = texture(texture, texCoords);
        fragColor = mix(color0, color1, 0.6) * color0.a;
    }
    else {
        fragColor = color;
    }
}
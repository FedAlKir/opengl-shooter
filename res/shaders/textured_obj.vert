#version 330

layout(location = 0) in vec3 position;
layout(location = 2) in vec2 vertexTexCoord;

out vec2 texCoord;

uniform vec3 pos;
uniform vec3 camVec;

uniform float camVecLength;
uniform float screenRatio;

const float zNear = 0.1;

vec4 calculateDisplay(vec3 p) {
    vec3 pVec = p - pos;

    float d = dot(pVec, camVec / camVecLength);

    vec3 vd = camVecLength / d * pVec - camVec;

    vec3 vr = vec3(camVec.y, -camVec.x, 0.0);
    float lambda = dot(vr, vd) / dot(vr, vr);

    vec2 display = vec2(
        length(lambda * vr) * sign(lambda),
        length(vd - lambda * vr) * sign(vd.z) * screenRatio
    );

    float z = d - 2 * zNear;

    return vec4(display * d, z, d);
}

void main() {
    gl_Position = calculateDisplay(position);
    texCoord = vertexTexCoord;
}
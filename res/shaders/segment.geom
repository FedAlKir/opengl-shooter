#version 330

layout(lines) in;
layout(line_strip, max_vertices = 2) out;

in vec3 vertexColor[];
out vec3 geometryColor;

uniform vec3 pos;
uniform vec3 camVec;
uniform float critAngleCos;
uniform float screenRatio;

bool isCountable(vec3 p) {
    return dot(camVec, p - pos) > 0.0;
}

vec2 calculateDisplay(vec3 p, vec3 pn) {
    // if (!isCountable(p) && !isCountable(pn)) {
    //     return vec2(0.0, 0.0);
    // }
    
    vec3 pVec;
    if (isCountable(p)) {
        pVec = p - pos;
    }
    else {
        pVec = pn + (critAngleCos - dot(camVec, pn - pos)) / (dot(p - pn, camVec)) * (p - pn) - pos;
    }

    float lambda = dot(camVec, camVec) / dot(pVec, camVec);

    vec3 vd = lambda * pVec - camVec;

    vec3 vr = vec3(camVec.y, -camVec.x, 0);
    lambda = dot(vr, vd) / dot(vr, vr);

    return vec2(
        length(lambda * vr) * sign(lambda),
        length(vd - lambda * vr) * sign(vd.z) * screenRatio
    );
}

void main() {
    vec3 p0 = gl_in[0].gl_Position.xyz;
    vec3 p1 = gl_in[1].gl_Position.xyz;

    gl_Position = vec4(calculateDisplay(p0, p1), 0.0, 1.0);
    geometryColor = vertexColor[0];
    EmitVertex();
    
    gl_Position = vec4(calculateDisplay(p1, p0), 0.0, 1.0);
    geometryColor = vertexColor[1];
    EmitVertex();

    EndPrimitive();
}
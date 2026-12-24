#version 330

layout(lines) in;
layout(line_strip, max_vertices = 2) out;

in vec3 vertexColor[];
out vec3 geometryColor;

uniform vec3 pos;
uniform vec3 camVec;

uniform float camVecLength;
uniform float critAngleCos;
uniform float screenRatio;

const float zNear = 0.1;
const float EPS = 1e-10;

float cos(vec3 v1, vec3 v2) {
    return dot(normalize(v1), normalize(v2));
}

bool isCountable(vec3 p) {
    return cos(camVec, p - pos) > critAngleCos;
}

bool isValid(vec3 v, vec3 v1, vec3 v2, float root) {
    if (isnan(root) || isinf(root) || root > 1.0 || root < 0.0) return false;

    return dot(v, v1 + v2 * root) > 0;
}

float calcLambda(vec3 p, vec3 pn) {
    vec3 v1 = pn - pos;
    vec3 v2 = p - pn;
    vec3 v = camVec * (1 / camVecLength);
    float cac = critAngleCos;

    float a = pow(cac, 2) * dot(v2, v2) - pow(abs(dot(v, v2)), 2);
    float b = 2.0 * (pow(cac, 2) * dot(v1, v2) - dot(v, v1) * dot(v, v2));
    float c = pow(cac, 2) * dot(v1, v1) - pow(abs(dot(v, v1)), 2);

    if (abs(a) < EPS) {
        if (abs(b) < EPS) return 0;

        float root = -c / b;
        if (isValid(v, v1, v2, root)) return root;
        return 0;
    }

    float D = b * b - 4.0 * a * c;

    if (D < 0) return 0;

    float root1 = (-b - sqrt(D)) / (2 * a);
    float root2 = (-b + sqrt(D)) / (2 * a);

    if (isValid(v, v1, v2, root1) && isValid(v, v1, v2, root2)) return max(root1, root2);
    if (isValid(v, v1, v2, root1)) return root1;
    if (isValid(v, v1, v2, root2)) return root2;
    return 0;
}

vec4 calculateDisplay(vec3 p, vec3 pn) {
    if (!isCountable(p) && !isCountable(pn)) {
        return vec2(0.0, 0.0);
    }
    
    vec3 pVec;
    if (isCountable(p)) {
        pVec = p - pos;
    }
    else {
        pVec = pn + calcLambda(p, pn) * (p - pn) - pos;
    }

    float lambda = dot(camVec, camVec) / dot(pVec, camVec);

    vec3 vd = lambda * pVec - camVec;

    vec3 vr = vec3(camVec.y, -camVec.x, 0);
    lambda = dot(vr, vd) / dot(vr, vr);

    vec2 display = vec2(
        length(lambda * vr) * sign(lambda),
        length(vd - lambda * vr) * sign(vd.z) * screenRatio
    );

    float d = dot(p - pos, camVec * (1 / camVecLength));
    float z = 1 - 2 * zNear / d;

    return vec4(display * d, z, d);
}

void main() {
    vec3 p0 = gl_in[0].gl_Position.xyz;
    vec3 p1 = gl_in[1].gl_Position.xyz;

    gl_Position = calculateDisplay(p0, p1);
    geometryColor = vertexColor[0];
    EmitVertex();
    
    gl_Position = calculateDisplay(p1, p0);
    geometryColor = vertexColor[1];
    EmitVertex();

    EndPrimitive();
}
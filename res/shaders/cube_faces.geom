#version 330

layout(triangles) in;
layout(triangle_strip, max_vertices = 4) out;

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

    float a = pow(cac, 2) * dot(v2, v2) - pow(dot(v, v2), 2);
    float b = 2 * (pow(cac, 2) * dot(v1, v2) - dot(v, v1) * dot(v, v2));
    float c = pow(cac, 2) * dot(v1, v1) - pow(dot(v, v1), 2);

    if (abs(a) < EPS) {
        if (abs(b) < EPS) return 0;

        float root = -c / b;
        if (isValid(v, v1, v2, root)) return root;
        return 0;
    }

    float D = b * b - 4 * a * c;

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

vec4 calculateDisplay(vec3 p) {
    return calculateDisplay(p, vec3(0.0, 0.0, 0.0));
}

void main() {
    vec3 p0 = gl_in[0].gl_Position.xyz;
    vec3 p1 = gl_in[1].gl_Position.xyz;
    vec3 p2 = gl_in[2].gl_Position.xyz;

    bool p0IsCountable = isCountable(p0);
    bool p1IsCountable = isCountable(p1);
    bool p2IsCountable = isCountable(p2);

    int countableCount = int(p0IsCountable) + int(p1IsCountable) + int(p2IsCountable);

    if (countableCount == 0) {
        return;
    }

    if (!p0IsCountable && p1IsCountable) {
        vec3 buff = p1;
        p1 = p0;
        p0 = buff;
        p0IsCountable = true;
        p1IsCountable = false;
    }
    if (!p1IsCountable && p2IsCountable) {
        vec3 buff = p2;
        p2 = p1;
        p1 = buff;
        p1IsCountable = true;
        p2IsCountable = false;
    }
    if (!p0IsCountable && p1IsCountable) {
        vec3 buff = p1;
        p1 = p0;
        p0 = buff;
        p0IsCountable = true;
        p1IsCountable = false;
    }

    if (countableCount == 1 || countableCount == 3) {
        gl_Position = calculateDisplay(p0);
        geometryColor = vertexColor[0];
        EmitVertex();
        
        gl_Position = calculateDisplay(p1, p0);
        geometryColor = vertexColor[1];
        EmitVertex();
        
        gl_Position = calculateDisplay(p2, p0);
        geometryColor = vertexColor[2];
        EmitVertex();
    
        EndPrimitive();
    }
    else if (countableCount == 2) {
        gl_Position = calculateDisplay(p2, p0);
        geometryColor = vertexColor[2];
        EmitVertex();
        
        gl_Position = calculateDisplay(p0);
        geometryColor = vertexColor[0];
        EmitVertex();
        
        gl_Position = calculateDisplay(p2, p1);
        geometryColor = vertexColor[2];
        EmitVertex();
        
        gl_Position = calculateDisplay(p1);
        geometryColor = vertexColor[1];
        EmitVertex();
    
        EndPrimitive();
    }
}
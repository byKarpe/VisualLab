package com.visuallab.app.render

object Shaders {

    val VERTEX_SHADER = """
        #version 300 es
        precision highp float;
        out vec2 vUv;
        void main() {
            vec2 p = vec2[3](vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[gl_VertexID];
            gl_Position = vec4(p, 0.0, 1.0);
            vUv = p * 0.5 + 0.5;
        }
    """.trimIndent()

    val FRAGMENT_SCENE = """
        #version 300 es
        precision highp float;
        precision highp int;

        uniform sampler2D uSource;
        uniform sampler2D uDye;
        uniform vec4 uCanvas; // ancho, alto, tiempo (s), 1 si hay imagen
        uniform vec4 uPixel;  // tamano de pixel, niveles, trama (0/1), ciclo de color
        uniform vec4 uFire;   // intensidad, velocidad, paleta (0 clasico, 1 verde, 2 azul), reservado
        uniform vec4 uImage;  // ancho fuente, alto fuente, aspecto fuente, reservado

        out vec4 outColor;

        float hash21(vec2 p) {
            vec3 p3 = fract(vec3(p.x, p.y, p.x) * 0.1031);
            p3 += dot(p3, p3.yzx + 33.33);
            return fract((p3.x + p3.y) * p3.z);
        }

        float noise(vec2 p) {
            vec2 i = floor(p);
            vec2 f = fract(p);
            vec2 w = f * f * (3.0 - 2.0 * f);
            float a = hash21(i);
            float b = hash21(i + vec2(1.0, 0.0));
            float c = hash21(i + vec2(0.0, 1.0));
            float d = hash21(i + vec2(1.0, 1.0));
            return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
        }

        float fbm(vec2 p) {
            float value = 0.0;
            float amp = 0.5;
            for (int i = 0; i < 5; i++) {
                value += amp * noise(p);
                p = p * 2.03 + vec2(17.3, 9.1);
                amp *= 0.5;
            }
            return value;
        }

        float bayer4(ivec2 p) {
            int x = p.x & 3;
            int y = p.y & 3;
            float m[16] = float[16](
                0.0, 8.0, 2.0, 10.0,
                12.0, 4.0, 14.0, 6.0,
                3.0, 11.0, 1.0, 9.0,
                15.0, 7.0, 13.0, 5.0);
            return (m[y * 4 + x] + 0.5) / 16.0;
        }

        vec3 rgb2hsv(vec3 c) {
            float mx = max(c.r, max(c.g, c.b));
            float mn = min(c.r, min(c.g, c.b));
            float d = mx - mn;
            float h = 0.0;
            if (d > 1e-5) {
                if (mx == c.r) {
                    h = (c.g - c.b) / d + (c.g < c.b ? 6.0 : 0.0);
                } else if (mx == c.g) {
                    h = (c.b - c.r) / d + 2.0;
                } else {
                    h = (c.r - c.g) / d + 4.0;
                }
                h = h / 6.0;
            }
            float s = mx > 1e-5 ? d / max(mx, 1e-5) : 0.0;
            return vec3(h, s, mx);
        }

        vec3 hsv2rgb(vec3 c) {
            vec3 k = vec3(1.0, 2.0 / 3.0, 1.0 / 3.0);
            vec3 p = abs(fract(vec3(c.x) + k) * 6.0 - 3.0);
            return c.z * mix(vec3(1.0), clamp(p - 1.0, vec3(0.0), vec3(1.0)), c.y);
        }

        vec3 backdrop(vec2 uv, float aspect, float time) {
            vec3 top = vec3(0.086, 0.043, 0.180);
            vec3 bottom = vec3(0.169, 0.078, 0.337);
            vec3 c = mix(top, bottom, smoothstep(0.0, 1.0, uv.y));
            vec2 p1 = vec2((uv.x - 0.62) * aspect, uv.y - 0.42);
            c += vec3(0.42, 0.11, 0.60) * 0.22 * (1.0 - smoothstep(0.0, 0.55, length(p1)));
            vec2 p2 = vec2((uv.x - 0.22) * aspect, uv.y - 0.72);
            c += vec3(0.66, 0.14, 0.60) * 0.16 * (1.0 - smoothstep(0.0, 0.50, length(p2)));
            c *= 0.98 + 0.02 * sin(time * 0.5);
            return c;
        }

        vec3 firePalette(float heat, float kind) {
            float t = clamp(heat, 0.0, 1.0);
            if (kind < 0.5) {
                vec3 a = mix(vec3(0.0, 0.0, 0.0), vec3(0.40, 0.02, 0.0), smoothstep(0.0, 0.3, t));
                vec3 b = mix(a, vec3(1.0, 0.28, 0.02), smoothstep(0.25, 0.6, t));
                vec3 c = mix(b, vec3(1.0, 0.78, 0.15), smoothstep(0.55, 0.85, t));
                return mix(c, vec3(1.0, 0.97, 0.85), smoothstep(0.85, 1.0, t));
            }
            if (kind < 1.5) {
                vec3 a = mix(vec3(0.0, 0.02, 0.02), vec3(0.0, 0.35, 0.16), smoothstep(0.0, 0.35, t));
                vec3 b = mix(a, vec3(0.25, 0.95, 0.35), smoothstep(0.3, 0.7, t));
                vec3 c = mix(b, vec3(0.80, 1.0, 0.65), smoothstep(0.65, 0.9, t));
                return mix(c, vec3(0.95, 1.0, 0.92), smoothstep(0.9, 1.0, t));
            }
            vec3 a = mix(vec3(0.0, 0.0, 0.05), vec3(0.05, 0.12, 0.65), smoothstep(0.0, 0.35, t));
            vec3 b = mix(a, vec3(0.10, 0.50, 1.0), smoothstep(0.3, 0.7, t));
            vec3 c = mix(b, vec3(0.55, 0.85, 1.0), smoothstep(0.65, 0.9, t));
            return mix(c, vec3(0.95, 0.98, 1.0), smoothstep(0.9, 1.0, t));
        }

        vec3 fireOverlay(vec2 uv, float aspect, float time, float intensity, float speed, float kind) {
            float x = uv.x * aspect;
            float y = 1.0 - uv.y;
            float tt = time * max(speed, 0.05);
            float n1 = fbm(vec2(x * 2.8, y * 2.0 + tt * 0.55));
            float n2 = fbm(vec2(x * 5.2 + n1 * 1.6, y * 3.2 - tt * 1.25));
            float reach = 0.62 * intensity;
            float top = reach * (0.45 + 0.55 * n2);
            float body = 1.0 - smoothstep(0.0, max(top, 0.001), y);
            float heat = clamp(body * (0.55 + 0.45 * n1) * (1.15 - y * 0.55), 0.0, 1.0);
            float shape = smoothstep(0.03, 0.35, heat);
            return firePalette(clamp(heat * 1.15, 0.0, 1.0), kind) * shape * (0.45 + 0.40 * intensity);
        }

        void main() {
            vec2 size = uCanvas.xy;
            vec2 uv = vec2(gl_FragCoord.x / size.x, 1.0 - gl_FragCoord.y / size.y);
            float time = uCanvas.z;
            float aspect = size.x / size.y;

            float pixelSize = max(uPixel.x, 1.0);
            vec2 cells = size / pixelSize;
            vec2 cellIndex = floor(uv * cells);
            vec2 cellUv = (cellIndex + 0.5) / cells;

            vec3 color = backdrop(cellUv, aspect, time);
            if (uCanvas.w > 0.5) {
                float imageAspect = max(uImage.z, 0.001);
                vec2 iuv = cellUv;
                if (aspect > imageAspect) {
                    iuv = vec2(cellUv.x, (cellUv.y - 0.5) * (imageAspect / aspect) + 0.5);
                } else {
                    iuv = vec2((cellUv.x - 0.5) * (aspect / imageAspect) + 0.5, cellUv.y);
                }
                vec3 c = texture(uSource, iuv).rgb;
                float levels = max(uPixel.y, 2.0);
                float threshold = (bayer4(ivec2(cellIndex)) - 0.5) * uPixel.z / levels;
                c = clamp(floor(c * levels + threshold + 0.5) / levels, vec3(0.0), vec3(1.0));
                if (uPixel.w > 0.001) {
                    vec3 hsv = rgb2hsv(c);
                    hsv.x = fract(hsv.x + time * uPixel.w * 0.18);
                    c = hsv2rgb(hsv);
                }
                color = c;
            }

            float fireIntensity = uFire.x;
            if (fireIntensity > 0.001) {
                color += fireOverlay(uv, aspect, time, fireIntensity, uFire.y, uFire.z);
            }

            vec2 duv = vec2(uv.x, 1.0 - uv.y);                 // FBO: t=0 abajo
            vec2 dyeTexel = 1.0 / vec2(textureSize(uDye, 0));
            vec3 dyeC = texture(uDye, duv).rgb;
            vec3 lc = texture(uDye, duv - vec2(dyeTexel.x, 0.0)).rgb;
            vec3 rc = texture(uDye, duv + vec2(dyeTexel.x, 0.0)).rgb;
            vec3 tc = texture(uDye, duv + vec2(0.0, dyeTexel.y)).rgb;
            vec3 bc = texture(uDye, duv - vec2(0.0, dyeTexel.y)).rgb;
            float gx = length(rc) - length(lc);
            float gy = length(tc) - length(bc);
            vec3 normal = normalize(vec3(gx, gy, length(dyeTexel)));
            float diffuse = clamp(dot(normal, vec3(0.0, 0.0, 1.0)) + 0.7, 0.7, 1.0);
            vec3 dye = clamp(dyeC * diffuse, vec3(0.0), vec3(1.0));
            vec3 baseClamped = clamp(color, vec3(0.0), vec3(1.0));
            vec3 screened = 1.0 - (1.0 - baseClamped) * (1.0 - dye);
            float dyePeak = max(dye.r, max(dye.g, dye.b));
            float dyeAlpha = clamp(dyePeak * 1.2, 0.0, 0.95) * 0.6;
            color = mix(screened, dye, dyeAlpha);

            float vig = smoothstep(0.25, 1.05, length(uv - vec2(0.5, 0.5)));
            color *= 1.0 - 0.12 * vig;
            outColor = vec4(clamp(color, vec3(0.0), vec3(1.0)), 1.0);
        }
    """.trimIndent()

    val FRAGMENT_CURL = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 dx = vec2(pA.x, 0.0);
            vec2 dy = vec2(0.0, pA.y);
            float l = texture(uTex0, uv - dx).y;
            float r = texture(uTex0, uv + dx).y;
            float t = texture(uTex0, uv + dy).x;
            float b = texture(uTex0, uv - dy).x;
            outColor = vec4(0.5 * ((r - l) - (t - b)), 0.0, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_VORTICITY = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 dx = vec2(pA.x, 0.0);
            vec2 dy = vec2(0.0, pA.y);
            float l = texture(uTex0, uv - dx).y;
            float r = texture(uTex0, uv + dx).y;
            float t = texture(uTex0, uv + dy).x;
            float b = texture(uTex0, uv - dy).x;
            float c = texture(uTex1, uv).x;
            vec2 force = 0.5 * vec2(abs(t) - abs(b), abs(r) - abs(l));
            force /= length(force) + 0.0001;
            force *= c * pC.w;
            force.y *= -1.0;
            vec2 velocity = texture(uTex0, uv).xy;
            velocity += force * pA.z;
            velocity = clamp(velocity, vec2(-1000.0), vec2(1000.0));
            outColor = vec4(velocity, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_DIVERGENCE = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 dx = vec2(pA.x, 0.0);
            vec2 dy = vec2(0.0, pA.y);
            float l = texture(uTex0, uv - dx).x;
            float r = texture(uTex0, uv + dx).x;
            float t = texture(uTex0, uv + dy).y;
            float b = texture(uTex0, uv - dy).y;
            outColor = vec4(0.5 * (r - l + t - b), 0.0, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_CLEAR = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            outColor = vec4(texture(uTex0, uv).x * pA.w, 0.0, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_PRESSURE = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 dx = vec2(pA.x, 0.0);
            vec2 dy = vec2(0.0, pA.y);
            float l = texture(uTex0, uv - dx).x;
            float r = texture(uTex0, uv + dx).x;
            float t = texture(uTex0, uv + dy).x;
            float b = texture(uTex0, uv - dy).x;
            float divergence = texture(uTex1, uv).x;
            outColor = vec4((l + r + b + t - divergence) * 0.25, 0.0, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_GRADIENT = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 dx = vec2(pA.x, 0.0);
            vec2 dy = vec2(0.0, pA.y);
            float l = texture(uTex0, uv - dx).x;
            float r = texture(uTex0, uv + dx).x;
            float t = texture(uTex0, uv + dy).x;
            float b = texture(uTex0, uv - dy).x;
            vec2 velocity = texture(uTex1, uv).xy;
            velocity -= vec2(r - l, t - b);
            outColor = vec4(velocity, 0.0, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_ADVECT = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            float dt = pA.z;
            vec2 velTexel = pB.xy;
            vec2 velocity = texture(uTex0, uv).xy;
            vec2 coord = uv - dt * velocity * velTexel;
            vec3 source = texture(uTex1, coord).rgb;
            float decay = 1.0 / (1.0 + pA.w * dt);
            outColor = vec4(source * decay, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_SPLAT = """
        #version 300 es
        precision highp float;
        uniform sampler2D uTex0; uniform sampler2D uTex1; uniform vec4 pA; uniform vec4 pB; uniform vec4 pC;
        out vec4 outColor;
        void main() {
            vec2 uv = gl_FragCoord.xy * pA.xy;
            vec2 point = uv - pB.xy;
            point.x *= pB.z;
            vec3 splat = exp(-dot(point, point) / max(pB.w, 0.000001)) * pC.xyz;
            vec3 base = texture(uTex0, uv).xyz;
            outColor = vec4(base + splat, 1.0);
        }
    """.trimIndent()

    val FRAGMENT_BLIT = """
        #version 300 es
        precision highp float;
        uniform sampler2D uScene;
        in vec2 vUv;
        out vec4 outColor;
        void main() {
            outColor = texture(uScene, vUv);
        }
    """.trimIndent()
}

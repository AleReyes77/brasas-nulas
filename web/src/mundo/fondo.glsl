// Dos tomas reales y una transición distinta entre cada par de capítulos.
precision highp float;

varying vec2 vUv;
uniform sampler2D tA, tB, tZA, tZB, tFuego, tChispas;
uniform float uProporcionA, uProporcionB, uPantalla;
uniform float uAvance, uTiempo, uVelocidad, uRelieveA, uRelieveB, uHayFuego;
uniform vec2 uRaton;
// x: oscurecer, y: cuánto se tiñe, z: acercamiento, w: chispas
uniform vec4 uTratoA, uTratoB;
uniform vec3 uSombraA, uLuzA, uSombraB, uLuzB;

float azar(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec2 azar2(vec2 p) { return vec2(azar(p), azar(p + 19.7)); }
float ruido(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(azar(i), azar(i + vec2(1, 0)), f.x), mix(azar(i + vec2(0, 1)), azar(i + vec2(1, 1)), f.x), f.y);
}
float nube(vec2 p) { return ruido(p) * 0.55 + ruido(p * 2.1 + 5.2) * 0.29 + ruido(p * 4.3 + 1.7) * 0.16; }
float brillo(vec3 c) { return dot(c, vec3(0.3, 0.59, 0.11)); }
float entra(float x) { x = clamp(x, 0.0, 1.0); return 1.0 - pow(1.0 - x, 3.0); }

vec2 cubre(vec2 uv, float proporcion, float zoom) {
  vec2 s = uPantalla > proporcion ? vec2(1.0, proporcion / uPantalla) : vec2(uPantalla / proporcion, 1.0);
  return (uv - 0.5) * s / zoom + 0.5;
}

vec3 mira(sampler2D t, sampler2D tz, float relieve, vec2 uv, float proporcion, vec4 trato, vec3 sombra, vec3 luz) {
  vec2 u = cubre(uv, proporcion, trato.z);
  float z = relieve > 0.5 ? texture2D(tz, u).r : 0.5;
  u += uRaton * (z - 0.2) * 0.045;
  vec3 c = texture2D(t, u).rgb;
  return mix(c * (1.0 - trato.x), mix(sombra, luz, brillo(c)), trato.y);
}

void main() {
  vec2 uv = vUv;
  // La llama y las chispas llenan la pantalla sin deformarse.
  vec2 llena = cubre(uv, 1.7778, 1.0);
  vec2 p = vec2(uv.x * uPantalla, uv.y);
  vec2 a = uv + (uv - 0.5) * uVelocidad * vec2(0.0, -0.05);
  vec2 b = uv + (uv - 0.5) * uVelocidad * vec2(0.0, -0.05);
  float A = uAvance;
  float m = step(1.0, A);
  vec3 extra = vec3(0.0);

  if (A > 0.0 && A < 1.0) {
#if MODO == 1
    // Fuego: la llama filmada decide por dónde se quema la imagen.
    float llama = brillo(texture2D(tFuego, vec2(llena.x, llena.y * 0.8)).rgb) * uHayFuego;
    float frente = A * 1.75 - 0.35;
    float h = uv.y - llama * 0.42 - nube(p * 3.0 + vec2(0.0, -uTiempo * 0.5)) * 0.3;
    m = smoothstep(0.015, -0.015, h - frente + 0.25);
    float filo = smoothstep(0.16, 0.0, abs(h - frente + 0.25));
    extra = texture2D(tFuego, llena).rgb * uHayFuego * smoothstep(0.55, 0.0, abs(uv.y - frente)) * 1.25;
    extra += vec3(1.0, 0.36, 0.05) * filo * filo * 0.8;
    a.y += filo * 0.03;
#elif MODO == 2
    // Migas: la imagen se desmorona en granos y manda la harina de la toma que llega.
    float grano = ruido(p * 64.0) * 0.6 + ruido(p * 150.0 + 3.0) * 0.4;
    float trozo = nube(p * 3.2) * 0.62 + grano * 0.38;
    float corte = A * 1.35 - 0.16;
    m = smoothstep(corte + 0.012, corte - 0.012, trozo);
    float cae = smoothstep(0.0, 0.2, corte - trozo + 0.2) * (1.0 - m);
    a.y += cae * cae * (0.12 + grano * 0.25);
    extra = uLuzB * 0.35 * smoothstep(0.03, 0.0, abs(trozo - corte));
#elif MODO == 3
    // Rebanadas: cada tira baja o sube con su propio retraso, como un cuchillo que avanza.
    float n = uPantalla > 1.0 ? 9.0 : 5.0;
    float x = uv.x * n + (uv.y - 0.5) * 0.35;
    float tira = floor(x), lado = mod(tira, 2.0) * 2.0 - 1.0;
    float q = entra(A * 1.9 - tira / n * 0.9);
    float y = lado > 0.0 ? 1.0 - uv.y : uv.y;
    m = step(y, q);
    b.y += lado * (1.0 - q) * 0.55;
    a.y -= lado * q * 0.35;
    float borde = min(fract(x), 1.0 - fract(x));
    extra = vec3(-0.22) * smoothstep(0.05, 0.0, borde) * (1.0 - q) + uLuzB * 0.22 * smoothstep(0.03, 0.0, abs(y - q)) * step(q, 0.999);
#elif MODO == 4
    // Aros: la cebolla se abre desde el centro y cada anillo gira en sentido contrario.
    vec2 c = p - vec2(uPantalla * 0.5, 0.5);
    float r = length(c) * (8.0 + nube(c * 2.0) * 0.6), aro = floor(r), lado = mod(aro, 2.0) * 2.0 - 1.0;
    float q = entra(A * 2.3 - aro * 0.105);
    float g = (1.0 - q) * lado * 1.3, s = sin(g), k = cos(g);
    vec2 giro = mat2(k, -s, s, k) * c;
    b = vec2(giro.x / uPantalla, giro.y) + 0.5;
    m = smoothstep(q + 0.02, q - 0.02, fract(r) * 0.98);
    a += normalize(c + 0.0001) * q * 0.05;
    extra = uLuzB * 0.4 * smoothstep(0.09, 0.0, abs(fract(r) - q)) * step(0.001, q) * step(q, 0.999);
#elif MODO == 5
    // Lonjas: tiras onduladas que entran por los dos lados.
    float onda = sin(uv.x * 7.0 + uTiempo * 0.6) * 0.16 + sin(uv.x * 17.0) * 0.05;
    float y = uv.y * 7.0 + onda, tira = floor(y), lado = mod(tira, 2.0) * 2.0 - 1.0;
    float q = entra(A * 1.7 - azar(vec2(tira, 3.0)) * 0.55) * 1.06;
    float x = lado > 0.0 ? uv.x : 1.0 - uv.x;
    float punta = q + (nube(vec2(y * 2.0, 4.0)) - 0.5) * 0.16 * (1.0 - A);
    m = smoothstep(punta + 0.004, punta - 0.004, x);
    b.x -= lado * (1.0 - min(q, 1.0)) * 0.4;
    b.y += sin(uv.x * 11.0 + tira) * 0.02 * (1.0 - A);
    float borde = min(fract(y), 1.0 - fract(y));
    extra = vec3(-0.3) * smoothstep(0.12, 0.0, borde) * (1.0 - A) * m;
#elif MODO == 6
    // Queso: se derrite desde arriba, con gotas gruesas que estiran la toma.
    float gota = ruido(vec2(p.x * 3.1, 1.0)) * 0.55 + pow(ruido(vec2(p.x * 8.3, 7.0)), 3.0) * 0.9;
    float frente = 1.08 - A * 2.1 * (0.45 + gota);
    float d = uv.y - frente + sin(p.x * 26.0) * 0.004;
    m = smoothstep(-0.003, 0.003, d);
    float grueso = exp(-max(d, 0.0) * 16.0);
    b.y += grueso * 0.22;
    b.x += (gota - 0.5) * grueso * 0.09;
    extra = (vec3(1.0, 0.86, 0.5) * smoothstep(0.012, 0.0, abs(d - 0.026)) * 0.55 - vec3(0.32, 0.3, 0.16) * smoothstep(0.018, 0.0, d)) * m;
    extra -= vec3(0.35) * smoothstep(0.05, 0.0, -d) * (1.0 - m) * step(d, 0.0);
#elif MODO == 7
    // Burbujas: lentes de agua que crecen hasta juntarse.
    float lado = 5.0;
    vec2 celda = floor(p * lado);
    float mejor = -1.0;
    vec2 centro = p;
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) {
      vec2 e = celda + vec2(float(i), float(j));
      vec2 o = (e + 0.15 + azar2(e) * 0.7) / lado;
      float radio = max(0.0, A * 1.75 - azar(e + 3.1) * 0.7 - uv.y * 0.25) * 0.42;
      float d = radio - length(p - o);
      if (d > mejor) { mejor = d; centro = o; }
    }
    m = smoothstep(0.0, 0.004, mejor);
    float orilla = exp(-max(mejor, 0.0) * 34.0) * m;
    vec2 fuera = normalize(p - centro + 0.0001);
    b -= fuera * orilla * 0.07;
    extra = vec3(0.75, 0.85, 0.9) * (orilla * 0.35 * max(dot(fuera, vec2(-0.6, 0.8)), 0.0) + smoothstep(0.006, 0.0, abs(mejor)) * 0.4);
#elif MODO == 8
    // Hojas: primero aparece lo más iluminado de la foto, como sol entre la huerta.
    float claro = brillo(texture2D(tB, cubre(uv, uProporcionB, uTratoB.z)).rgb);
    float umbral = (1.0 - claro) * 0.62 + nube(p * 2.2) * 0.3 + uv.x * 0.18;
    float corte = A * 1.3 - 0.1;
    m = smoothstep(corte + 0.05, corte - 0.05, umbral);
    b += (nube(p * 3.0 + 2.0) - 0.5) * 0.08 * (1.0 - A);
    extra = vec3(0.75, 0.95, 0.35) * smoothstep(0.07, 0.0, abs(umbral - corte)) * 0.35;
#else
    m = smoothstep(0.0, 1.0, A);
#endif
  }

  vec3 color;
  if (m <= 0.0) color = mira(tA, tZA, uRelieveA, a, uProporcionA, uTratoA, uSombraA, uLuzA);
  else if (m >= 1.0) color = mira(tB, tZB, uRelieveB, b, uProporcionB, uTratoB, uSombraB, uLuzB);
  else color = mix(mira(tA, tZA, uRelieveA, a, uProporcionA, uTratoA, uSombraA, uLuzA), mira(tB, tZB, uRelieveB, b, uProporcionB, uTratoB, uSombraB, uLuzB), m);

  float chispas = mix(uTratoA.w, uTratoB.w, m);
  if (chispas > 0.01) color += texture2D(tChispas, llena).rgb * chispas;
  gl_FragColor = vec4(color + extra, 1.0);
}

// La foto se curva como lo que es: algo redondo. El mapa de relieve pone el detalle.
uniform sampler2D tRelieve;
uniform float uGrosor, uCurva, uAlto, uTiempo, uBlando;
varying vec2 vUv;
varying vec3 vNormal, vVista;

float altura(vec2 u) {
  float x = (u.x - 0.5) * 2.0;
  return texture2D(tRelieve, u).r * uGrosor + sqrt(max(0.0, 1.0 - x * x * 0.97)) * uCurva;
}

void main() {
  vUv = uv;
  float e = 0.011;
  vec3 p = position;
  p.z += altura(uv);
  // Lo blando se mece por las puntas.
  float punta = (uv.x - 0.5) * 2.0;
  p.y += sin(uTiempo * 1.7 + punta * 2.2) * punta * punta * uBlando;
  float dx = (altura(uv + vec2(e, 0.0)) - altura(uv - vec2(e, 0.0))) / (2.0 * e);
  float dy = (altura(uv + vec2(0.0, e)) - altura(uv - vec2(0.0, e))) / (2.0 * e * uAlto);
  vNormal = normalize(normalMatrix * vec3(-dx, -dy, 1.0));
  vec4 vista = modelViewMatrix * vec4(p, 1.0);
  vVista = vista.xyz;
  gl_Position = projectionMatrix * vista;
}

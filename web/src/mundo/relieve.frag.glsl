precision highp float;
uniform sampler2D tFoto;
uniform vec2 uLuz;
uniform float uOpaco, uBrasa, uApagado;
varying vec2 vUv;
varying vec3 vNormal, vVista;

void main() {
  vec4 foto = texture2D(tFoto, vUv);
  if (foto.a * uOpaco < 0.02) discard;
  vec3 n = normalize(vNormal);
  float clave = max(dot(n, normalize(vec3(uLuz * 1.4, 0.9))), 0.0);
  float brasa = pow(max(dot(n, normalize(vec3(0.15, -1.0, 0.25))), 0.0), 1.6);
  vec3 h = normalize(normalize(vec3(uLuz * 1.4, 0.9)) - normalize(vVista));
  float reflejo = pow(max(dot(n, h), 0.0), 26.0) * 0.16;
  vec3 color = foto.rgb * (0.5 + clave * 0.62);
  color += foto.a * (reflejo * vec3(1.0, 0.92, 0.8) + foto.rgb * vec3(1.0, 0.42, 0.1) * brasa * uBrasa);
  // El color ya viene multiplicado por su transparencia.
  gl_FragColor = vec4(color * (1.0 - uApagado), foto.a) * uOpaco;
}

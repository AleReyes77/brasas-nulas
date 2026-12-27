/** La vuelta filmada: cada cuadro es una foto real, sumada a la escena por su luz. */
import { CustomBlending, LinearFilter, MaxEquation, Mesh, OneFactor, PlaneGeometry, ShaderMaterial, Texture } from "three";

export class Vuelta {
  readonly malla: Mesh<PlaneGeometry, ShaderMaterial>;
  private readonly textura = new Texture();
  private sigue: HTMLElement | null = null;

  constructor() {
    this.textura.minFilter = LinearFilter;
    this.textura.generateMipmaps = false;
    this.malla = new Mesh(new PlaneGeometry(1, 9 / 16), new ShaderMaterial({
      transparent: true, depthTest: false, depthWrite: false,
      // Se queda la luz más alta de las dos: el fondo negro de la toma desaparece.
      blending: CustomBlending, blendEquation: MaxEquation, blendSrc: OneFactor, blendDst: OneFactor,
      uniforms: { tCuadro: { value: this.textura } },
      vertexShader: "varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
      fragmentShader: `uniform sampler2D tCuadro; varying vec2 vUv;
        void main() {
          vec2 d = smoothstep(vec2(0.0), vec2(0.07, 0.1), min(vUv, 1.0 - vUv));
          gl_FragColor = vec4(texture2D(tCuadro, vUv).rgb * d.x * d.y, 1.0);
        }`,
    }));
    this.malla.visible = false;
    this.malla.renderOrder = -5;
  }

  /** La imagen se dibuja donde está este elemento en la página. */
  pega(element: HTMLElement) {
    this.sigue = element;
  }

  cuadro(image: HTMLImageElement) {
    this.textura.image = image;
    this.textura.needsUpdate = true;
  }

  mueve(aspect: number) {
    if (!this.sigue || !this.textura.image) return;
    const box = this.sigue.getBoundingClientRect();
    this.malla.visible = box.bottom > 0 && box.top < innerHeight;
    if (!this.malla.visible) return;
    const vertical = aspect < 1;
    const width = vertical ? 3.1 * aspect : Math.max(2.3 * aspect * 0.62, 2.4);
    this.malla.scale.setScalar(width);
    this.malla.position.set(vertical ? 0 : aspect * 0.31, 1 - ((box.top + box.height / 2) / innerHeight) * 2 + (vertical ? 0.1 : -0.04), 0);
  }
}

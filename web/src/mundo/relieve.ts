/** Una foto recortada que se puede girar: malla con relieve y luz que se mueve. */
import { CustomBlending, LinearFilter, LinearMipmapLinearFilter, Mesh, OneFactor, OneMinusSrcAlphaFactor, PlaneGeometry, ShaderMaterial, Texture, TextureLoader, Vector2 } from "three";
import fragmento from "./relieve.frag.glsl";
import type { Forma } from "./piezas";
import vertices from "./relieve.vert.glsl";

const loader = new TextureLoader();

export class Relieve extends Mesh<PlaneGeometry, ShaderMaterial> {
  readonly lista: Promise<void>;
  /** Alto entre ancho. */
  readonly alto: number;

  constructor(foto: string, relieve: string, alto: number, forma: Forma, luz: { value: Vector2 }, tiempo: { value: number }, detalle = 72) {
    const material = new ShaderMaterial({
      vertexShader: vertices, fragmentShader: fragmento, transparent: true, depthWrite: false, depthTest: false,
      blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor,
      uniforms: {
        tFoto: { value: null as Texture | null }, tRelieve: { value: null as Texture | null },
        uGrosor: { value: forma.grosor }, uCurva: { value: forma.curva }, uBlando: { value: forma.blando ?? 0 }, uBrasa: { value: forma.brasa ?? 0.5 },
        uAlto: { value: alto }, uLuz: luz, uTiempo: tiempo, uOpaco: { value: 1 }, uApagado: { value: 0 },
      },
    });
    super(new PlaneGeometry(1, alto, detalle, Math.max(8, Math.round(detalle * alto * 0.8))), material);
    this.alto = alto;
    this.visible = false;
    const load = async (url: string, name: "tFoto" | "tRelieve") => {
      const texture = await loader.loadAsync(url);
      texture.premultiplyAlpha = name === "tFoto";
      texture.anisotropy = 4;
      texture.minFilter = name === "tFoto" ? LinearMipmapLinearFilter : LinearFilter;
      texture.generateMipmaps = name === "tFoto";
      material.uniforms[name]!.value = texture;
    };
    this.lista = Promise.all([load(foto, "tFoto"), load(relieve, "tRelieve")]).then(() => undefined);
  }

  set opaco(value: number) { this.material.uniforms.uOpaco!.value = value; }
  set apagado(value: number) { this.material.uniforms.uApagado!.value = value; }
}

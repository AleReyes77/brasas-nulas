/** El fondo de toda la página: un solo plano con las tomas reales de cada capítulo. */
import { LinearFilter, Mesh, PlaneGeometry, ShaderMaterial, Texture, TextureLoader, Vector2, Vector3, Vector4, VideoTexture } from "three";
import { $ } from "../base/dom";
import fragmento from "./fondo.glsl";

const [CORTE, FUEGO, MIGAS, REBANADAS, AROS, LONJAS, QUESO, BURBUJAS, HOJAS] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

interface Trato {
  /** Cómo se llega a este capítulo. */
  modo: number;
  oscuro?: number;
  /** Tinta de dos colores, de la sombra a la luz, y cuánto se nota. */
  tinta?: [string, string, number];
  zoom?: number;
  chispas?: number;
  /** El texto de este capítulo es oscuro. */
  claro?: boolean;
  relieve?: boolean;
}

export const TRATOS: Record<string, Trato> = {
  portada: { modo: CORTE, oscuro: 0.34, chispas: 0.35 },
  anatomia: { modo: FUEGO, tinta: ["#111111", "#111111", 1], chispas: 0.28 },
  casa: { modo: MIGAS, tinta: ["#c9a066", "#fff3da", 0.86], claro: true, zoom: 1.1 },
  experiencias: { modo: REBANADAS, oscuro: 0.62, tinta: ["#0c1406", "#5d7a35", 0.35], relieve: true, zoom: 1.12 },
  opiniones: { modo: AROS, tinta: ["#1c0512", "#93306a", 0.9], zoom: 1.15 },
  carta: { modo: LONJAS, oscuro: 0.74, tinta: ["#190805", "#8a3a22", 0.5], zoom: 1.05 },
  temporada: { modo: QUESO, tinta: ["#cf7f08", "#ffcf5c", 0.88], claro: true, zoom: 1.1 },
  hamburguesas: { modo: FUEGO, oscuro: 0.72, chispas: 0.9, tinta: ["#0c0705", "#5e2a12", 0.4] },
  galeria: { modo: BURBUJAS, oscuro: 0.4, tinta: ["#100403", "#d0452a", 0.35] },
  ubicacion: { modo: HOJAS, oscuro: 0.6, tinta: ["#0d1a05", "#6c9a34", 0.45], relieve: true, zoom: 1.12 },
  reservas: { modo: FUEGO, oscuro: 0.72, tinta: ["#130a06", "#7a3a18", 0.45], chispas: 0.45 },
};

const loader = new TextureLoader();
const hex = (value: string) => {
  const n = Number.parseInt(value.slice(1), 16);
  // En el mismo espacio que la foto: el sombreador trabaja con los colores tal como se ven.
  return new Vector3((n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255);
};
const vacia = (): Texture => {
  const texture = new Texture();
  texture.minFilter = LinearFilter;
  return texture;
};

function video(url: string) {
  const element = document.createElement("video");
  Object.assign(element, { src: url, muted: true, loop: true, playsInline: true, preload: "auto" });
  return element;
}

/** Una toma: primero la foto y, cuando se puede, el video. */
class Toma {
  textura: Texture = vacia();
  relieve: Texture | null = null;
  proporcion = 16 / 9;
  readonly trato: Trato;
  readonly sombra: Vector3;
  readonly luz: Vector3;
  private element: HTMLVideoElement | null = null;
  private pedida = false;
  private activa = false;

  constructor(readonly id: string, private readonly source: HTMLElement | null) {
    this.trato = TRATOS[id] ?? { modo: CORTE };
    this.sombra = hex(this.trato.tinta?.[0] ?? "#000000");
    this.luz = hex(this.trato.tinta?.[1] ?? "#ffffff");
  }

  /** Empieza a cargar. Se puede llamar muchas veces. */
  async prepara() {
    if (this.pedida || !this.source) return;
    this.pedida = true;
    const image = $<HTMLImageElement>("img", this.source);
    if (image) {
      image.loading = "eager";
      await image.decode().catch(() => undefined);
      // Con srcset, la imagen de la página dice un tamaño que no es el del archivo.
      const photo = new Image();
      photo.src = image.currentSrc || image.src;
      await photo.decode().catch(() => undefined);
      if (photo.naturalWidth && !(this.textura instanceof VideoTexture)) {
        const texture = new Texture(photo);
        texture.minFilter = LinearFilter;
        texture.generateMipmaps = false;
        texture.needsUpdate = true;
        this.textura = texture;
        this.proporcion = photo.naturalWidth / photo.naturalHeight;
      }
    }
    if (this.trato.relieve) loader.load(`/static/fondos/${this.id}-z.webp`, (texture) => { this.relieve = texture; });
    const slot = $<HTMLVideoElement>("video", this.source);
    if (!slot) return;
    const vertical = innerHeight > innerWidth && slot.dataset.videoVertical;
    this.element = video(`${vertical || slot.dataset.video}.mp4`);
    this.element.addEventListener("loadeddata", () => {
      const element = this.element!;
      this.textura = new VideoTexture(element);
      this.textura.generateMipmaps = false;
      this.proporcion = element.videoWidth / element.videoHeight;
    }, { once: true });
    if (this.activa) void this.element.play().catch(() => undefined);
  }

  anda(on: boolean) {
    if (on === this.activa) return;
    this.activa = on;
    if (on) void this.element?.play().catch(() => undefined);
    else this.element?.pause();
  }
}

export class Fondo {
  readonly malla: Mesh<PlaneGeometry, ShaderMaterial>;
  private readonly tomas: Toma[];
  private readonly materiales = new Map<number, ShaderMaterial>();
  private readonly fuego = video("/static/video/fuego.mp4");
  private readonly chispas = video("/static/video/chispas.mp4");
  private readonly uniforms = {
    tA: { value: vacia() }, tB: { value: vacia() }, tZA: { value: vacia() }, tZB: { value: vacia() },
    tFuego: { value: vacia() }, tChispas: { value: vacia() },
    uProporcionA: { value: 1 }, uProporcionB: { value: 1 }, uPantalla: { value: 1 },
    uAvance: { value: 0 }, uTiempo: { value: 0 }, uVelocidad: { value: 0 }, uRelieveA: { value: 0 }, uRelieveB: { value: 0 }, uHayFuego: { value: 0 },
    uRaton: { value: new Vector2() }, uTratoA: { value: new Vector4() }, uTratoB: { value: new Vector4() },
    uSombraA: { value: new Vector3() }, uLuzA: { value: new Vector3() }, uSombraB: { value: new Vector3() }, uLuzB: { value: new Vector3() },
  };
  private par = -1;
  private parado = false;

  constructor(sections: HTMLElement[]) {
    this.tomas = sections.map((section) => new Toma(section.dataset.capitulo!, $(":scope > .fondo", section)));
    this.malla = new Mesh(new PlaneGeometry(2, 2), this.material(CORTE));
    this.malla.frustumCulled = false;
    this.malla.renderOrder = -10;
    // La textura se crea cuando el video ya sabe su tamaño.
    this.fuego.addEventListener("loadeddata", () => { this.uniforms.tFuego.value = new VideoTexture(this.fuego); }, { once: true });
    this.chispas.addEventListener("loadeddata", () => { this.uniforms.tChispas.value = new VideoTexture(this.chispas); }, { once: true });
    this.fuego.addEventListener("playing", () => { this.uniforms.uHayFuego.value = 1; }, { once: true });
  }

  /** Un programa por transición: cada tarjeta gráfica ejecuta solo lo que se ve. */
  private material(modo: number) {
    let material = this.materiales.get(modo);
    if (!material) {
      material = new ShaderMaterial({
        defines: { MODO: modo }, uniforms: this.uniforms, depthTest: false, depthWrite: false, fragmentShader: fragmento,
        vertexShader: "varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 1.0, 1.0); }",
      });
      this.materiales.set(modo, material);
    }
    return material;
  }

  get programas() {
    return Object.values(TRATOS).map(({ modo }) => this.material(modo));
  }

  primera() {
    return this.tomas[0]!.prepara();
  }

  mide(aspect: number) {
    this.uniforms.uPantalla.value = aspect;
  }

  /** `donde` es el capítulo con decimales: 2,4 es ir del segundo al tercero. */
  pinta(donde: number, time: number, speed: number, mouse: Vector2) {
    const from = Math.min(Math.floor(donde), this.tomas.length - 1);
    const to = Math.min(from + 1, this.tomas.length - 1);
    const avance = from === to ? 0 : donde - from;
    const [a, b] = [this.tomas[from]!, this.tomas[to]!];
    const u = this.uniforms;
    if (from !== this.par) {
      this.par = from;
      this.malla.material = this.material(b.trato.modo);
      for (const [index, toma] of this.tomas.entries()) if (Math.abs(index - from) <= 2) void toma.prepara();
    }
    this.tomas.forEach((toma, index) => toma.anda(!this.parado && (index === from || (index === to && avance > 0))));
    this.viste(a, "A");
    this.viste(b, "B");
    const arde = !this.parado && b.trato.modo === FUEGO && avance > 0;
    if (arde === this.fuego.paused) void (arde ? this.fuego.play().catch(() => undefined) : this.fuego.pause());
    const vuelan = !this.parado && Math.max(a.trato.chispas ?? 0, avance > 0 ? b.trato.chispas ?? 0 : 0) > 0;
    if (vuelan === this.chispas.paused) void (vuelan ? this.chispas.play().catch(() => undefined) : this.chispas.pause());
    u.uAvance.value = avance;
    u.uTiempo.value = time;
    u.uVelocidad.value = speed;
    u.uRaton.value.copy(mouse);
  }

  private viste(toma: Toma, side: "A" | "B") {
    const u = this.uniforms;
    const { oscuro = 0, tinta, zoom = 1.04, chispas = 0 } = toma.trato;
    u[`t${side}`].value = toma.textura;
    u[`uProporcion${side}`].value = toma.proporcion;
    u[`uRelieve${side}`].value = toma.relieve ? 1 : 0;
    if (toma.relieve) u[`tZ${side}`].value = toma.relieve;
    u[`uTrato${side}`].value.set(oscuro, tinta?.[2] ?? 0, zoom, chispas * (u.uPantalla.value < 1 ? 0.55 : 1));
    u[`uSombra${side}`].value = toma.sombra;
    u[`uLuz${side}`].value = toma.luz;
  }

  para(stop: boolean) {
    this.parado = stop;
  }
}

/** La escena fija detrás de la página. Todo lo demás le dice dónde va el recorrido. */
import { PerspectiveCamera, Scene, SRGBColorSpace, Vector2, WebGLRenderer } from "three";
import { $$, acerca, limita, tactil } from "../base/dom";
import { gsap, ScrollTrigger, velocidad } from "../base/movimiento";
import { Capas } from "./capas";
import { Escaneos } from "./escaneos";
import { Fondo, TRATOS } from "./fondo";
import { Platos } from "./platos";
import { Vuelta } from "./vuelta";

const FOV = 30;

export class Mundo {
  readonly luz = { value: new Vector2(-0.4, 0.7) };
  readonly tiempo = { value: 0 };
  readonly raton = new Vector2();
  /** Avance de cada capítulo: 0 cuando asoma por abajo, 1 cuando se fue por arriba. */
  readonly avance: Record<string, number> = {};
  readonly fondo: Fondo;
  readonly capas = new Capas(this.luz, this.tiempo);
  readonly platos: Platos;
  readonly vuelta = new Vuelta();
  /** El final: cuánto está armada y cuánto se fue. */
  readonly armado = { t: 0, salida: 0 };
  private golpe = 0;
  private readonly escaneos = new Escaneos();
  private readonly renderer: WebGLRenderer;
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(FOV, 1, 0.1, 20);
  private readonly objetivo = new Vector2();
  private readonly entradas: number[];
  private vertical = false;
  private pausa = false;
  private calidad: number;
  private readonly tope: number;
  private lentos = 0;
  private rapidos = 0;
  private velocidad = 0;

  constructor(private readonly canvas: HTMLCanvasElement) {
    this.renderer = new WebGLRenderer({ canvas, antialias: false, alpha: false, powerPreference: "high-performance", stencil: false });
    this.renderer.outputColorSpace = SRGBColorSpace;
    this.tope = Math.min(devicePixelRatio, tactil ? 1.5 : 1.25);
    this.calidad = Math.min(this.tope, 1);
    const sections = $$("[data-capitulo]");
    this.entradas = sections.map(() => 0);
    this.fondo = new Fondo(sections);
    this.platos = new Platos($$("[data-plato]").map((plate) => plate.dataset.imagen!), this.luz, this.tiempo);
    // Altura visible en z = 0: dos unidades, de −1 a 1.
    this.camera.position.z = 1 / Math.tan((FOV * Math.PI) / 360);
    this.scene.add(this.fondo.malla, this.escaneos.grupo, this.vuelta.malla, this.capas.grupo, this.platos.grupo);
    this.mide();
    addEventListener("resize", () => this.mide());
    addEventListener("pointermove", (event) => {
      if (event.pointerType !== "touch") this.objetivo.set((event.clientX / innerWidth) * 2 - 1, 1 - (event.clientY / innerHeight) * 2);
    }, { passive: true });

    sections.forEach((section, index) => {
      const id = section.dataset.capitulo!;
      this.avance[id] = 0;
      ScrollTrigger.create({ trigger: section, start: "top bottom", end: "bottom top", onUpdate: ({ progress }) => { this.avance[id] = progress; }, onRefresh: ({ progress }) => { this.avance[id] = progress; } });
      if (index) ScrollTrigger.create({ trigger: section, start: "top bottom", end: "top 4%", onUpdate: ({ progress }) => { this.entradas[index] = progress; }, onRefresh: ({ progress }) => { this.entradas[index] = progress; } });
    });
  }

  /** Lo mínimo para levantar el telón. */
  async primera(onStep: () => void) {
    const steps = [this.fondo.primera(), ...this.capas.todas.map((capa) => capa.malla.lista)].map((step) => step.then(onStep, onStep));
    await Promise.all(steps);
    this.compila();
  }

  /** Prepara los programas por adelantado: nada se traba a mitad de una transición. */
  private compila() {
    const { malla } = this.fondo;
    const current = malla.material;
    for (const material of new Set(this.fondo.programas)) {
      malla.material = material;
      this.renderer.compile(this.scene, this.camera);
    }
    malla.material = current;
  }

  empieza() {
    this.canvas.addEventListener("webglcontextlost", (event) => { event.preventDefault(); document.documentElement.classList.remove("con-mundo"); });
    this.canvas.addEventListener("webglcontextrestored", () => document.documentElement.classList.add("con-mundo"));
    document.documentElement.classList.add("con-mundo");
    gsap.ticker.add((_, ms) => this.cuadro(Math.min(ms, 60) / 1000, ms));
  }

  get donde() {
    let last = 0;
    this.entradas.forEach((value, index) => { if (value > 0) last = index - 1 + value; });
    return Math.max(0, last);
  }

  /** Capítulo que manda ahora, para el color de la barra. */
  get tono() {
    const id = Object.keys(this.avance)[Math.round(this.donde)] ?? "portada";
    return { id, claro: Boolean(TRATOS[id]?.claro) };
  }

  detiene(stop: boolean) {
    this.pausa = stop;
    this.fondo.para(stop);
  }

  sacude(strength = 1) {
    this.golpe = strength;
  }

  private mide() {
    this.vertical = innerHeight > innerWidth;
    this.camera.aspect = innerWidth / innerHeight;
    this.camera.updateProjectionMatrix();
    this.renderer.setPixelRatio(this.calidad);
    this.renderer.setSize(innerWidth, innerHeight, false);
    this.fondo.mide(this.camera.aspect);
  }

  private cuadro(dt: number, ms: number) {
    if (document.hidden) return;
    const step = this.pausa ? 0 : dt;
    this.tiempo.value += step;
    this.raton.set(acerca(this.raton.x, this.objetivo.x, 4, dt), acerca(this.raton.y, this.objetivo.y, 4, dt));
    this.luz.value.set(this.raton.x * 0.9 - 0.25, this.raton.y * 0.5 + 0.6);
    this.velocidad = acerca(this.velocidad, velocidad(), 8, dt);
    const [time, aspect] = [this.tiempo.value, this.camera.aspect];
    this.fondo.pinta(this.donde, time, this.velocidad, this.raton);
    this.capas.arma(this.armado.t, this.armado.salida, this.vertical, aspect);
    this.capas.coreografia(this.avance, this.vertical, aspect);
    this.capas.mueve(time, dt, this.raton, this.velocidad);
    this.escaneos.mueve(this.avance, time, dt, this.raton, this.velocidad, this.vertical, aspect);
    this.platos.mueve(time, dt, this.raton, this.velocidad, this.vertical, aspect);
    this.vuelta.mueve(aspect);
    // Un golpe contra el hierro sacude la cámara.
    this.golpe = acerca(this.golpe, 0, 9, dt);
    this.camera.position.y = Math.sin(time * 70) * this.golpe * 0.02;
    this.renderer.render(this.scene, this.camera);
    this.adapta(ms);
  }

  /** Baja la resolución si los cuadros llegan tarde y la sube si sobra tiempo. */
  private adapta(ms: number) {
    if (ms > 250) return;
    this.lentos = limita(this.lentos + (ms > 21 ? 1 : -0.5), 0, 40);
    this.rapidos = limita(this.rapidos + (ms < 17.5 ? 1 : -4), 0, 400);
    const next = this.lentos >= 40 ? Math.max(0.55, this.calidad * 0.85) : this.rapidos >= 400 ? Math.min(this.tope, this.calidad * 1.12) : this.calidad;
    if (this.lentos >= 40 || this.rapidos >= 400) this.lentos = this.rapidos = 0;
    if (Math.abs(next - this.calidad) < 0.01) return;
    this.calidad = next;
    this.renderer.setPixelRatio(next);
    this.renderer.setSize(innerWidth, innerHeight, false);
  }
}

export function puedeMundo() {
  try {
    const context = document.createElement("canvas").getContext("webgl2");
    context?.getExtension("WEBGL_lose_context")?.loseContext();
    return Boolean(context);
  } catch {
    return false;
  }
}

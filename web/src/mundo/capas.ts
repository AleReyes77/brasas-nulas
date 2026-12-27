/** Las nueve capas: actrices del recorrido. Cada una sale en su capítulo y al final se juntan. */
import { Group, type Vector2 } from "three";
import { acerca, limita, mezcla, suave } from "../base/dom";
import { NOMBRES, ORDEN, PIEZAS, type Capa } from "./piezas";
import { Relieve } from "./relieve";

export interface Pose { x: number; y: number; s: number; rx: number; ry: number; rz: number; a: number }
const FUERA: Pose = { x: 0, y: -2.2, s: 0.8, rx: 0, ry: 0, rz: 0, a: 0 };

class Actriz {
  readonly malla: Relieve;
  readonly ahora: Pose = { ...FUERA };
  meta: Pose = { ...FUERA };
  rapidez = 5;
  /** Aplastamiento al caer: −1 a 1. */
  golpe = 0;
  readonly fase = Math.random() * 6;

  constructor(readonly nombre: Capa, luz: { value: Vector2 }, tiempo: { value: number }) {
    const pieza = PIEZAS[nombre];
    this.malla = new Relieve(`/static/capas/${nombre}.webp`, `/static/capas/${nombre}-z.webp`, pieza.alto, pieza.forma, luz, tiempo);
    this.malla.renderOrder = ORDEN.indexOf(nombre);
  }

  /** Ponerla en un sitio sin que viaje hasta él. */
  salta(pose: Pose) {
    Object.assign(this.ahora, pose);
    this.meta = pose;
  }

  mueve(time: number, dt: number, mouse: Vector2, speed: number, alive: number) {
    const [now, to] = [this.ahora, this.meta];
    for (const key of Object.keys(now) as (keyof Pose)[]) now[key] = acerca(now[key], to[key], this.rapidez, dt);
    this.golpe = acerca(this.golpe, 0, 7, dt);
    const { malla } = this;
    malla.visible = now.a > 0.01 && Math.abs(now.y) < 2.1;
    if (!malla.visible) return;
    const sway = alive * Math.min(1, now.s);
    malla.position.set(now.x, now.y + Math.sin(time * 0.9 + this.fase) * 0.022 * sway, 0);
    malla.rotation.set(now.rx - mouse.y * 0.16 * alive - speed * 0.5 * alive, now.ry + mouse.x * 0.32 * alive + Math.sin(time * 0.5 + this.fase) * 0.1 * alive, now.rz + Math.sin(time * 0.7 + this.fase * 2) * 0.03 * alive);
    malla.scale.set(now.s * (1 + this.golpe * 0.16), now.s * (1 - this.golpe * 0.42), now.s);
    malla.opaco = now.a;
  }
}

type Paso = [en: number, pose: Partial<Pose>];

/** Recorrido de cada capa dentro de su capítulo, de 0 (asoma) a 1 (se fue). */
const RECORRIDOS: Partial<Record<Capa, { capitulo: string; ancho: Paso[]; alto: Paso[] }>> = {
  pan: {
    capitulo: "casa",
    ancho: [[0, { x: 0, y: 0.1, s: 4.6, a: 1 }], [0.14, { x: -0.62, y: -0.12, s: 1.5, ry: 0.5, rz: -0.08 }], [0.34, { x: 0.72, y: 0.3, s: 1.1, ry: -0.6, rz: 0.14 }], [0.5, { x: 1.6, y: 0.9, s: 0.8, rz: 0.8, a: 1 }]],
    alto: [[0, { x: 0, y: 0.1, s: 3, a: 1 }], [0.14, { x: 0, y: 0.52, s: 0.86, ry: 0.4 }], [0.34, { x: 0.2, y: 0.7, s: 0.6, ry: -0.5 }], [0.5, { x: 0.9, y: 1.4, s: 0.5, a: 1 }]],
  },
  pepinillo: {
    capitulo: "experiencias",
    ancho: [[0, { x: 1.6, y: -1.1, s: 1.6, rz: 0.5, a: 1 }], [0.2, { x: 0.5, y: 0.3, s: 1.9, rz: 0.12, ry: -0.5 }], [0.55, { x: -0.2, y: 0.78, s: 1.4, rz: -0.06, ry: 0.4 }], [0.85, { x: -0.9, y: 0.72, s: 1.2, rz: 0.1 }], [1, { x: -2.4, y: 1.4, s: 1, rz: 0.9, a: 1 }]],
    alto: [[0, { x: 0.8, y: -1.1, s: 0.9, a: 1 }], [0.2, { x: 0.1, y: 0.46, s: 0.95, rz: 0.1 }], [0.6, { x: 0, y: 0.8, s: 0.8, rz: -0.08 }], [1, { x: -1.2, y: 1.4, s: 0.7, a: 1 }]],
  },
  tocino: {
    capitulo: "carta",
    ancho: [[0, { x: 1.9, y: 0.2, s: 2, rz: -0.4, a: 1 }], [0.16, { x: 0.74, y: -0.3, s: 1.7, rz: -0.12, ry: -0.5 }], [0.26, { x: 0.8, y: 0.1, s: 1.6, rz: 0.08, ry: -0.2 }], [0.42, { x: 2.6, y: 1.1, s: 1.4, rz: 0.7, a: 1 }]],
    alto: [[0, { x: 0.9, y: 0.2, s: 1.1, a: 1 }], [0.2, { x: 0.16, y: 0.62, s: 0.95, rz: -0.1 }], [0.4, { x: 0.4, y: 1.4, s: 0.8, a: 1 }]],
  },
  queso: {
    capitulo: "temporada",
    ancho: [[0, { x: 0.3, y: 1.7, s: 1.5, rz: 0.3, a: 1 }], [0.4, { x: 0.62, y: 0.44, s: 1.25, rz: -0.08, ry: -0.35 }], [0.66, { x: 0.5, y: 0.5, s: 1.35, rz: 0.06, ry: 0.3 }], [1, { x: 0.2, y: -1.8, s: 1.7, rz: -0.3, a: 1 }]],
    alto: [[0, { x: 0.1, y: 1.6, s: 0.8, a: 1 }], [0.4, { x: 0.1, y: 0.68, s: 0.72 }], [0.66, { x: 0, y: 0.72, s: 0.78 }], [1, { x: 0, y: -1.8, s: 1, a: 1 }]],
  },
  tomate: {
    capitulo: "galeria",
    ancho: [[0, { x: -1.7, y: -1.2, s: 1.4, rz: -0.8, a: 1 }], [0.3, { x: -0.95, y: 0.52, s: 0.95, rz: 0.12, ry: 0.5 }], [0.72, { x: -1.05, y: 0.56, s: 0.85, rz: -0.1, ry: 0.2 }], [1, { x: -2.2, y: 1.4, s: 1, rz: 1, a: 1 }]],
    alto: [[0, { x: -0.8, y: -1.2, s: 0.8, a: 1 }], [0.3, { x: 0.1, y: 0.62, s: 0.56 }], [0.72, { x: 0.05, y: 0.66, s: 0.5 }], [1, { x: -1, y: 1.4, s: 0.6, a: 1 }]],
  },
  lechuga: {
    capitulo: "ubicacion",
    ancho: [[0, { x: -1.6, y: -1.4, s: 2, rz: 0.6, a: 1 }], [0.3, { x: -0.8, y: 0.32, s: 1.45, rz: 0.1, ry: 0.4 }], [0.62, { x: 1.35, y: 0.7, s: 1.1, rz: -0.3, ry: -0.5 }], [1, { x: 2.4, y: 1.4, s: 1.1, rz: -0.9, a: 1 }]],
    alto: [[0, { x: -0.8, y: -1.4, s: 1.1, a: 1 }], [0.3, { x: 0, y: 0.5, s: 0.85 }], [0.6, { x: 0.7, y: 1.3, s: 0.7 }], [1, { x: 1, y: 1.9, s: 0.6, a: 1 }]],
  },
};

const QUIETA: Pose = { x: 0, y: 0, s: 1, rx: 0, ry: 0, rz: 0, a: 1 };

const entre = (a: Pose, b: Pose, amount: number) =>
  Object.fromEntries((Object.keys(QUIETA) as (keyof Pose)[]).map((key) => [key, mezcla(a[key], b[key], amount)])) as unknown as Pose;

function enCamino(steps: Paso[], t: number): Pose {
  const next = steps.findIndex(([at]) => at > t);
  const [from, to] = next === 0 ? [steps[0]!, steps[0]!] : next < 0 ? [steps.at(-1)!, steps.at(-1)!] : [steps[next - 1]!, steps[next]!];
  const amount = from === to ? 0 : suave(from[0], to[0], t);
  return entre({ ...QUIETA, ...from[1] }, { ...QUIETA, ...to[1] }, amount);
}

export class Capas {
  readonly grupo = new Group();
  readonly todas: Actriz[];
  private armado = 0;
  private salida = 0;
  private fiesta = 0;
  /** El pan que sale de las manos hacia la cámara: desde dónde y cuánto lleva. */
  entrega: { desde: Pose; t: number } | null = null;
  /** Se llama cuando una capa cae en su sitio. */
  alCaer: (capa: Capa) => void = () => undefined;

  constructor(luz: { value: Vector2 }, tiempo: { value: number }) {
    this.todas = NOMBRES.map((name) => new Actriz(name, luz, tiempo));
    this.grupo.add(...this.todas.map((actriz) => actriz.malla));
  }

  get listas() {
    return Promise.all(this.todas.map((actriz) => actriz.malla.lista));
  }

  /** Avance de cada capítulo, de 0 a 1. */
  coreografia(avance: Record<string, number>, vertical: boolean, aspect: number) {
    if (this.armado > 0) return;
    for (const actriz of this.todas) {
      const camino = RECORRIDOS[actriz.nombre];
      const t = camino ? avance[camino.capitulo] ?? 0 : 0;
      if (actriz.nombre === "pan" && t <= 0 && this.entrega && this.entrega.t > 0) {
        const to = enCamino((vertical ? camino!.alto : camino!.ancho), 0);
        const pose = entre(this.entrega.desde, to, Math.pow(this.entrega.t, 2.2));
        if (actriz.ahora.a < 0.02) actriz.salta({ ...pose });
        actriz.rapidez = 18;
        actriz.meta = pose;
        continue;
      }
      if (!camino || t <= 0 || t >= 1) {
        actriz.meta = { ...actriz.meta, a: 0 };
        if (actriz.ahora.a < 0.02) actriz.salta(FUERA);
        continue;
      }
      const pose = enCamino(vertical ? camino.alto : camino.ancho, t);
      // Las posiciones se pensaron para 16:9.
      if (!vertical) pose.x *= aspect / 1.78;
      if (actriz.ahora.a < 0.02) actriz.salta({ ...pose });
      actriz.rapidez = 6;
      actriz.meta = pose;
    }
  }

  /** El final: caen una por una. `t` va de 0 a 1 y `salida` la lleva hacia arriba. */
  arma(t: number, salida: number, vertical: boolean, aspect: number) {
    const [x, y, size] = vertical ? [0, 0.02, Math.min(1.05, aspect * 1.75)] : [-0.02 * aspect, -0.06, 1.12];
    this.salida = salida;
    const before = this.armado;
    this.armado = t;
    if (t <= 0 && before <= 0) return;
    ORDEN.forEach((name, index) => {
      const actriz = this.todas[NOMBRES.indexOf(name)]!;
      const pieza = PIEZAS[name];
      const starts = 0.04 + index * 0.092;
      const lands = starts + 0.12;
      const fall = suave(starts, lands, t);
      const side = index % 2 ? 1 : -1;
      const open = 1 - suave(0.86, 1, t);
      actriz.rapidez = 16;
      actriz.meta = {
        x: x + (1 - fall) * side * 0.5, y: mezcla(1.7, y + pieza.y * size * (1 + open * 0.22), fall) + salida * 2.2,
        s: pieza.ancho * size, rx: (1 - fall) * 0.5, ry: (1 - fall) * side * 1.1, rz: (1 - fall) * side * 0.5, a: t > 0.001 ? 1 : 0,
      };
      if (before === 0) actriz.salta({ ...actriz.meta });
      if (before < lands && t >= lands && t - before < 0.2) {
        actriz.golpe = 0.9;
        for (const under of ORDEN.slice(0, index)) this.todas[NOMBRES.indexOf(under)]!.golpe = 0.35;
        this.alCaer(name);
      }
    });
  }

  /** La reserva quedó hecha: la hamburguesa lo celebra. */
  celebra() {
    this.fiesta = 1;
  }

  mueve(time: number, dt: number, mouse: Vector2, speed: number) {
    this.fiesta = acerca(this.fiesta, 0, 1.2, dt);
    // Armada se mueve entera; suelta, cada capa por su cuenta.
    const together = suave(0.8, 0.95, this.armado);
    for (const actriz of this.todas) actriz.mueve(time, dt, mouse, speed, 1 - together);
    this.grupo.rotation.y = together * (mouse.x * 0.34 + Math.sin(time * 0.45) * 0.16) + this.fiesta * Math.sin(time * 9) * 0.3;
    this.grupo.position.y = this.fiesta * Math.abs(Math.sin(time * 7)) * 0.16;
    this.grupo.visible = limita(this.salida) < 1;
  }
}

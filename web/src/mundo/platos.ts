/** Las hamburguesas de la carta, recortadas de su foto y con relieve. */
import { Group, type Vector2 } from "three";
import { acerca, limita, suave } from "../base/dom";
import { Relieve } from "./relieve";

/** Alto entre ancho de cada recorte; si la casa agrega otra, se usa su foto normal. */
const ALTOS: Record<string, number> = {
  "la-nueve": 902 / 1100, "doble-costra": 800 / 1100, "tocino-y-mermelada": 952 / 1100, "cheddar-viejo": 794 / 1100, "la-huerta": 854 / 1100, "cebolla-lenta": 928 / 1100,
};
export const tieneRelieve = (image: string) => image in ALTOS;

export const plato = (image: string, luz: { value: Vector2 }, tiempo: { value: number }) =>
  new Relieve(`/static/platos/${image}.webp`, `/static/platos/${image}-z.webp`, ALTOS[image]!, { grosor: 0.2, curva: 0.3, brasa: 0.55 }, luz, tiempo, 110);

export class Platos {
  readonly grupo = new Group();
  private mallas: (Relieve | null)[] = [];
  private actual = 0;
  /** Hacia cuál se va, con decimales. */
  foco = 0;
  /** Giro que da quien arrastra. */
  giro = 0;
  /** Qué tanto se ve el mostrador: 0 a 1, y 2 cuando ya pasó. */
  presencia = 0;

  constructor(private readonly images: string[], private readonly luz: { value: Vector2 }, private readonly tiempo: { value: number }) {}

  prepara() {
    if (this.mallas.length) return;
    this.mallas = this.images.map((image) => (tieneRelieve(image) ? plato(image, this.luz, this.tiempo) : null));
    this.mallas.forEach((malla, index) => {
      if (!malla) return;
      malla.renderOrder = 10 + index;
      malla.userData.lista = false;
      void malla.lista.then(() => { malla.userData.lista = true; });
      this.grupo.add(malla);
    });
  }

  mueve(time: number, dt: number, mouse: Vector2, speed: number, vertical: boolean, aspect: number) {
    this.grupo.visible = this.presencia > 0.01 && this.presencia < 1.99;
    if (!this.grupo.visible) return;
    this.actual = acerca(this.actual, this.foco, 7, dt);
    this.giro = acerca(this.giro, 0, 2.2, dt);
    const [cx, cy, size, gap] = vertical ? [0, 0.32, Math.min(0.98, aspect * 1.72), aspect * 2.1] : [-0.34 * aspect, -0.02, 1.36, 1.55];
    // Entra desde abajo y sale por arriba con el resto de la página.
    const lift = this.presencia < 1 ? (this.presencia - 1) * 1.7 : (this.presencia - 1) * 2;
    this.mallas.forEach((malla, index) => {
      if (!malla) return;
      const d = index - this.actual, far = Math.abs(d);
      malla.visible = far < 0.96 && Boolean(malla.userData.lista);
      if (!malla.visible) return;
      const near = 1 - limita(far);
      malla.position.set(cx + d * gap, cy + lift + near * Math.sin(time * 0.8) * 0.02 - limita(far) * 0.1, -limita(far) * 0.9);
      malla.rotation.set(-mouse.y * 0.12 * near - speed * 0.25, near * (this.giro + mouse.x * 0.34 + Math.sin(time * 0.55) * 0.14) - d * 0.9, d * 0.12);
      malla.scale.setScalar(size * (0.62 + near * 0.38));
      malla.apagado = limita(far) * 0.6;
      malla.opaco = 1 - suave(0.5, 0.95, far);
    });
  }
}

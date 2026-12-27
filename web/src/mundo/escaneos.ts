/** Pan y cebolla escaneados de verdad (Poly Haven): se ven por todos lados. */
import { AmbientLight, DirectionalLight, Group, type Material, Mesh, MeshStandardMaterial, type Vector2 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { acerca, suave } from "../base/dom";

export class Escaneos {
  readonly grupo = new Group();
  private readonly clave = new DirectionalLight("#fff0d8", 4.2);
  private readonly brasa = new DirectionalLight("#ff7a2e", 1.5);
  private readonly panes = new Group();
  private readonly cebolla = new Group();
  private pedidos = false;
  private giro = 0;

  constructor() {
    this.brasa.position.set(-0.6, -1, 0.6);
    this.panes.visible = this.cebolla.visible = false;
    this.grupo.add(new AmbientLight("#ffe9cf", 1.7), this.clave, this.brasa, this.panes, this.cebolla);
  }

  prepara() {
    if (this.pedidos) return;
    this.pedidos = true;
    const loader = new GLTFLoader();
    const load = async (url: string, into: Group) => {
      const { scene } = await loader.loadAsync(url);
      scene.traverse((object) => {
        if (!(object instanceof Mesh)) return;
        const material = object.material as Material;
        if (material instanceof MeshStandardMaterial) material.metalness = 0;
        object.geometry.center();
        object.position.set(0, 0, 0);
        object.renderOrder = 20;
      });
      // Cada pieza en su propio grupo, para girarla sobre sí misma.
      for (const child of [...scene.children]) {
        const holder = new Group();
        holder.add(child);
        into.add(holder);
      }
    };
    void load("/static/modelos/panes.glb", this.panes);
    void load("/static/modelos/cebolla.glb", this.cebolla);
  }

  mueve(avance: Record<string, number>, time: number, dt: number, mouse: Vector2, speed: number, vertical: boolean, aspect: number) {
    const [casa, opiniones] = [avance.casa ?? 0, avance.opiniones ?? 0];
    if (casa > 0 || (avance.anatomia ?? 0) > 0.4) this.prepara();
    this.giro = acerca(this.giro, speed * 5, 4, dt);
    this.clave.position.set(mouse.x * 1.4 + 0.4, mouse.y + 1, 1.2);
    const side = vertical ? 0.24 : 0.5 * aspect;

    this.panes.visible = casa > 0.34 && casa < 0.999 && this.panes.children.length > 0;
    if (this.panes.visible) {
      this.panes.children.forEach((bun, index) => {
        // Tres panes que caen en diagonal junto a las horas del día.
        const t = suave(0.34 + index * 0.07, 0.86 + index * 0.06, casa);
        const lane = index % 2 ? -1 : 1;
        bun.position.set(lane * side * (1 - index * 0.16), 1.5 - t * 3.1, index === 1 ? -0.5 : 0);
        bun.rotation.set(time * 0.35 + t * 4 + index, time * 0.5 + index * 2 + this.giro * 0.2, lane * 0.4 + t * 2);
        bun.scale.setScalar(vertical ? 3.1 : 5.2 - index * 0.7);
      });
    }

    this.cebolla.visible = opiniones > 0.06 && opiniones < 0.97 && this.cebolla.children.length > 0;
    if (this.cebolla.visible) {
      const inside = suave(0.06, 0.3, opiniones), out = suave(0.8, 0.97, opiniones);
      this.cebolla.position.set(vertical ? 0.1 : -0.86 * aspect, -2.1 + inside * (vertical ? 1.42 : 1.45) + out * 3, -0.3);
      this.cebolla.rotation.set(0.5 + mouse.y * 0.3, opiniones * 9 + time * 0.25 + mouse.x * 0.5, 0.35);
      this.cebolla.scale.setScalar(vertical ? 6 : 14);
    }
  }
}

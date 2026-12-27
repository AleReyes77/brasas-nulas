/** La foto de una hamburguesa, con relieve: se gira y la luz sigue al cursor. */
import { PerspectiveCamera, Scene, Vector2, WebGLRenderer } from "three";
import { acerca, limita } from "../base/dom";
import { gsap } from "../base/movimiento";
import { plato, tieneRelieve } from "../mundo/platos";

export async function ficha(frame: HTMLElement) {
  const image = frame.dataset.relieve!;
  if (!tieneRelieve(image)) return;
  const canvas = document.createElement("canvas");
  canvas.setAttribute("aria-hidden", "true");
  canvas.dataset.cursor = "Gira";
  const renderer = new WebGLRenderer({ canvas, alpha: true, antialias: false });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5));
  const [light, time, mouse, aim] = [{ value: new Vector2(-0.3, 0.7) }, { value: 0 }, new Vector2(), new Vector2()];
  const mesh = plato(image, light, time);
  await mesh.lista;
  mesh.visible = true;
  const scene = new Scene().add(mesh);
  const camera = new PerspectiveCamera(30, 1, 0.1, 20);
  camera.position.z = 1 / Math.tan(Math.PI / 12);
  frame.append(canvas);
  frame.classList.add("con-relieve");
  let size = 1;
  const measure = () => {
    const { clientWidth: width, clientHeight: height } = frame;
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    renderer.setSize(width, height, false);
    size = Math.min(camera.aspect * 1.84, 1.8 / mesh.alto);
  };
  new ResizeObserver(measure).observe(frame);
  measure();
  addEventListener("pointermove", (event) => aim.set((event.clientX / innerWidth) * 2 - 1, 1 - (event.clientY / innerHeight) * 2), { passive: true });
  let [turn, held, last] = [0, false, 0];
  canvas.addEventListener("pointerdown", (event) => { held = true; last = event.clientX; canvas.setPointerCapture(event.pointerId); });
  canvas.addEventListener("pointermove", (event) => {
    if (!held) return;
    turn = limita(turn + (event.clientX - last) * 0.006, -1.1, 1.1);
    last = event.clientX;
  });
  for (const name of ["pointerup", "pointercancel"] as const) canvas.addEventListener(name, () => { held = false; });
  let seen = true;
  new IntersectionObserver(([entry]) => { seen = Boolean(entry?.isIntersecting); }).observe(frame);
  const state = { enter: 0 };
  gsap.to(state, { enter: 1, duration: 1.5, ease: "elastic.out(1, 0.6)" });
  gsap.ticker.add((_, ms) => {
    if (!seen || document.hidden) return;
    const dt = Math.min(ms, 60) / 1000;
    time.value += dt;
    mouse.set(acerca(mouse.x, aim.x, 5, dt), acerca(mouse.y, aim.y, 5, dt));
    if (!held) turn = acerca(turn, 0, 1.4, dt);
    light.value.set(mouse.x * 0.9 - 0.2, mouse.y * 0.5 + 0.6);
    mesh.rotation.set(-mouse.y * 0.14, turn + mouse.x * 0.3 + Math.sin(time.value * 0.6) * 0.12, 0);
    mesh.position.y = Math.sin(time.value * 0.8) * 0.02;
    mesh.scale.set(size * state.enter, size * (1.5 - state.enter * 0.5), size);
    renderer.render(scene, camera);
  });
}

/** La espera: mientras llegan las fotos, caen las nueve capas. */
import { $, $$, quieto } from "./base/dom";
import { gsap } from "./base/movimiento";
import { ORDEN, PIEZAS, type Capa } from "./mundo/piezas";

const [ARRIBA, ALTO] = [0.73, 1.31];

export function carga() {
  const curtain = $("[data-carga]");
  if (!curtain) return { paso: () => undefined, termina: () => Promise.resolve() };
  const number = $("[data-carga-numero]", curtain)!;
  const images = new Map($$<HTMLImageElement>("[data-capa]", curtain).map((image) => [image.dataset.capa as Capa, image]));
  ORDEN.forEach((name, index) => {
    const { ancho, alto, y } = PIEZAS[name];
    Object.assign(images.get(name)!.style, { width: `${ancho * 96}%`, top: `${((ARRIBA - y - (ancho * alto) / 2) / ALTO) * 100}%`, zIndex: String(index) });
  });

  let fallen = 0;
  const line = gsap.timeline();
  /** Cae una más. El ritmo no depende de la red: si llegan juntas, caen seguidas. */
  const paso = () => {
    const name = ORDEN[fallen];
    if (!name) return;
    const at = Math.max(line.duration(), line.time());
    const order = ++fallen;
    const image = images.get(name)!;
    const below = ORDEN.slice(0, order).map((under) => images.get(under)!);
    line.fromTo(image, { opacity: 1, y: "-70vh", rotate: order % 2 ? 14 : -14 }, { y: 0, rotate: 0, duration: quieto ? 0 : 0.26, ease: "power3.in" }, at - (order > 1 ? 0.13 : 0))
      .add(() => { number.textContent = String(order); })
      .fromTo(below, { scaleX: 1.07, scaleY: 0.86 }, { scaleX: 1, scaleY: 1, duration: 0.2, ease: "back.out(3)", overwrite: "auto" }, "<");
  };

  const termina = async () => {
    while (fallen < ORDEN.length) paso();
    // Quien ya vio la espera en esta visita, o llega a una sección, no la ve completa.
    const quick = sessionStorage.getItem("carga") || location.hash.length > 1;
    sessionStorage.setItem("carga", "sí");
    line.timeScale(quick ? 3.5 : 1);
    await line;
    curtain.style.animation = "none";
    if (!quieto) {
      const pile = $(".carga__pila", curtain)!;
      gsap.timeline({ onComplete: () => curtain.remove() })
        .to($(".carga__cuenta", curtain), { opacity: 0, duration: 0.2 }, 0)
        .to(pile, { scaleY: 0.6, scaleX: 1.16, transformOrigin: "50% 100%", duration: 0.2, ease: "power3.out" }, 0)
        .to(pile, { y: "-115vh", scaleY: 1.25, scaleX: 0.94, duration: 0.6, ease: "power3.in" }, 0.2)
        .to(curtain, { clipPath: "inset(0 0 100% 0)", duration: 0.7, ease: "power4.inOut" }, 0.42);
    } else curtain.remove();
  };
  return { paso, termina };
}

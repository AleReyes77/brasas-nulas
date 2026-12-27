/** La hamburguesa filmada que gira, y el mostrador con las seis de la casa. */
import { $, $$, alAcercarse, limita, quieto } from "../base/dom";
import { aplasta } from "../base/golpe";
import { gsap, lenis, ScrollTrigger } from "../base/movimiento";
import type { Mundo } from "../mundo/mundo";

/** Arrastre horizontal que deja pasar el desplazamiento vertical del dedo. */
function arrastra(element: HTMLElement, onMove: (dx: number) => void) {
  let last: number | null = null;
  element.addEventListener("pointerdown", (event) => {
    // Los enlaces y botones de encima siguen siendo enlaces y botones.
    if (event.button || (event.target as Element).closest("a, button")) return;
    last = event.clientX;
    element.setPointerCapture(event.pointerId);
  });
  element.addEventListener("pointermove", (event) => {
    if (last === null) return;
    onMove(event.clientX - last);
    last = event.clientX;
  });
  for (const name of ["pointerup", "pointercancel"]) element.addEventListener(name, () => { last = null; });
}

function vuelta(mundo: Mundo | null) {
  const stage = $("[data-vuelta]");
  const canvas = $<HTMLCanvasElement>("[data-cuadros]");
  if (!stage || !canvas) return;
  const total = Number(canvas.dataset.total);
  const frames: HTMLImageElement[] = [];
  const paint = mundo ? null : canvas.getContext("2d");
  const state = { scroll: 0, drag: 0 };
  let shown = -1;
  const show = () => {
    const wanted = Math.round(limita(state.scroll + state.drag) * (total - 1));
    // Mientras llegan todos, vale el más cercano que ya esté.
    let index = wanted;
    for (let away = 0; away < total && !frames[index]?.complete; away++) index = wanted + (away % 2 ? -1 : 1) * Math.ceil(away / 2);
    const frame = frames[index];
    if (!frame?.complete || index === shown) return;
    shown = index;
    if (mundo) mundo.vuelta.cuadro(frame);
    else paint?.drawImage(frame, 0, 0, canvas.width, canvas.height);
  };
  alAcercarse(stage, () => {
    // Primero uno de cada ocho; después los demás.
    const order = [8, 4, 2, 1].flatMap((gap, pass) => Array.from({ length: total }, (_, index) => index).filter((index) => index % gap === 0 && (pass === 0 || index % (gap * 2) !== 0)));
    for (const index of order) {
      const image = new Image();
      image.decoding = "async";
      image.src = `${canvas.dataset.cuadros}${String(index + 1).padStart(2, "0")}.webp`;
      image.onload = show;
      frames[index] = image;
    }
    if (mundo) {
      canvas.style.opacity = "0";
      mundo.vuelta.pega(canvas);
    }
  }, "150%");
  arrastra(canvas, (dx) => {
    state.drag = limita(state.drag - dx / innerWidth, -state.scroll, 1 - state.scroll);
    $("[data-pista]", stage)?.style.setProperty("opacity", "0");
    show();
  });
  if (quieto) return;
  ScrollTrigger.create({ trigger: stage, start: "top 80%", end: "bottom bottom", scrub: 0.6, animation: gsap.fromTo(state, { scroll: 0 }, { scroll: 1, ease: "none", onUpdate: show }) });
  // Lo arrastrado se va soltando al seguir bajando.
  ScrollTrigger.create({ trigger: stage, start: "top bottom", end: "bottom top", onUpdate: () => { state.drag *= 0.96; } });
}

function mostrador(mundo: Mundo | null) {
  const stage = $("[data-mostrador]");
  if (!stage || quieto) return;
  const plates = $$("[data-plato]", stage);
  const status = $("[data-mostrador-estado]", stage)!;
  let current = -1;
  const change = (index: number) => {
    if (index === current) return;
    const [before, next] = [plates[current], plates[index]!];
    const forward = index > current ? 1 : -1;
    current = index;
    status.textContent = `${index + 1} de ${plates.length}`;
    if (before) {
      gsap.to($$(".plato__texto > *", before), { y: -70 * forward, opacity: 0, duration: 0.28, stagger: 0.02, ease: "power2.in", overwrite: true, onComplete: () => { if (plates[current] !== before) before.classList.remove("aqui"); } });
    }
    next.classList.add("aqui");
    const parts = $$(".plato__texto > *", next);
    gsap.fromTo(parts, { y: 90 * forward, opacity: 0 }, { y: 0, opacity: 1, duration: 0.8, delay: before ? 0.18 : 0, stagger: 0.055, ease: "expo.out", overwrite: true });
    if (before) aplasta($("h3 a", next)!, 0.16);
  };
  const last = plates.length - 1;
  ScrollTrigger.create({
    trigger: stage, start: "top top", end: "bottom bottom",
    onUpdate: ({ progress }) => {
      const position = progress * last;
      // Cada plato se queda un rato quieto antes de dejar pasar al siguiente.
      const base = Math.min(Math.floor(position), last), part = position - base;
      if (mundo) mundo.platos.foco = base + limita((part - 0.3) / 0.4);
      change(Math.round(position));
    },
  });
  change(0);
  const go = (index: number) => {
    const top = stage.getBoundingClientRect().top + scrollY;
    const target = top + (limita(index, 0, last) / last) * (stage.offsetHeight - innerHeight);
    if (lenis) lenis.scrollTo(target, { duration: 1.1, force: true });
    else scrollTo({ top: target });
  };
  $("[data-anterior]", stage)!.addEventListener("click", () => go(current - 1));
  $("[data-siguiente]", stage)!.addEventListener("click", () => go(current + 1));
  // Quien llega con el teclado a un plato, lo ve.
  plates.forEach((plate, index) => plate.addEventListener("focusin", () => { if (index !== current) go(index); }));
  if (!mundo) return;
  alAcercarse(stage, () => mundo.platos.prepara(), "200%");
  ScrollTrigger.create({ trigger: stage, start: "top bottom", end: "top top", onUpdate: ({ progress }) => { mundo.platos.presencia = progress; }, onRefresh: ({ progress }) => { if (progress < 1) mundo.platos.presencia = progress; } });
  ScrollTrigger.create({ trigger: stage, start: "bottom bottom", end: "bottom top", onUpdate: ({ progress }) => { mundo.platos.presencia = 1 + progress; } });
  arrastra($(".mostrador__platos", stage)!, (dx) => { mundo.platos.giro = Math.max(-1.1, Math.min(1.1, mundo.platos.giro + dx * 0.006)); });
}

export function hamburguesas(mundo: Mundo | null) {
  vuelta(mundo);
  mostrador(mundo);
}

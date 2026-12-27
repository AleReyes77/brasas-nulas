/** Las manos: la hamburguesa se abre capa por capa y el pan sale hacia quien mira. */
import { $, $$, limita, quieto, suave } from "../base/dom";
import { gsap, ScrollTrigger } from "../base/movimiento";
import type { Mundo } from "../mundo/mundo";

const CAIDA = [0, 830, 435, 500, 670, 290, 280, 350, 300, 420, 560, 350];
const GIRO = [0, -12, -9, 4, 10, -5, -8, -9, 9, 4, -5, 3];

export function anatomia(mundo: Mundo | null) {
  const section = $("#anatomia");
  const svg = section && $<SVGSVGElement>(".manos", section);
  if (!section || !svg || quieto) return;
  const images = $$<SVGImageElement>("image", svg);
  const labels = $$("[data-capa]", $(".anatomia__capas", section)!);
  const bun = images.find((image) => image.dataset.capa === "pan")!;

  gsap.fromTo(svg, { opacity: 0 }, { opacity: 1, duration: 1, ease: "power1.inOut", scrollTrigger: { trigger: section, start: "top 60%", toggleActions: "play none none reverse" } });

  const line = gsap.timeline({ defaults: { ease: "none" }, scrollTrigger: { trigger: section, start: "top 85%", end: "bottom bottom", scrub: 0.6 } });
  line
    .from(images, { y: (index: number) => CAIDA[index] ?? 0, rotate: (index: number) => GIRO[index] ?? 0, transformOrigin: "50%", duration: 0.52 }, 0)
    // Se empieza de cerca, con la hamburguesa cerrada, y la cámara se aleja.
    .fromTo(svg, { scale: 1.75, yPercent: -34, transformOrigin: "50% 50%" }, { scale: 1, yPercent: 0, duration: 0.52, ease: "power1.inOut" }, 0)
    .from(labels, { opacity: 0, x: 70, duration: 0.07, stagger: 0.02, ease: "power2.out" }, 0.5)
    .to(labels, { opacity: 0, x: 90, duration: 0.05, stagger: 0.006, ease: "power2.in" }, 0.84)
    .to(images.filter((image) => image !== bun), { y: (index: number) => (index === 1 ? -700 : 1300 + index * 60), rotate: (index: number) => (index % 2 ? 14 : -14), duration: 0.09, stagger: 0.002, ease: "power2.in" }, 0.86)
    .to($("h2", section), { x: "-60vw", duration: 0.09, ease: "power2.in" }, 0.86)
    .to({}, { duration: 0.02 }, 0.98);

  /** Cada nombre junto a su capa, sin que se encimen. */
  const place = () => {
    const scale = Math.min(svg.clientWidth / 1600, svg.clientHeight / 2124);
    const left = Number.parseFloat(getComputedStyle(svg).marginLeft) + (svg.clientWidth - 1600 * scale) / 2;
    const top = (svg.clientHeight - 2124 * scale) / 2;
    const spots = labels.map((label) => {
      const image = images.find((item) => item.dataset.capa === label.dataset.capa)!;
      const [x, y, width, height] = ["x", "y", "width", "height"].map((name) => Number(image.getAttribute(name)));
      return { label, x: left + (x! + width! + 22) * scale, y: top + (y! + height! / 2) * scale, height: label.offsetHeight + 4 };
    });
    for (let index = 1; index < spots.length; index++) {
      const [above, spot] = [spots[index - 1]!, spots[index]!];
      spot.y = Math.max(spot.y, above.y + (above.height + spot.height) / 2);
    }
    const x = Math.max(...spots.map((spot) => spot.x));
    for (const spot of spots) {
      spot.label.style.setProperty("--x", `${Math.min(x, innerWidth - spot.label.offsetWidth - 8)}px`);
      spot.label.style.setProperty("--y", `${spot.y}px`);
    }
  };
  place();
  ScrollTrigger.addEventListener("refreshInit", place);

  // Señalar un nombre despierta su capa.
  for (const label of labels) {
    const image = images.find((item) => item.dataset.capa === label.dataset.capa)!;
    const others = images.filter((item) => item.dataset.capa && item !== image);
    const show = (on: boolean) => {
      gsap.to(image, { scale: on ? 1.12 : 1, duration: 0.5, ease: "back.out(2.4)", overwrite: false });
      gsap.to(others, { opacity: on ? 0.35 : 1, duration: 0.3 });
    };
    label.addEventListener("pointerenter", () => show(true));
    label.addEventListener("pointerleave", () => show(false));
    label.addEventListener("focusin", () => show(true));
    label.addEventListener("focusout", () => show(false));
  }

  if (!mundo) return;
  // El pan dibujado en el SVG le deja su lugar al de la escena, en el mismo punto.
  ScrollTrigger.create({
    trigger: section, start: "top 85%", end: "bottom bottom",
    onUpdate: ({ progress }) => {
      const t = suave(0.9, 1, progress);
      const swap = t > 0;
      if (swap && !mundo.capas.entrega) {
        const box = bun.getBoundingClientRect();
        mundo.capas.entrega = {
          t: 0,
          desde: { x: ((box.left + box.width / 2 - innerWidth / 2) / innerHeight) * 2, y: 1 - ((box.top + box.height / 2) / innerHeight) * 2, s: (box.width / innerHeight) * 2, rx: 0, ry: 0, rz: 0, a: 1 },
        };
      }
      if (mundo.capas.entrega) {
        mundo.capas.entrega.t = limita(t, swap ? 0.001 : 0);
        if (!swap) mundo.capas.entrega = null;
      }
      bun.style.visibility = swap ? "hidden" : "";
    },
  });
}

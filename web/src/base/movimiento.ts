import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import Lenis from "lenis";
import { quieto } from "./dom";

gsap.registerPlugin(ScrollTrigger);
ScrollTrigger.config({ ignoreMobileResize: true });

export { gsap, ScrollTrigger };

/** Desplazamiento suave. Sin él si se pidió menos movimiento. */
export const lenis = quieto ? null : new Lenis({ lerp: 0.11, wheelMultiplier: 0.95, anchors: false });

if (lenis) {
  lenis.on("scroll", ScrollTrigger.update);
  gsap.ticker.add((time) => lenis.raf(time * 1000));
  gsap.ticker.lagSmoothing(0);
}

/** Velocidad del desplazamiento, de −1 a 1. */
export const velocidad = () => (lenis ? Math.max(-1, Math.min(1, lenis.velocity / 60)) : 0);

let telon: HTMLElement | null = null;

/** Cae el telón con la capa del capítulo, se cambia de lugar y vuelve a subir. */
function salta(target: HTMLElement, offset: number) {
  if (telon) return;
  const layer = target.closest<HTMLElement>("[data-capa]")?.dataset.capa ?? "pan";
  telon = document.createElement("div");
  telon.className = "telon";
  telon.setAttribute("aria-hidden", "true");
  const image = Object.assign(new Image(), { src: `/static/capas/${layer}-media.webp`, alt: "" });
  telon.append(image);
  document.body.append(telon);
  gsap.timeline({ onComplete: () => { telon?.remove(); telon = null; } })
    .fromTo(telon, { clipPath: "inset(0 0 100% 0)" }, { clipPath: "inset(0 0 0% 0)", duration: 0.42, ease: "power3.in" })
    .fromTo(image, { y: "-60vh", scaleY: 1.5 }, { y: 0, scaleY: 0.6, duration: 0.34, ease: "power3.in" }, 0.16)
    .add(() => {
      lenis!.scrollTo(target, { offset, immediate: true, force: true });
      ScrollTrigger.update();
    })
    .to(image, { scaleY: 1, duration: 0.6, ease: "elastic.out(1.1, 0.45)" })
    .to(image, { y: "-70vh", duration: 0.4, ease: "power3.in" }, ">-0.12")
    .to(telon, { clipPath: "inset(0 0 100% 0)", duration: 0.55, ease: "power4.inOut" }, "<0.08");
}

export function ve(target: HTMLElement, offset = 0) {
  if (!lenis) return target.scrollIntoView();
  const distance = Math.abs(target.getBoundingClientRect().top) / innerHeight;
  // De lejos no se recorre todo el sitio: se cambia de escena.
  if (distance > 4) return salta(target, offset);
  lenis.scrollTo(target, { offset, duration: 0.9 + distance * 0.25, easing: (t) => 1 - Math.pow(1 - t, 3.4), force: true });
}

/** Los enlaces a una sección de esta página se recorren; el foco va detrás. */
export function enlaces() {
  document.addEventListener("click", (event) => {
    const link = (event.target as Element).closest<HTMLAnchorElement>('a[href*="#"]');
    if (!link || link.pathname !== location.pathname || !link.hash || event.ctrlKey || event.metaKey) return;
    const target = document.getElementById(link.hash.slice(1));
    if (!target) return;
    event.preventDefault();
    history.pushState(null, "", link.hash);
    ve(target.querySelector<HTMLElement>("[data-llegada]") ?? target);
    target.tabIndex = -1;
    target.focus({ preventScroll: true });
  });
}

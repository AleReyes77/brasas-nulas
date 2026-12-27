/** Todo lo que entra por abajo se va por arriba: cada bloque aparece y desaparece. */
import { $$, quieto } from "../base/dom";
import { gsap } from "../base/movimiento";

export function aparece() {
  if (quieto) return;
  for (const block of $$(".casa__relato > p, .casa__horas p, .carta__cabeza > :not(h2), .ubicacion__texto > :not(h2), .preguntas details, .reserva .paso, .pie__datos > *")) {
    gsap.fromTo(block, { y: 90, opacity: 0, rotate: 1.6, transformOrigin: "0 100%" }, {
      y: 0, opacity: 1, rotate: 0, ease: "power2.out", clearProps: "willChange",
      scrollTrigger: { trigger: block, start: "top 98%", end: "top 74%", scrub: 0.5 },
    });
  }
  for (const block of $$(".casa__relato, .casa__horas li, .carta__cabeza, .ubicacion__texto")) {
    gsap.fromTo(block, { scale: 1, opacity: 1 }, {
      scale: 0.86, opacity: 0, transformOrigin: "50% 100%", ease: "power2.in", immediateRender: false,
      scrollTrigger: { trigger: block, start: "bottom 34%", end: "bottom 4%", scrub: true },
    });
  }
  // Los nombres enormes de cada capítulo se van aplastados contra el borde de arriba.
  for (const word of $$(".casa .capitulo__capa, .carta .capitulo__capa, .ubicacion .capitulo__capa, .vuelta .capitulo__capa")) {
    // Sobre lo de adentro: la entrada anima el elemento mismo.
    gsap.fromTo(word.lastElementChild, { scaleY: 1, opacity: 1 }, {
      scaleY: 0.05, opacity: 0, transformOrigin: "50% 0%", ease: "none", immediateRender: false,
      scrollTrigger: word.closest(".vuelta") ? { trigger: ".vuelta", start: "top top", end: "35% top", scrub: true } : { trigger: word, start: "top 24%", end: "bottom top", scrub: true },
    });
  }
}
